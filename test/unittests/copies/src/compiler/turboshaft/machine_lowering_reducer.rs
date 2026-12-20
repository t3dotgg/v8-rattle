// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{OptionalMoveBaseWord64, optional, optional_2};
use crate::lib::tuple::{TupleBoolLoopLabel, TupleBoolV, TupleBoolWord32, TupleConstOrV, TupleV, TupleVV, tuple_0};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_30,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::flags::{CheckMapsFlags, Flags, bitand_4};
use crate::src::base::hashing::{RAPIDHASH_SECRET1, RAPIDHASH_SECRET2};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1GraphEmitter;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::common::globals::{
    ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH, AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode,
    CreateArgumentsType, DOUBLE_SIZE_LOG2, ExternalArrayType, HOLE_NAN_INT64, HOLE_NAN_UPPER32, MAX_INT,
    MAX_SAFE_INTEGER, MAX_SAFE_INTEGER_UINT64, MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK, MIN_INT, SMI_HASH_MASK,
    SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, TAGGED_SIZE, TAGGED_SIZE_LOG2, UNDEFINED_NAN_UPPER32,
    UnicodeEncoding, WEAK_HEAP_OBJECT_MASK, kJSArgcReceiverSlots,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{
    BaseTaggedness, CheckForMinusZeroMode, MINUS_ZERO_BITS, MINUS_ZERO_HI_BITS, MINUS_ZERO_LO_BITS,
};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded, make_ref_handle_heap_object};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementAccess, ElementsTransition, ElementsTransitionMode, ElementsTransitionWithMultipleSources,
    GrowFastElementsMode,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceMachineLoweringReducer, ConditionWithHint,
    ControlFlowHelperIfStateMachineLoweringReducer, EmitProjectionReducer, Label, LabelBase, LabelBaseBlockData,
    LabelBaseBlockData_2, LabelBaseLikelyness, LabelBaseWord32, LabelBase_2, LabelFixedArray, LabelHeapNumber,
    LoopLabelWord64, LoopLabel_2, ScopedVar, Var,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinStringComparison, CopyFastSmiOrObjectElementsArguments, FindOrderedHashEntry, FindOrderedHashEntryArguments,
    GrowFastElements, GrowFastElementsArguments, LoadICArguments, LoadSuperICArguments, NewArgumentsElements,
    NewArgumentsElementsArguments, NumberToStringArguments, PlainPrimitiveToNumberArguments, SameValueArguments,
    SameValueNumbersOnlyArguments, StringAddNoMapCheckArguments, StringComparisonArguments,
    StringFastLocaleCompareArguments, StringFromCodePointAtArguments, StringIndexOfArguments, StringSubstringArguments,
    StringToLowerCaseIntlArguments, StringToNumberArguments, ToBooleanArguments, ToObjectArguments,
    WeakMapLookupHashIndexArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{
    goto, goto_3, goto_if, goto_if_3, goto_if_not, goto_if_not_3, goto_if_not_4,
};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float, Float32, Float64, LazyFrameState, None_, OpIndex,
    OptionalOpIndex, OptionalV, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducerStringEncoding, ReduceDoubleArrayMinMaxClosure,
    ReduceNewArrayClosure, ReduceStringLocaleCompareIntlClosure, ZERO_BITFIELD,
};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, BigIntBinopOpKind, BigIntComparisonOpKind, BigIntUnaryOpKind, ChangeOrDeoptOpKind,
    ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FindOrderedHashEntryOpKind, FloatUnaryOp,
    FloatUnaryOpKind, LoadOpKind, NewArrayOpKind, NumericKind, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT, Operation, OperationT, PhiOp, SameValueOpMode,
    StringAtOpKind, StringComparisonOpKind, StringToCaseIntlOpKind, TSCallDescriptor,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, WordBinopDeoptOnOverflowOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    AbortArguments, RuntimeAbort, RuntimeTransitionElementsKind, StringCharCodeAt, StringCharCodeAtArguments,
    StringToUpperCaseIntl, StringToUpperCaseIntlArguments, TerminateExecution, TransitionElementsKindArguments,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::which_power_of_two_i32;
use crate::src::copies::base::logging::cmp_eq_impl_input_interpretation;
use crate::src::copies::lib::tuple::{TupleBool, TupleWord32ConstOrV};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, is_rab_gsab_typed_array_elements_kind, is_simple_map_change_transition,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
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
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{JSAny, JSPrimitive, MaybeObject, Number, Numeric, Union, UnionBooleanSmi};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;

impl MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMachineLoweringReducer
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        match kind {
            ChangeOrDeoptOpKind::Uint32ToInt32 => {
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                input
            }
            ChangeOrDeoptOpKind::Int64ToInt32 => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                let i32_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(i64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(i32_),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<Untagged>::from_v::<Word32>(i32_)
            }
            ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::word64_shift_right_arithmetic(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word64_sub(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_input),
                                ConstOrV::<Word64, usize>::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize),
                            )),
                            ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(0),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(i64_input)
            }
            ChangeOrDeoptOpKind::Uint64ToInt32 => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                        ConstOrV::<Word64, usize>::new(MAX_INT as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<Untagged>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(i64_input),
                ))
            }
            ChangeOrDeoptOpKind::Uint64ToInt64 => {
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Untagged>(input)),
                        ConstOrV::<Word64, usize>::new(isize::MAX as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                input
            }
            ChangeOrDeoptOpKind::Float64ToInt32 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i32_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int32_overflow_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(f64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(i32_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(i32_),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    check_negative,
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word32>(i32_)
            }
            ChangeOrDeoptOpKind::Float64ToUint32 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let ui32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_uint32_overflow_undefined_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(f64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(ui32),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(ui32),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    check_negative,
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word32>(ui32)
            }
            ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i64_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int64_overflow_to_min(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(f64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_int64_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(i64_),
                                            ConstOrV::<Word64, usize>::new(0),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    check_negative,
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::word64_shift_right_arithmetic(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word64_sub(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_),
                                ConstOrV::<Word64, usize>::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize),
                            )),
                            ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::new(0),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToInt64 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i64_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int64_overflow_to_min(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(f64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_int64_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(i64_),
                                            ConstOrV::<Word64, usize>::new(0),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    check_negative,
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word64>(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToUint64 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let ui64 = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_uint64_overflow_to_min(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(f64_input),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_uint64_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(ui64),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(ui64),
                                            ConstOrV::<Word64, usize>::new(0),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    check_negative,
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word64>(ui64)
            }
            ChangeOrDeoptOpKind::Int32ToUint64 => {
                let v32 = V::<Word32>::cast::<Untagged>(input);
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(v32),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_uint64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(v32),
                ))
            }
            ChangeOrDeoptOpKind::Int64ToUint64 => {
                let v64 = V::<Word64>::cast::<Untagged>(input);
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::int64_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(v64),
                        ConstOrV::<Word64, usize>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(v64)
            }
            ChangeOrDeoptOpKind::Float64NotHole => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                // First check whether {value} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ConstOrV::<Float64, f64>::from_v(f64_input),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // ...and only if {value} is a NaN, perform the expensive bit
                            // check. See http://crbug.com/v8/8264 for details.
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32),
                                ),
                                frame_state,
                                DeoptimizeReason::Hole,
                                feedback,
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(f64_input),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32),
                                ),
                                frame_state,
                                DeoptimizeReason::Hole,
                                feedback,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                input
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Block cloning only works for branches, but not for `deoptimize_if`. On the
            // other hand, explicit control flow makes the overall pipeline and
            // especially the register allocator slower. So we only switch a
            // `DeoptiomizeIf` to a branch if it has a phi input, which indicates that
            // block cloning could be helpful.
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(AssemblerMachineLoweringReducer::get(
                Self::asm(this),
                condition.base,
            )) {
                if negated {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(condition, BranchHint::True),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    frame_state,
                                    parameters,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(condition, BranchHint::False),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    frame_state,
                                    parameters,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return V::invalid();
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_deoptimize_if_2::<
            V<Word32>,
            V<EagerFrameState>,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer>,
            condition,
            frame_state,
            negated,
            parameters,
        ))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> V<Word32> {
        match kind {
            ObjectIsOpKind::BigInt | ObjectIsOpKind::BigInt64 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if !matches!(input_assumptions, ObjectIsOpInputAssumptions::BigInt) {
                    if Self::needs_heap_object_check(this, input_assumptions) {
                        // Check for Smi.
                        goto_if!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    input
                                ),
                                BranchHint::None
                            ),
                            done,
                            0
                        );
                    }
                    // Check for BigInt.
                    let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        SharedFlag::new(false),
                    );
                    let is_bigint_map = AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::bigint_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                        ),
                    );
                    goto_if_not!(this, ConditionWithHint::new(is_bigint_map, BranchHint::None), done, 0);
                }
                if matches!(kind, ObjectIsOpKind::BigInt) {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                    );
                } else {
                    // We have to perform check for BigInt64 range.
                    let bitfield =
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input,
                            &AccessBuilder::for_bigint_bitfield(),
                        );
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield),
                                ConstOrV::<Word32, u32>::new(0)
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                    // Length must be 1.
                    let length_field = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield),
                        ConstOrV::<Word32, u32>::new(BIT_FIELD_MASK_8),
                    );
                    goto_if_not!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(length_field),
                                ConstOrV::<Word32, u32>::new(1 << BIT_FIELD_SHIFT_8)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    // Check if it fits in 64 bit signed int.
                    let lsd = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word64, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        &AccessBuilder::for_bigint_least_significant_digit64(),
                    );
                    let magnitude_check = AssemblerOpInterfaceMachineLoweringReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(lsd),
                        ConstOrV::<Word64, usize>::new(isize::MAX as usize),
                    );
                    goto_if!(this, ConditionWithHint::new(magnitude_check, BranchHint::None), done, 1);
                    // The BigInt probably doesn't fit into signed int64. The only
                    // exception is int64_t::min. We check for this.
                    let sign = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield),
                        ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                    );
                    let sign_check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(sign),
                        ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                    );
                    goto_if_not!(this, ConditionWithHint::new(sign_check, BranchHint::None), done, 0);
                    let min_check = AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(lsd),
                        ConstOrV::<Word64, usize>::new(isize::MIN as usize),
                    );
                    goto_if!(this, ConditionWithHint::new(min_check, BranchHint::None), done, 1);
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                    );
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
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
                    if Self::depend_on_no_undetectable_objects_protector(this) {
                        let is_undefined = AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(input),
                            V::<MaybeObject>::from_v::<Undefined>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Undefined>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::undefined_value(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            ),
                        );
                        let is_null = AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(input),
                            V::<MaybeObject>::from_v::<Null>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Null>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::null_value((*this).factory as *mut FactoryBase<Factory>),
                                ),
                            ),
                        );
                        return AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(is_undefined),
                            ConstOrV::<Word32, u32>::from_v(is_null),
                        );
                    }
                }
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::False
                        ),
                        done,
                        0
                    );
                }
                // Fast check for null_or_undefined before loading the map, if helpful.
                if matches!(kind, ObjectIsOpKind::ReceiverOrNullOrUndefined) {
                    goto_if!(this, ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::bitcast_heap_object_to_word_ptr_4(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::cast::<Object>(input))))), ConstOrV::<Word32, u32>::new(crate::static_roots::NullValue)), BranchHint::None), done, 1);
                }
                // Load bitfield from map.
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let bitfield = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<Map>(map),
                    &AccessBuilder::for_map_bit_field(),
                );
                let mut check = V::<Word32>::new();
                match kind {
                    ObjectIsOpKind::Callable => {
                        check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::Constructor => {
                        check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::DetectableCallable => {
                        check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(
                                        BitField::<bool, 0, 1, u8>::MASK_BOOL as u32
                                            | BitField::<bool, 1, 1, u8>::MASK_BOOL as u32,
                                    ),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::NonCallable | ObjectIsOpKind::Receiver => {
                        if kind == ObjectIsOpKind::NonCallable {
                            check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::new(0),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(bitfield),
                                        ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                    ),
                                ),
                            );
                            goto_if_not!(this, ConditionWithHint::new(check, BranchHint::None), done, 0);
                        }
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                        // Null and Undefined have already been checked before loading the
                        // map.
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::Undetectable => {
                        check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                goto!(this, done, check);
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::Smi => {
                // If we statically know that this is a heap object, it cannot be a Smi.
                if !Self::needs_heap_object_check(this, input_assumptions) {
                    return AssemblerOpInterfaceMachineLoweringReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        0,
                    );
                }
                AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                )
            }
            ObjectIsOpKind::Number => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberOrUndefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::undefined_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>
                                )
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberFitsInt32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::float64_is::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<HeapNumber>::cast::<Object>(input)
                        ),
                        NumericKind::Int32
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::NumberOrBigInt => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::bigint_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>
                                )
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::StringOrOddball => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map,
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v::<Map>(map)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::String => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v::<Map>(map)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::Symbol => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::bitcast_heap_object_to_word_ptr_4(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<HeapObject>::from_v::<Map>(map)
                                    )
                                )
                            )
                        ),
                        ConstOrV::<Word32, u32>::new(crate::static_roots::SymbolMap)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::ArrayBufferView => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Load instance type from map.
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map,
                );
                let mut check: V<Word32> = match kind {
                    ObjectIsOpKind::ArrayBufferView => AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32),
                        )),
                        ConstOrV::<Word32, u32>::new(
                            (instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                .wrapping_sub(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                .wrapping_add(1),
                        ),
                    ),
                    _ => unreachable!(),
                };
                goto!(this, done, check);
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            ObjectIsOpKind::InternalizedString => {
                // Load instance type from map.
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map,
                );
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(instance_type),
                        ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                    )),
                    ConstOrV::<Word32, u32>::new(kInternalizedTag),
                )
            }
            ObjectIsOpKind::StringOrStringWrapper => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Load instance type from map.
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map,
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                let bitfield2 = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<Map>(map),
                    &AccessBuilder::for_map_bit_field2(),
                );
                let elements_kind = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(bitfield2),
                    ConstOrV::<Word32, u32>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(
                                ((ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32
                            ),
                            ConstOrV::<Word32, u32>::from_v(elements_kind)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                let mut check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::new(
                        ((ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32,
                    ),
                    ConstOrV::<Word32, u32>::from_v(elements_kind),
                );
                goto!(this, done, check);
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_float_is(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<Float32>::cast::<Float>(value);
                    let diff = AssemblerOpInterfaceMachineLoweringReducer::float32_sub::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                    );
                    return AssemblerOpInterfaceMachineLoweringReducer::float32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(diff),
                        ConstOrV::<Float32, f32>::from_v(diff),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        let value_f64 = V::<Float64>::cast::<Float>(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value_f64)
                            )
                        ),
                        ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value_f64)
                            )
                        ),
                        ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi = AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(hi),
                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto!(
                    this,
                    done,
                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(hi),
                        ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)
                    )
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Finite => {
                let diff = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::from_v(diff),
                )
            }
            NumericKind::Integer => {
                let trunc = AssemblerOpInterfaceMachineLoweringReducer::float64_round_to_zero::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(trunc),
                );
                AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::new(0.0),
                )
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let trunc = AssemblerOpInterfaceMachineLoweringReducer::float64_round_to_zero::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(trunc),
                );
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(diff),
                            ConstOrV::<Float64, f64>::new(0.0)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                let in_range = AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::float64_abs::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(trunc),
                    )),
                    ConstOrV::<Float64, f64>::new(MAX_SAFE_INTEGER),
                );
                goto!(this, done, in_range);
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int32_overflow_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(v32)
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Checking -0.
                            goto_if!(
                                this,
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(value_f64)
                                            )
                                        ),
                                        ConstOrV::<Word32, u32>::new(0)
                                    ),
                                    BranchHint::None
                                ),
                                done,
                                0
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int32_overflow_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(v32)
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Checking -0.
                            goto_if!(
                                this,
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(value_f64)
                                            )
                                        ),
                                        ConstOrV::<Word32, u32>::new(0)
                                    ),
                                    BranchHint::None
                                ),
                                done,
                                0
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let add = AssemblerOpInterfaceMachineLoweringReducer::int32_add_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(v32),
                    ConstOrV::<Word32, u32>::from_v(v32),
                );
                let overflow = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 1>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    add,
                );
                goto_if!(this, ConditionWithHint::new(overflow, BranchHint::None), done, 0);
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 = AssemblerOpInterfaceMachineLoweringReducer::bitcast_float64_to_word64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(value64),
                        ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo = AssemblerOpInterfaceMachineLoweringReducer::float64_extract_low_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    goto_if_not!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value_lo),
                                ConstOrV::<Word32, u32>::new(MINUS_ZERO_LO_BITS as u32)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    let value_hi = AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                    goto!(
                        this,
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(value_hi),
                            ConstOrV::<Word32, u32>::new(MINUS_ZERO_HI_BITS as u32)
                        )
                    );
                    let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(diff),
                    ConstOrV::<Word32, u32>::new(0),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value(
        this: *mut Self,
        input: V<Object>,
        kind: NumericKind,
        input_rep: FloatRepresentation,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        match kind {
            NumericKind::Finite
            | NumericKind::Integer
            | NumericKind::SafeInteger
            | NumericKind::Int32
            | NumericKind::Smi => {
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
            }
            NumericKind::MinusZero | NumericKind::NaN => {
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
            }
            NumericKind::Float64Hole | NumericKind::Float64Undefined | NumericKind::Float64UndefinedOrHole => {
                unreachable!();
            }
        }
        let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            SharedFlag::new(false),
        );
        goto_if_not!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Map>(map),
                    V::<MaybeObject>::from_v::<Map>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)
                        )
                    )
                ),
                BranchHint::None
            ),
            done,
            0
        );
        let value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(input),
        );
        goto!(
            this,
            done,
            AssemblerOpInterfaceMachineLoweringReducer::float64_is::<(), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
                kind
            )
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_convert(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOpKind,
        to: ConvertOpKind,
    ) -> V<Object> {
        match to {
            ConvertOpKind::Number => {
                if matches!(from, ConvertOpKind::PlainPrimitive) {
                    V::<Object>::from_v::<Number>(
                        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_plain_primitive_to_number(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &PlainPrimitiveToNumberArguments { input: V::<UnionBooleanSmi>::cast::<Object>(input) },
                        ),
                    )
                } else {
                    V::<Object>::from_v::<Number>(
                        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_to_number(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &StringToNumberArguments { input: V::<String>::cast::<Object>(input) },
                        ),
                    )
                }
            }
            ConvertOpKind::Boolean => {
                V::<Object>::from_v::<Boolean>(AssemblerOpInterfaceMachineLoweringReducer::call_builtin_to_boolean(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &ToBooleanArguments { input },
                ))
            }
            ConvertOpKind::String => V::<Object>::from_v::<String>(
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_number_to_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NumberToStringArguments { input: V::<Number>::cast::<Object>(input) },
                ),
            ),
            ConvertOpKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Smi>>,
                    done = Label::<LabelBase<false, Smi>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Smi>,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input,
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(V::<Smi>::cast::<Object>(input)),
                );
                let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Float64, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    &AccessBuilder::for_heap_number_or_oddball_value(),
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Smi>,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::reversible_float64_to_int32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                ),
                            ),
                        ),
                    ),
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Smi>,
                        TupleBoolV<V<Smi>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Object>::from_v::<Smi>(result)
            }
            ConvertOpKind::HeapObject => {
                rt::object!(ScopedVar<HeapObject, AssemblerMachineLoweringReducer>, result = ScopedVar::<HeapObject, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<HeapObject>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, V::<HeapObject>::cast::<Object>(input)));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        input,
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var::<HeapObject, AssemblerMachineLoweringReducer>::assign::<
                                V<HeapObject>,
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                List1GraphEmitter,
                            >(
                                result as *mut Var<HeapObject, AssemblerMachineLoweringReducer>,
                                V::<HeapObject>::from_v::<HeapNumber>(
                                    AssemblerOpInterfaceMachineLoweringReducer::convert_int32_to_heap_number::<
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Smi>::cast::<Object>(input),
                                        ),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                Var::<HeapObject, AssemblerMachineLoweringReducer>::to_object_v::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                >(result as *const Var<HeapObject, AssemblerMachineLoweringReducer>)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                let input_w64 = V::<Word64>::cast::<Untagged>(input);
                rt::object!(
                    Label<LabelBase<false, BigInt>>,
                    done = Label::<LabelBase<false, BigInt>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, BigInt>,
                    *const TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                        this,
                        V::<Word32>::invalid(),
                        V::<Word64>::invalid(),
                    )),
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::new(BitField::<u32, 8, 24, u32>::encode::<
                            { BitField::<u32, 8, 24, u32>::MAX },
                            { BIT_FIELD_SHIFT_8 },
                        >(1)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::word64_shift_right_logical(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ConstOrV::<Word32, u32>::new((63 - BIT_FIELD_SHIFT_0) as u32),
                                    ),
                                ),
                            ),
                        ),
                    );
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterfaceMachineLoweringReducer::word64_shift_right_arithmetic(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(input_w64),
                        ConstOrV::<Word32, u32>::new(63),
                    );
                    let absolute_value = AssemblerOpInterfaceMachineLoweringReducer::word64_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::word64_bitwise_xor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(input_w64),
                                ConstOrV::<Word64, usize>::from_v(sign_mask),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(sign_mask),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(this, bitfield, absolute_value)),
                    );
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                            this,
                            AssemblerOpInterfaceMachineLoweringReducer::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                bitfield,
                            ),
                            input_w64,
                        )),
                    );
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, BigInt>,
                        TupleBoolV<V<BigInt>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<BigInt>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v::<Smi>(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(input_w32),
                            ));
                        }
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            overflow = Label::<LabelBase_2<false>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        Self::tag_smi_or_overflow(this, input_w32, overflow, done);
                        let is_bound_979 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase_2<false>,
                            TupleBool,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            overflow,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                        if is_bound_979 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Number>,
                                *const TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                                    Self::allocate_heap_number::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                        this,
                                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(input_w32),
                                        ),
                                    ),
                                ),
                            );
                        }
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                    ConstOrV::<Word32, u32>::new(Smi::MAX_VALUE as u32),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                                AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerMachineLoweringReducer,
                                List1GraphEmitter,
                            >(
                                this,
                                AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                ),
                            )),
                        );
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            outside_smi_range =
                                Label::<LabelBase_2<false>>::construct::<
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                    AssemblerMachineLoweringReducer,
                                >(
                                    this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                                )
                        );
                        let v32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                        );
                        let v64 = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(v32),
                        );
                        goto_if_not_4!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(v64),
                                    ConstOrV::<Word64, usize>::from_v(input_w64)
                                ),
                                BranchHint::None
                            ),
                            outside_smi_range
                        );
                        Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                        let is_bound_1016 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase_2<false>,
                            TupleBool,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            outside_smi_range,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                        if is_bound_1016 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Number>,
                                *const TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                TupleV<V<Number>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                                    Self::allocate_heap_number::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                        this,
                                        AssemblerOpInterfaceMachineLoweringReducer::change_int64_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ),
                                    ),
                                ),
                            );
                        }
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::uint64_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(input_w64),
                                    ConstOrV::<Word64, usize>::new(Smi::MAX_VALUE as usize),
                                ),
                                BranchHint::None,
                            ),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                                AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(input_w64),
                                        ),
                                    ),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerMachineLoweringReducer,
                                List1GraphEmitter,
                            >(
                                this,
                                AssemblerOpInterfaceMachineLoweringReducer::change_int64_to_float64(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(input_w64),
                                ),
                            )),
                        );
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else {
                    let input_f64 = V::<Float64>::cast::<Untagged>(input);
                    rt::object!(
                        Label<LabelBase<false, Number>>,
                        done = Label::<LabelBase<false, Number>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase_2<false>>,
                        outside_smi_range = Label::<LabelBase_2<false>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int32_overflow_undefined(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(input_f64),
                    );
                    goto_if_not_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                ConstOrV::<Float64, f64>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(v32)
                                    )
                                )
                            ),
                            BranchHint::None
                        ),
                        outside_smi_range
                    );
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word32, u32>::from_v(v32),
                                                ConstOrV::<Word32, u32>::new(0),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto_if!(this, ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), outside_smi_range);
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                    let is_bound_1062 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        outside_smi_range,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                    if is_bound_1062 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerMachineLoweringReducer,
                                List1GraphEmitter,
                            >(
                                this, input_f64
                            )),
                        );
                    }
                    let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Number>,
                        TupleBoolV<V<Number>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<JSPrimitive>::from_v::<Number>(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                    )
                } else {
                    V::<Float64>::cast::<Untagged>(input)
                };
                V::<JSPrimitive>::from_v::<HeapNumber>(Self::allocate_heap_number::<
                    AssemblerMachineLoweringReducer,
                    List1GraphEmitter,
                >(this, f64_input))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                let input_f64 = V::<Float64>::cast::<Untagged>(input);
                rt::object!(
                    LabelHeapNumber,
                    done = LabelHeapNumber::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    allocate_heap_number = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::float64_is_nan::<(), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        input_f64,
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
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
                                high_word = OptionalV::<Word32>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(input_f64),
                                    ),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                                    LabelBase<false, Union<HeapNumber, Undefined>>,
                                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(high_word.value()),
                                            ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Undefined>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::undefined_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                );
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<Word32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(input_f64),
                                        ),
                                    );
                                }
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                                    LabelBase<false, Union<HeapNumber, Undefined>>,
                                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    TupleV<V<Union<HeapNumber, Undefined>>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(high_word.value()),
                                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32),
                                        ),
                                        BranchHint::None,
                                    ),
                                    done,
                                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Undefined>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::undefined_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                );
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Union<HeapNumber, Undefined>>,
                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                        Self::allocate_heap_number::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                            this, input_f64,
                        ),
                    ),
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Union<HeapNumber, Undefined>>,
                        TupleBoolV<V<Union<HeapNumber, Undefined>>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Union<HeapNumber, Undefined>>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                V::<JSPrimitive>::from_v::<Smi>(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                ))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(V::<Word32>::cast::<Untagged>(input), BranchHint::None),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Boolean>,
                                *const TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<True>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::true_value(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Boolean>,
                                *const TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<False>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::false_value(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Boolean>,
                        TupleBoolV<V<Boolean>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Boolean>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                let input_w32 = V::<Word32>::cast::<Untagged>(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_char_code::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                        >(
                            this,
                            AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(input_w32),
                                ConstOrV::<Word32, u32>::new(0xFFFF),
                            ),
                        ))
                    }
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_code_point::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                        >(
                            this, input_w32, UnicodeEncoding::UTF32
                        ))
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_word_to_smi_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertWordToSmiOrDeoptOpInputInterpretation,
        feedback: *const FeedbackSource,
    ) -> V<JSPrimitive> {
        if eq(input_rep.base, RegisterRepresentation::word32().base) {
            let input_w32 = V::<Word32>::cast::<Untagged>(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let test = AssemblerOpInterfaceMachineLoweringReducer::int32_add_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(input_w32),
                    ConstOrV::<Word32, u32>::from_v(input_w32),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 1>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        test,
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v::<Smi>(
                    AssemblerOpInterfaceMachineLoweringReducer::bitcast_word32_to_smi_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 0>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            test,
                        ),
                    ),
                )
            } else {
                let check = AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(input_w32),
                    ConstOrV::<Word32, u32>::new(Smi::MAX_VALUE as u32),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v::<Smi>(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(input_w32),
                ))
            }
        } else {
            let input_w64 = V::<Word64>::cast::<Untagged>(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let i32_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(input_w64),
                );
                let check = AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(i32_),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(input_w64),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                let test = AssemblerOpInterfaceMachineLoweringReducer::int32_add_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(i32_),
                    ConstOrV::<Word32, u32>::from_v(i32_),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 1>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        test,
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v::<Smi>(
                    AssemblerOpInterfaceMachineLoweringReducer::bitcast_word32_to_smi_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 0>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            test,
                        ),
                    ),
                )
            } else {
                let check = AssemblerOpInterfaceMachineLoweringReducer::uint64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(input_w64),
                    ConstOrV::<Word64, usize>::new(Smi::MAX_VALUE as usize),
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v::<Smi>(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                        ),
                    ),
                ))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged(
        this: *mut Self,
        object: V<JSPrimitive>,
        kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        match kind {
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Smi>::cast::<JSPrimitive>(object),
                    ))
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Smi>::cast::<JSPrimitive>(object)
                                    )
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                    Float64,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<JSPrimitive>(object),
                                    &AccessBuilder::for_heap_number_or_oddball_value(),
                                );
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::reversible_float64_to_int32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(value)
                                    )
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Word32>(result)
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                            ),
                            BranchHint::True,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<JSPrimitive>(object),
                            ),
                        ),
                    );
                    let number = AssemblerOpInterfaceMachineLoweringReducer::convert_plain_primitive_to_number(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<UnionBooleanSmi>::cast::<JSPrimitive>(object),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<Number>(number),
                            ),
                            BranchHint::None,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<Number>(number),
                            ),
                        ),
                    );
                    let f64_ = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapNumber>::cast::<Number>(number),
                    );
                    goto!(
                        this,
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::js_truncate_float64_to_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(f64_)
                        )
                    );
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Word32>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Smi>::cast::<JSPrimitive>(object),
                        )),
                    ))
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word64>>,
                        done = Label::<LabelBase<false, Word64>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word64>,
                                    *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                    TupleV<V<Word64>>,
                                    TupleConstOrV<ConstOrV<Word64, usize>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(
                                                AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<Smi>::cast::<JSPrimitive>(object),
                                                ),
                                            ),
                                        ),
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                    Float64,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<JSPrimitive>(object),
                                    &AccessBuilder::for_heap_number_or_oddball_value(),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                    LabelBase<false, Word64>,
                                    *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                    TupleV<V<Word64>>,
                                    TupleConstOrV<ConstOrV<Word64, usize>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::reversible_float64_to_int64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(value),
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Word64>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            goto!(
                                this,
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                            goto!(
                                this,
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::reversible_float64_to_uint32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value)
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word32>(result)
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit => {
                V::<Untagged>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<JSPrimitive>(object),
                    V::<MaybeObject>::from_v::<True>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<True>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                ))
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<JSPrimitive>(object),
                            )),
                        ),
                    )
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                    LabelBase<false, Float64>,
                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                    TupleV<V<Float64>>,
                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(
                                                AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<Smi>::cast::<JSPrimitive>(object),
                                                ),
                                            ),
                                        ),
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                    Float64,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<JSPrimitive>(object),
                                    &AccessBuilder::for_heap_number_or_oddball_value(),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                    LabelBase<false, Float64>,
                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                    TupleV<V<Float64>>,
                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1GraphEmitter,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    done,
                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Float64>(result)
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                    rt::scoped!(ScopedVar<Float64, AssemblerMachineLoweringReducer>, result = ScopedVar::<Float64, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                Var::<Float64, AssemblerMachineLoweringReducer>::assign::<
                                    ConstOrV<Float64, f64>,
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                    List1GraphEmitter,
                                >(
                                    &raw mut result.base,
                                    ConstOrV::<Float64, f64>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(
                                                AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<Smi>::cast::<JSPrimitive>(object),
                                                ),
                                            ),
                                        ),
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                Var::<Float64, AssemblerMachineLoweringReducer>::assign::<
                                    ConstOrV<Float64, f64>,
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                    List1GraphEmitter,
                                >(
                                    &raw mut result.base,
                                    ConstOrV::<Float64, f64>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_constant_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            boxed_float::Float64::from_bits(HOLE_NAN_INT64),
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    Var::<Float64, AssemblerMachineLoweringReducer>::to_untagged_v::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    >(&raw const result.base)
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole) {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object)
                            ),
                            BranchHint::None
                        ),
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<JSPrimitive>(object)
                            ))
                        )
                    );
                    goto_if_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<JSPrimitive>(object),
                                V::<MaybeObject>::from_v::<TheHole>(
                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<TheHole>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::the_hole_value(
                                            (*this).factory as *mut FactoryBase<Factory>
                                        )
                                    )
                                )
                            ),
                            BranchHint::True
                        ),
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::float64_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            boxed_float::Float64::from_bits(HOLE_NAN_INT64)
                        )
                    );
                    let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Float64, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<JSPrimitive>(object),
                        &AccessBuilder::for_heap_number_value(),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value),
                    );
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Float64>(result)
                } else {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object)
                            ),
                            BranchHint::True
                        ),
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<JSPrimitive>(object)
                            ))
                        )
                    );
                    let number = AssemblerOpInterfaceMachineLoweringReducer::convert_plain_primitive_to_number(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<UnionBooleanSmi>::cast::<JSPrimitive>(object),
                    );
                    goto_if_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<Number>(number)
                            ),
                            BranchHint::None
                        ),
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<Number>(number)
                            ))
                        )
                    );
                    let f64_ = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapNumber>::cast::<Number>(number),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(f64_),
                    );
                    let mut result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Float64>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<JSPrimitive>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<JSPrimitive>(object)),
                                SharedFlag::new(false),
                            );
                            goto_if_3!(
                                this,
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::undefined_map::<Isolate>(
                                                    (*this).factory as *mut FactoryBase<Factory>
                                                )
                                            )
                                        )
                                    ),
                                    BranchHint::None
                                ),
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::float64_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    boxed_float::Float64::undefined_nan()
                                )
                            );
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<
                                            AssemblerData,
                                            _,
                                            _,
                                        >(
                                            Self::asm(this)
                                        ));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            let value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                            let silenced_value =
                                AssemblerOpInterfaceMachineLoweringReducer::float64_silence_nan::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt(
        this: *mut Self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        match to_kind {
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32 => {
                if matches!(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object,
                        ),
                        frame_state,
                        DeoptimizeReason::NotASmi,
                        feedback,
                    );
                    V::<Untagged>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Smi>::cast::<Object>(object),
                    ))
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            object,
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Smi>::cast::<Object>(object)
                                    )
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    object,
                                    SharedFlag::new(false),
                                );
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::heap_number_map(
                                                    (*this).factory as *mut FactoryBase<Factory>,
                                                ),
                                            ),
                                        ),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::NotAHeapNumber,
                                    feedback,
                                );
                                let heap_number_value =
                                    AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<HeapNumber>::cast::<Object>(object),
                                    );
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::change_float64_to_int32_or_deopt(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        heap_number_value,
                                        frame_state,
                                        minus_zero_mode,
                                        *feedback
                                    )
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Untagged>::from_v::<Word32>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<Object>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                SharedFlag::new(false),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::heap_number_map(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                            let heap_number_value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<HeapNumber>::cast::<Object>(object),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceMachineLoweringReducer::change_float64_to_additive_safe_integer_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<Object>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                SharedFlag::new(false),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::heap_number_map(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                            let heap_number_value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<HeapNumber>::cast::<Object>(object),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_float64_to_int64_or_deopt(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        heap_number_value,
                                        frame_state,
                                        minus_zero_mode,
                                        *feedback,
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let untagged = AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Smi>::cast::<Object>(object),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(untagged),
                                    ConstOrV::<Word32, u32>::new(0),
                                ),
                                frame_state,
                                DeoptimizeReason::LostPrecision,
                                feedback,
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_uint64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(untagged),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                SharedFlag::new(false),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::heap_number_map(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                ),
                                frame_state,
                                DeoptimizeReason::NotAHeapNumber,
                                feedback,
                            );
                            let heap_number_value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<HeapNumber>::cast::<Object>(object),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_float64_to_uint64_or_deopt(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        heap_number_value,
                                        frame_state,
                                        minus_zero_mode,
                                        *feedback,
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // In the Smi case, just convert to int32 and then float64.
                // Otherwise, check heap numberness and load the number.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<Object>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                    Self::convert_heap_object_to_float64_or_deopt::<
                                        AssemblerMachineLoweringReducer,
                                        List1GraphEmitter,
                                    >(
                                        this, object, frame_state, from_kind, feedback, OptionalV::<Map>::nullopt()
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
            // TODO(nicohartmann): Consider merging this into
            // convert_heap_object_to_float64_or_deopt.
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::HoleyFloat64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<Object>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                                SharedFlag::new(false),
                            );
                            goto_if_3!(
                                this,
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::undefined_map::<Isolate>(
                                                    (*this).factory as *mut FactoryBase<Factory>
                                                )
                                            )
                                        )
                                    ),
                                    BranchHint::None
                                ),
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::float64_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    boxed_float::Float64::undefined_nan()
                                )
                            );
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<
                                            AssemblerData,
                                            _,
                                            _,
                                        >(
                                            Self::asm(this)
                                        ));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            if matches!(
                                from_kind,
                                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined
                            ) {
                                from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                            }
                            let value = Self::convert_heap_object_to_float64_or_deopt::<
                                AssemblerMachineLoweringReducer,
                                List1GraphEmitter,
                            >(
                                this, object, frame_state, from_kind, feedback, OptionalV::<Map>::from_v(map)
                            );
                            let silenced_value =
                                AssemblerOpInterfaceMachineLoweringReducer::float64_silence_nan::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Float64>,
                                *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                TupleV<V<Float64>>,
                                TupleConstOrV<ConstOrV<Float64, f64>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // In the Smi case, just convert to intptr_t.
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Smi>::cast::<Object>(object),
                                            ),
                                        ),
                                    ),
                                ),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                SharedFlag::new(false),
                            );
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let heap_number_value =
                                            AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<HeapNumber>::cast::<Object>(object),
                                            );
                                        // Perform Turbofan's "CheckedFloat64ToIndex"
                                        let i64_ = AssemblerOpInterfaceMachineLoweringReducer::truncate_float64_to_int64_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(heap_number_value));
                                        // The TruncateKind above means there will be a precision loss
                                        // in case INT64_MAX input is passed, but that precision loss
                                        // would not be detected and would not lead to a deoptimization
                                        // from the first check. But in this case, we'll deopt anyway
                                        // because of the following checks.
                                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(
                                                    AssemblerOpInterfaceMachineLoweringReducer::change_int64_to_float64(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        ConstOrV::<Word64, usize>::from_v(i64_),
                                                    ),
                                                ),
                                                ConstOrV::<Float64, f64>::from_v(heap_number_value),
                                            ),
                                            frame_state,
                                            DeoptimizeReason::LostPrecisionOrNaN,
                                            feedback,
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AssemblerOpInterfaceMachineLoweringReducer::int_ptr_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word64, usize>::from_v(i64_),
                                                ConstOrV::<Word64, usize>::new(MAX_SAFE_INTEGER_UINT64),
                                            ),
                                            frame_state,
                                            DeoptimizeReason::NotAnArrayIndex,
                                            feedback,
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AssemblerOpInterfaceMachineLoweringReducer::int_ptr_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word64, usize>::new(MAX_SAFE_INTEGER_UINT64.wrapping_neg()),
                                                ConstOrV::<Word64, usize>::from_v(i64_),
                                            ),
                                            frame_state,
                                            DeoptimizeReason::NotAnArrayIndex,
                                            feedback,
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                            LabelBase<false, Word64>,
                                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                            TupleV<V<Word64>>,
                                            TupleConstOrV<ConstOrV<Word64, usize>>,
                                            (),
                                            (),
                                            (),
                                            (),
                                            List1GraphEmitter,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            done,
                                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(i64_),
                                        );
                                    } else if iteration == 1 && {
                                        bound =
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                &raw mut state,
                                            ) as i32;
                                        bound
                                    } != 0
                                    {
                                        let is_string_map = AssemblerOpInterfaceMachineLoweringReducer::is_string_map(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<HeapObject>::from_v::<Map>(map),
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            is_string_map,
                                            frame_state,
                                            DeoptimizeReason::NotAString,
                                            feedback,
                                        );
                                        // TODO(nicohartmann@): We might introduce a Turboshaft way for
                                        // constructing call descriptors.
                                        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                                            AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                                            1,
                                            1,
                                        );
                                        SignatureBuilder::<MachineSignature, MachineType>::add_return(
                                            &raw mut builder,
                                            MachineType::Int32(),
                                        );
                                        SignatureBuilder::<MachineSignature, MachineType>::add_param(
                                            &raw mut builder,
                                            MachineType::TaggedPointer(),
                                        );
                                        let desc = Linkage::get_simplified_c_descriptor(
                                            AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                                            SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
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
                                            AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                                            std::ptr::null::<JSWasmCallParameters>(),
                                        );
                                        let callee = AssemblerOpInterfaceMachineLoweringReducer::external_constant_external_reference(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::string_to_array_index_function());
                                        // NOTE: String::to_array_index() currently returns int32_t.
                                        let index = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<AnyOrNone>(
                                                AssemblerOpInterfaceMachineLoweringReducer::call::<AnyOrNone>(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<CallTarget>::from_op_index(callee),
                                                    initializer_list::of(&[object.base]),
                                                    ts_desc,
                                                    OpEffects::new().can_call_anything(),
                                                ),
                                            )),
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AssemblerOpInterfaceMachineLoweringReducer::word_ptr_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word64, usize>::from_v(index),
                                                ConstOrV::<Word64, usize>::new(usize::MAX),
                                            ),
                                            frame_state,
                                            DeoptimizeReason::NotAnArrayIndex,
                                            feedback,
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                            LabelBase<false, Word64>,
                                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                            TupleV<V<Word64>>,
                                            TupleConstOrV<ConstOrV<Word64, usize>>,
                                            (),
                                            (),
                                            (),
                                            (),
                                            List1GraphEmitter,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            done,
                                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(index),
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        this: *mut Self,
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
                    rt::scoped!(ScopedVar<Object, AssemblerMachineLoweringReducer>, tagged = ScopedVar::<Object, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::True,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                Var::<Object, AssemblerMachineLoweringReducer>::assign::<
                                    V<Object>,
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                    List1GraphEmitter,
                                >(
                                    &raw mut tagged.base, V::<Object>::from_v::<JSPrimitive>(object)
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                Var::<Object, AssemblerMachineLoweringReducer>::assign::<
                                    V<Object>,
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                    List1GraphEmitter,
                                >(
                                    &raw mut tagged.base,
                                    V::<Object>::from_v::<Smi>(
                                        AssemblerOpInterfaceMachineLoweringReducer::smi_zero_constant_assembler(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ),
                                    ),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Smi>::cast::<Object>(Var::<Object, AssemblerMachineLoweringReducer>::to_object_v_2::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(&raw const tagged.base)),
                    ));
                }
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            goto!(
                                this,
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            if matches!(
                                input_assumptions,
                                TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole
                            ) {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound =
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterfaceMachineLoweringReducer::is_the_hole(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            V::<Object>::from_v::<JSPrimitive>(object),
                                                        ),
                                                        BranchHint::True,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                            bound
                                        } != 0
                                        {
                                            // Hole -> undefined -> NaN -> truncates to zero.
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                LabelBase<false, Word32>,
                                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                                TupleV<V<Word32>>,
                                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                                (),
                                                (),
                                                (),
                                                (),
                                                List1GraphEmitter,
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                done,
                                                &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            let number_value = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                            goto!(
                                this,
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::js_truncate_float64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(number_value)
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word32>(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let bitfield = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(object),
                    &AccessBuilder::for_bigint_bitfield(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(bitfield),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let lsd = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                Word64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_bigint_least_significant_digit64(),
                            );
                            let sign = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield),
                                ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                            );
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0 && {
                                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConditionWithHint::new(
                                                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word32, u32>::from_v(sign),
                                                    ConstOrV::<Word32, u32>::new(1),
                                                ),
                                                BranchHint::None,
                                            ),
                                            &raw mut state,
                                        ) as i32;
                                        bound
                                    } != 0
                                    {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                            LabelBase<false, Word64>,
                                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                            TupleV<V<Word64>>,
                                            TupleConstOrV<ConstOrV<Word64, usize>>,
                                            (),
                                            (),
                                            (),
                                            (),
                                            List1GraphEmitter,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            done,
                                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(
                                                AssemblerOpInterfaceMachineLoweringReducer::word64_sub(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word64, usize>::new(0),
                                                    ConstOrV::<Word64, usize>::from_v(lsd),
                                                ),
                                            ),
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word64>,
                                *const TupleConstOrV<ConstOrV<Word64, usize>>,
                                TupleV<V<Word64>>,
                                TupleConstOrV<ConstOrV<Word64, usize>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleConstOrV::<ConstOrV<Word64, usize>>::new(lsd),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word64>(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object) {
                    // Perform Smi check.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::from_v::<JSPrimitive>(object),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<MaybeObject>::from_v::<JSPrimitive>(object),
                                                V::<MaybeObject>::from_v::<Smi>(
                                                    AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                                                        (),
                                                        (),
                                                        (),
                                                        (),
                                                        (),
                                                        (),
                                                    >(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        ConstOrV::<Word32, u32>::new(0)
                                                    )
                                                )
                                            )
                                        ),
                                        ConstOrV::<Word32, u32>::new(0)
                                    )
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    // Otherwise fall through into HeapObject case.
                }
                // Check if {object} is a falsey root or the true value.
                // Undefined is the first root, so it's the smallest possible pointer
                // value, which means we don't have to subtract it for the range check.
                let object_as_word32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::bitcast_heap_object_to_word_ptr_4(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<HeapObject>::cast::<JSPrimitive>(object),
                        ),
                    ),
                );
                let true_as_word32 = AssemblerOpInterfaceMachineLoweringReducer::word32_constant_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    crate::static_roots::TrueValue,
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(object_as_word32),
                            ConstOrV::<Word32, u32>::from_v(true_as_word32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(object_as_word32),
                            ConstOrV::<Word32, u32>::from_v(true_as_word32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                // Load the map of {object}.
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(object),
                    SharedFlag::new(false),
                );
                if !Self::depend_on_no_undetectable_objects_protector(this) {
                    // Check if the {object} is undetectable and immediately return false.
                    let bitfield =
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<Map>(map),
                            &AccessBuilder::for_map_bit_field(),
                        );
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield),
                                ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Check if {object} is a HeapNumber.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::heap_number_map(
                                                    (*this).factory as *mut FactoryBase<Factory>,
                                                ),
                                            ),
                                        ),
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // For HeapNumber {object}, just check that its value is not 0.0, -0.0
                            // or NaN.
                            let number_value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<HeapNumber>::cast::<JSPrimitive>(object),
                            );
                            goto!(
                                this,
                                done,
                                AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::new(0.0),
                                    ConstOrV::<Float64, f64>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_abs::<(), (), (), (), (), ()>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(number_value)
                                        )
                                    )
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Check if {object} is a BigInt.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::bigint_map::<Isolate>(
                                                    (*this).factory as *mut FactoryBase<Factory>,
                                                ),
                                            ),
                                        ),
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let bitfield = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                Word32,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_bigint_bitfield(),
                            );
                            goto!(
                                this,
                                done,
                                Self::is_non_zero::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                    this,
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(bitfield),
                                        ConstOrV::<Word32, u32>::new(BIT_FIELD_MASK_8)
                                    )
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // All other values that reach here are true.
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word32>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // In the Smi case, just convert to int32.
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(input),
                ),
                BranchHint::True,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Smi>::cast::<JSPrimitive>(input),
            )),
        );
        // Otherwise, check that it's a heap number or oddball and truncate the
        // value to int32.
        let number_value =
            Self::convert_heap_object_to_float64_or_deopt::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                this,
                V::<Object>::from_v::<JSPrimitive>(input),
                frame_state,
                input_requirement,
                feedback,
                OptionalV::<Map>::nullopt(),
            );
        goto!(
            this,
            done,
            AssemblerOpInterfaceMachineLoweringReducer::js_truncate_float64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Float64, f64>::from_v(number_value)
            )
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        V::from_v::<Word32>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object(
        this: *mut Self,
        value: V<JSPrimitive>,
        native_context: V<Context>,
        global_proxy: V<JSGlobalProxy>,
        mode: ConvertReceiverMode,
    ) -> V<Object> {
        match mode {
            ConvertReceiverMode::NullOrUndefined => V::<Object>::from_v::<JSGlobalProxy>(global_proxy),
            ConvertReceiverMode::NotNullOrUndefined | ConvertReceiverMode::Any => {
                rt::object!(
                    Label<LabelBase<false, Object>>,
                    done = Label::<LabelBase<false, Object>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check if {value} is already a JSReceiver (or null/undefined).
                rt::object!(
                    Label<LabelBase_2<false>>,
                    convert_to_object = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<JSPrimitive>(value)
                        ),
                        BranchHint::False
                    ),
                    convert_to_object
                );
                goto_if_not_4!(
                    this,
                    ConditionWithHint::new(
                        Self::js_any_is_not_primitive_heap_object::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<JSPrimitive>(value),
                            V::<Map>::invalid()
                        ),
                        BranchHint::True
                    ),
                    convert_to_object
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Object>,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Object>>::from_u_2::<V<JSPrimitive>, JSPrimitive>(value),
                );
                // Wrap the primitive {value} into a JSPrimitiveWrapper.
                let is_bound_1918 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    convert_to_object,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_1918 {
                    if !matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
                        // Replace the {value} with the {global_proxy}.
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<JSPrimitive>(value),
                                    V::<MaybeObject>::from_v::<Undefined>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Undefined>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::undefined_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                ),
                                BranchHint::False,
                            ),
                            done,
                            &TupleV::<V<Object>>::from_u_2::<V<JSGlobalProxy>, JSGlobalProxy>(global_proxy),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<JSPrimitive>(value),
                                    V::<MaybeObject>::from_v::<Null>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Null>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            FactoryBase::<Factory>::null_value(
                                                (*this).factory as *mut FactoryBase<Factory>,
                                            ),
                                        ),
                                    ),
                                ),
                                BranchHint::False,
                            ),
                            done,
                            &TupleV::<V<Object>>::from_u_2::<V<JSGlobalProxy>, JSGlobalProxy>(global_proxy),
                        );
                    }
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Object>,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<Object>>::from_u_2::<V<JSReceiver>, JSReceiver>(
                            AssemblerOpInterfaceMachineLoweringReducer::call_builtin_context_to_object(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                native_context,
                                &ToObjectArguments { input: V::<Object>::from_v::<JSPrimitive>(value) },
                            ),
                        ),
                    );
                }
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Object>,
                        TupleBoolV<V<Object>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_new_cons_string(
        this: *mut Self,
        length: V<Word32>,
        first: V<String>,
        second: V<String>,
    ) -> V<ConsString> {
        rt::scoped!(ScopedVar<Map, AssemblerMachineLoweringReducer>, map = ScopedVar::<Map, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
        // Determine the instance types of {first} and {second}.
        let first_encoding = Self::get_string_encoding::<AssemblerMachineLoweringReducer>(this, first);
        let second_encoding = Self::get_string_encoding::<AssemblerMachineLoweringReducer>(this, second);
        // Determine the proper map for the resulting ConsString.
        // If either of {first} or {second} is a 2-byte string, then we create a
        // 2-byte string. If both {first} and {second} are one-byte strings, we
        // create a new 1-byte string.
        if matches!(first_encoding, MachineLoweringReducerStringEncoding::TwoByte)
            || matches!(second_encoding, MachineLoweringReducerStringEncoding::TwoByte)
        {
            Var::<Map, AssemblerMachineLoweringReducer>::assign::<
                V<Map>,
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                List1GraphEmitter,
            >(
                &raw mut map.base,
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::cons_two_byte_string_map::<Isolate>(
                        (*this).factory as *mut FactoryBase<Factory>,
                    ),
                ),
            );
        } else if matches!(first_encoding, MachineLoweringReducerStringEncoding::OneByte)
            && matches!(second_encoding, MachineLoweringReducerStringEncoding::OneByte)
        {
            Var::<Map, AssemblerMachineLoweringReducer>::assign::<
                V<Map>,
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                List1GraphEmitter,
            >(
                &raw mut map.base,
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::cons_one_byte_string_map::<Isolate>(
                        (*this).factory as *mut FactoryBase<Factory>,
                    ),
                ),
            );
        } else {
            let all_ones_mask: i32 = -1;
            let first_type: V<Word32> = if matches!(first_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let first_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<String>(first),
                    SharedFlag::new(false),
                );
                AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    first_map,
                )
            } else {
                AssemblerOpInterfaceMachineLoweringReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    all_ones_mask,
                )
            };
            let second_type: V<Word32> = if matches!(second_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let second_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<String>(second),
                    SharedFlag::new(false),
                );
                AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    second_map,
                )
            } else {
                AssemblerOpInterfaceMachineLoweringReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    all_ones_mask,
                )
            };
            let instance_type = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(first_type),
                ConstOrV::<Word32, u32>::from_v(second_type),
            );
            let encoding = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(STRING_ENCODING_MASK),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(encoding),
                                    ConstOrV::<Word32, u32>::new(kTwoByteStringTag),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var::<Map, AssemblerMachineLoweringReducer>::assign::<
                            V<Map>,
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            List1GraphEmitter,
                        >(
                            &raw mut map.base,
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::cons_two_byte_string_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var::<Map, AssemblerMachineLoweringReducer>::assign::<
                            V<Map>,
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            List1GraphEmitter,
                        >(
                            &raw mut map.base,
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::cons_one_byte_string_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>,
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        // Allocate the resulting ConsString.
        let mut string = AssemblerOpInterfaceMachineLoweringReducer::allocate_2::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                size_of::<ConsString>() as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            Var::<Map, AssemblerMachineLoweringReducer>::to_any_v::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
            >(&raw const map.base),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_name_raw_hash_field(),
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Name::EMPTY_HASH_FIELD,
            )),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_string_length(),
            V::<Any>::from_v::<Word32>(length),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_cons_string_first(),
            V::<Any>::from_v::<String>(first),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_cons_string_second(),
            V::<Any>::from_v::<String>(second),
        );
        AssemblerOpInterfaceMachineLoweringReducer::finish_initialization::<ConsString>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
        )
    }

    #[inline]
    pub unsafe fn reduce_new_array(
        this: *mut Self,
        mut length: V<Word64>,
        kind: NewArrayOpKind,
        allocation_type: AllocationType,
    ) -> V<Union<FixedArray, FixedDoubleArray>> {
        rt::object!(
            LabelFixedArray,
            done = LabelFixedArray::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word_ptr_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(length),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_u_2::<V<FixedArray>, FixedArray>(
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<FixedArray>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::empty_fixed_array((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        // Compute the effective size of the backing store.
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let size_log2: isize;
        let array_map: Handle<Map>;
        let access: ElementAccess;
        let the_hole_value: V<Any>;
        match kind {
            NewArrayOpKind::Double => {
                size_log2 = DOUBLE_SIZE_LOG2 as isize;
                array_map = FactoryBase::<Factory>::fixed_double_array_map::<Isolate>(
                    (*this).factory as *mut FactoryBase<Factory>,
                );
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedDoubleArray::offset_of_data_start(),
                    Type::number_or_hole(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value =
                    V::<Any>::from_v::<Float64>(AssemblerOpInterfaceMachineLoweringReducer::float64_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        boxed_float::Float64::from_bits(HOLE_NAN_INT64),
                    ));
            }
            NewArrayOpKind::Object => {
                size_log2 = TAGGED_SIZE_LOG2 as isize;
                array_map = FactoryBase::<Factory>::fixed_array_map((*this).factory as *mut FactoryBase<Factory>);
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedArray::offset_of_data_start_fixed_array(),
                    Type::any(),
                    MachineType::AnyTagged(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value =
                    V::<Any>::from_v::<TheHole>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<
                        TheHole,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        FactoryBase::<Factory>::the_hole_value((*this).factory as *mut FactoryBase<Factory>),
                    ));
            }
        }
        let size = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_left(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(length),
                ConstOrV::<Word32, u32>::new(size_log2 as u32),
            )),
            ConstOrV::<Word64, usize>::new(access.header_size as usize),
        );
        // Allocate the result and initialize the header.
        let mut uninitialized_array =
            AssemblerOpInterfaceMachineLoweringReducer::allocate_2::<Union<FixedArray, FixedDoubleArray>>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                allocation_type,
                AllocationAlignment::TaggedAligned,
            );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<Union<FixedArray, FixedDoubleArray>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut uninitialized_array,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array_map,
            )),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<Union<FixedArray, FixedDoubleArray>>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut uninitialized_array,
            &AccessBuilder::for_fixed_array_length(),
            V::<Any>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(length),
            )),
        );
        rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, index = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct::<
                            ReduceNewArrayClosure<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            >,
                        >(
                            t.p(),
                            ReduceNewArrayClosure::<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            > {
                                this_: this,
                                index,
                                length: &raw mut length,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_2071 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_2071 {
                AssemblerOpInterfaceMachineLoweringReducer::initialize_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut uninitialized_array,
                    &raw const access,
                    Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_v::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    >(index as *const Var<Word64, AssemblerMachineLoweringReducer>),
                    the_hole_value,
                );
                // Advance the {index}.
                Var::<Word64, AssemblerMachineLoweringReducer>::assign::<
                    ConstOrV<Word64, usize>,
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    List1GraphEmitter,
                >(
                    index as *mut Var<Word64, AssemblerMachineLoweringReducer>,
                    ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_const_or_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(index as *const Var<Word64, AssemblerMachineLoweringReducer>),
                        ConstOrV::<Word64, usize>::new(1),
                    )),
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_2071 = false;
            }
        }
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_u(
                AssemblerOpInterfaceMachineLoweringReducer::finish_initialization::<Union<FixedArray, FixedDoubleArray>>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut uninitialized_array,
                ),
            ),
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            TupleBoolV<V<Union<FixedArray, FixedDoubleArray>>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max(
        this: *mut Self,
        array: V<JSArray>,
        kind: DoubleArrayMinMaxOpKind,
    ) -> V<Number> {
        let is_max = matches!(kind, DoubleArrayMinMaxOpKind::Max);
        // Iterate the elements and find the result.
        let mut array_length = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceMachineLoweringReducer::load_field::<Smi, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_DOUBLE_ELEMENTS),
                ),
            )),
        );
        let elements = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSArray>(array),
            &AccessBuilder::for_js_object_elements(),
        );
        rt::object!(ScopedVar<Float64, AssemblerMachineLoweringReducer>, result = ScopedVar::<Float64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Float64, f64>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, ConstOrV::<Float64, f64>::new(if is_max { -f64::INFINITY } else { f64::INFINITY })));
        rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, index = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct::<
                            ReduceDoubleArrayMinMaxClosure<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            >,
                        >(
                            t.p(),
                            ReduceDoubleArrayMinMaxClosure::<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                AssemblerMachineLoweringReducer,
                            > {
                                this_: this,
                                index,
                                array_length: &raw mut array_length,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_2101 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_2101 {
                let element =
                    AssemblerOpInterfaceMachineLoweringReducer::load_non_array_buffer_element::<Object, Float64>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        elements,
                        &AccessBuilder::for_fixed_double_array_element(),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(index as *const Var<Word64, AssemblerMachineLoweringReducer>),
                    );
                Var::<Float64, AssemblerMachineLoweringReducer>::assign::<
                    ConstOrV<Float64, f64>,
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    List1GraphEmitter,
                >(
                    result as *mut Var<Float64, AssemblerMachineLoweringReducer>,
                    ConstOrV::<Float64, f64>::from_v(if is_max {
                        AssemblerOpInterfaceMachineLoweringReducer::float64_max::<(), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<Float64, AssemblerMachineLoweringReducer>::to_float64_const_or_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                result as *const Var<Float64, AssemblerMachineLoweringReducer>
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    } else {
                        AssemblerOpInterfaceMachineLoweringReducer::float64_min::<(), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<Float64, AssemblerMachineLoweringReducer>::to_float64_const_or_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                result as *const Var<Float64, AssemblerMachineLoweringReducer>
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    }),
                );
                Var::<Word64, AssemblerMachineLoweringReducer>::assign::<
                    ConstOrV<Word64, usize>,
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    List1GraphEmitter,
                >(
                    index as *mut Var<Word64, AssemblerMachineLoweringReducer>,
                    ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_const_or_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(index as *const Var<Word64, AssemblerMachineLoweringReducer>),
                        ConstOrV::<Word64, usize>::new(1),
                    )),
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_2101 = false;
            }
        }
        AssemblerOpInterfaceMachineLoweringReducer::convert_float64_to_number(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Var::<Float64, AssemblerMachineLoweringReducer>::to_float64_v::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
            >(result as *const Var<Float64, AssemblerMachineLoweringReducer>),
            CheckForMinusZeroMode::CheckForMinusZero,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_field_by_index(this: *mut Self, object: V<Object>, field_index: V<Word32>) -> V<Object> {
        // Index encoding (see `src/objects/field-index-inl.h`):
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let index = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(field_index),
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            double_field = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if field is a mutable double field.
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(index)
                            )
                        ),
                        ConstOrV::<Word32, u32>::new(1)
                    )),
                    ConstOrV::<Word32, u32>::new(1)
                ),
                BranchHint::False
            ),
            double_field
        );
        // The field is a proper Tagged field on {object}. The {index} is
        // shifted to the left by one in the code below.

        // Check if field is in-object or out-of-object.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::int_ptr_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(index),
                                ConstOrV::<Word64, usize>::new(0),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // The field is located in the properties backing store of {object}.
                    // The {index} is equal to the negated out of property index plus 1.
                    let properties =
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object,
                            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                        );
                    let out_of_object_index = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::new(0),
                        ConstOrV::<Word64, usize>::from_v(index),
                    );
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            properties.base,
                            OptionalOpIndex::from_op_index(out_of_object_index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                            (TAGGED_SIZE_LOG2 - 1) as u8,
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Object>,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<Object>>::from_u(result),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // This field is located in the {object} itself.
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object.base,
                            OptionalOpIndex::from_op_index(index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            JSObject::HEADER_SIZE,
                            (TAGGED_SIZE_LOG2 - 1) as u8,
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Object>,
                        *const TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        TupleV<V<Object>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<Object>>::from_u(result),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let is_bound_2162 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            double_field,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_2162 {
            // If field is a Double field, either unboxed in the object on 64 bit
            // architectures, or a mutable HeapNumber.
            let double_index = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_right_arithmetic(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(index),
                ConstOrV::<Word32, u32>::new(1),
            );
            rt::object!(
                Label<LabelBase<false, Object>>,
                loaded_field = Label::<LabelBase<false, Object>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // Check if field is in-object or out-of-object.
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::int_ptr_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(double_index),
                                    ConstOrV::<Word64, usize>::new(0),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        let properties =
                            AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                            );
                        let out_of_object_index = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::new(0),
                            ConstOrV::<Word64, usize>::from_v(double_index),
                        );
                        let result = V::<Object>::from_op_index(
                            AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                properties.base,
                                OptionalOpIndex::from_op_index(out_of_object_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                                TAGGED_SIZE_LOG2 as u8,
                            ),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            loaded_field,
                            &TupleV::<V<Object>>::from_u(result),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        // The field is located in the {object} itself.
                        let result = V::<Object>::from_op_index(
                            AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object.base,
                                OptionalOpIndex::from_op_index(double_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                JSObject::HEADER_SIZE,
                                TAGGED_SIZE_LOG2 as u8,
                            ),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Object>,
                            *const TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            TupleV<V<Object>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            loaded_field,
                            &TupleV::<V<Object>>::from_u(result),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            let (is_bound_2190, field) = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                LabelBase<false, Object>,
                TupleBoolV<V<Object>>,
                List1GraphEmitter,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                loaded_field,
                SourceLocation::current_if_debug(),
            )
            .parts();
            if is_bound_2190 {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Object>,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            field,
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Object>>::from_u(field),
                );
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    field,
                    SharedFlag::new(false),
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Object>,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Object>>::from_u(field),
                );
                let value = AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapNumber>::cast::<Object>(field),
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                    LabelBase<false, Object>,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Object>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                        AssemblerMachineLoweringReducer,
                        List1GraphEmitter,
                    >(this, value)),
                );
            }
        }
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_load_dictionary_field(
        this: *mut Self,
        object: V<JSReceiver>,
        receiver: V<Object>,
        context: V<Context>,
        frame_state: V<LazyFrameState>,
        raw_index: usize,
        name: NameRef,
        feedback: *const FeedbackSource,
        is_super: bool,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        let index = InternalIndex::new(raw_index);
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let properties = AssemblerOpInterfaceMachineLoweringReducer::load_field::<HeapObject, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSReceiver>(object),
            &AccessBuilder::for_js_object_properties_or_hash(),
        );
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
            .wrapping_add(index.as_int().wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE));
        let max_index =
            entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
        let length = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(properties),
            &AccessBuilder::for_fixed_array_length(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::new(max_index as u32),
                                ConstOrV::<Word32, u32>::from_v(length),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let key_offset =
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
                    let key = AssemblerOpInterfaceMachineLoweringReducer::load_tagged_field::<Object>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<HeapObject>(properties),
                        key_offset,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<MaybeObject>::from_v::<Object>(key),
                                                V::<MaybeObject>::from_v::<Name>(
                                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<
                                                        Name,
                                                    >(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        NameRef::object(&raw const name),
                                                    ),
                                                ),
                                            ),
                                            BranchHint::True,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                            {
                                let details_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                    entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX),
                                );
                                let details = AssemblerOpInterfaceMachineLoweringReducer::load_tagged_field::<Smi>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<HeapObject>(properties),
                                    details_offset,
                                );
                                let details_int = AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    details,
                                );
                                let kind = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(details_int),
                                    ConstOrV::<Word32, u32>::new(<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND),
                                );
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound =
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConditionWithHint::new(
                                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            ConstOrV::<Word32, u32>::from_v(kind),
                                                            ConstOrV::<Word32, u32>::new(
                                                                <BitField<PropertyKind, 0, 1>>::encode(
                                                                    PropertyKind::Data,
                                                                ),
                                                            ),
                                                        ),
                                                        BranchHint::True,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                            bound
                                        } != 0
                                        {
                                            let value_offset =
                                                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                                    entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX),
                                                );
                                            let value = AssemblerOpInterfaceMachineLoweringReducer::load_tagged_field::<
                                                Object,
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<Object>::from_v::<HeapObject>(properties),
                                                value_offset,
                                            );
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                LabelBase<false, Object>,
                                                *const TupleV<V<Object>>,
                                                TupleV<V<Object>>,
                                                TupleV<V<Object>>,
                                                (),
                                                (),
                                                (),
                                                (),
                                                List1GraphEmitter,
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                done,
                                                &TupleV::<V<Object>>::from_u(value),
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let fallback_result: V<JSAny> = if is_super {
            AssemblerOpInterfaceMachineLoweringReducer::call_builtin_lazy_frame_state_context_load_super_ic(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &LoadSuperICArguments {
                    receiver,
                    lookup_start_object: V::<Object>::from_v::<JSReceiver>(object),
                    name: AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Name>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        NameRef::object(&raw const name),
                    ),
                    slot: V::<Object>::from_op_index(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_index_constant_assembler(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FeedbackSource::index(feedback),
                        ),
                    ),
                    vector: V::<HeapObject>::from_v::<FeedbackVector>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<FeedbackVector>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            (*feedback).vector,
                        ),
                    ),
                },
                lazy_deopt_on_throw,
            )
        } else {
            AssemblerOpInterfaceMachineLoweringReducer::call_builtin_lazy_frame_state_context_load_ic(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &LoadICArguments {
                    object: V::<Object>::from_v::<JSReceiver>(object),
                    name: AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Name>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        NameRef::object(&raw const name),
                    ),
                    slot: V::<Object>::from_op_index(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_index_constant_assembler(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FeedbackSource::index(feedback),
                        ),
                    ),
                    vector: V::<HeapObject>::from_v::<FeedbackVector>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<FeedbackVector>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            (*feedback).vector,
                        ),
                    ),
                },
                lazy_deopt_on_throw,
            )
        };
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_u_2::<V<JSAny>, JSAny>(fallback_result),
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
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
                let result = AssemblerOpInterfaceMachineLoweringReducer::int_add_check_overflow_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    left,
                    right,
                    rep,
                );
                let overflow = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word, 1>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceMachineLoweringReducer::projection_tuple_word::<Word, 0>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                    rep.base,
                )
            }
            WordBinopDeoptOnOverflowOpKind::SignedSub => {
                let result = AssemblerOpInterfaceMachineLoweringReducer::int_sub_check_overflow_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    left,
                    right,
                    rep,
                );
                let overflow = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word, 1>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                );
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceMachineLoweringReducer::projection_tuple_word::<Word, 0>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                    rep.base,
                )
            }
            WordBinopDeoptOnOverflowOpKind::SignedMul => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
                    let result = AssemblerOpInterfaceMachineLoweringReducer::int32_mul_check_overflow(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                    );
                    let overflow = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 1>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        result,
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    let value = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 0>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        result,
                    );
                    if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word32, u32>::from_v(value),
                                                ConstOrV::<Word32, u32>::new(0),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(
                                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_or(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word32, u32>::from_v(left_w32),
                                                    ConstOrV::<Word32, u32>::from_v(right_w32),
                                                ),
                                            ),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::MinusZero,
                                        &raw const feedback,
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    V::<Word>::from_v::<Word32>(value)
                } else {
                    let result = AssemblerOpInterfaceMachineLoweringReducer::int64_mul_check_overflow(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(left)),
                        ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(right)),
                    );
                    let overflow = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word64, 1>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        result,
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    V::<Word>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::projection_word64::<32, 0>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        result,
                    ))
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedDiv => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
                    // Check if the {rhs} is a known power of two.
                    let mut divisor: i32 = 0;
                    if (*AssemblerOpInterfaceMachineLoweringReducer::matcher(
                        (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                            as *const AssemblerOpInterfaceMachineLoweringReducer,
                    ))
                    .match_power_of_two_word32_constant(V::<Any>::from_v::<Word32>(right_w32), &raw mut divisor)
                    {
                        // Since we know that {rhs} is a power of two, we can perform a fast
                        // check to see if the relevant least significant bits of the {lhs}
                        // are all zero, and if so we know that we can perform a division
                        // safely (and fast by doing an arithmetic - aka sign preserving -
                        // right shift on {lhs}).
                        let check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(left_w32),
                                    ConstOrV::<Word32, u32>::new(divisor.wrapping_sub(1) as u32),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            check,
                            frame_state,
                            DeoptimizeReason::LostPrecision,
                            &raw const feedback,
                        );
                        V::<Word>::from_v::<Word32>(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_shift_right_arithmetic_shift_out_zeros(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(left_w32),
                                ConstOrV::<Word32, u32>::new(which_power_of_two_i32(divisor) as u32),
                            ),
                        )
                    } else {
                        rt::object!(
                            Label<LabelBase<false, Word32>>,
                            done = Label::<LabelBase<false, Word32>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        // Check if {rhs} is positive (and not zero).
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word32, u32>::new(0),
                                                ConstOrV::<Word32, u32>::from_v(right_w32),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto!(
                                        this,
                                        done,
                                        AssemblerOpInterfaceMachineLoweringReducer::int32_div(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::from_v(right_w32)
                                        )
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    // Check if {rhs} is zero.
                                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(right_w32),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::DivisionByZero,
                                        &raw const feedback,
                                    );
                                    // Check if {lhs} is zero, as that would produce minus zero.
                                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        frame_state,
                                        DeoptimizeReason::MinusZero,
                                        &raw const feedback,
                                    );
                                    // Check if {lhs} is MIN_INT and {rhs} is -1, in which case we'd
                                    // have to return -kMinInt, which is not representable as Word32.
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(MIN_INT as u32)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceMachineLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(u32::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration += 1;
                                        }
                                    }
                                    goto!(
                                        this,
                                        done,
                                        AssemblerOpInterfaceMachineLoweringReducer::int32_div(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::from_v(right_w32)
                                        )
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                        let value = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        let lossless = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left_w32),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_mul(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value),
                                ConstOrV::<Word32, u32>::from_v(right_w32),
                            )),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            lossless,
                            frame_state,
                            DeoptimizeReason::LostPrecision,
                            &raw const feedback,
                        );
                        V::<Word>::from_v::<Word32>(value)
                    }
                } else {
                    let left_w64 = V::<Word64>::cast::<Word>(left);
                    let right_w64 = V::<Word64>::cast::<Word>(right);
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // Check if {lhs} is kMinInt64 and {rhs} is -1, in which case we'd
                    // have to return -kMinInt64, which is not representable as Word64.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(left_w64),
                                            ConstOrV::<Word64, usize>::new(isize::MIN as usize),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word64, usize>::from_v(right_w64),
                                        ConstOrV::<Word64, usize>::new(usize::MAX),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::Overflow,
                                    &raw const feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    V::<Word>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::int64_div(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(left_w64),
                        ConstOrV::<Word64, usize>::from_v(right_w64),
                    ))
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedMod => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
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
                        Label<LabelBase<false, Word32>>,
                        rhs_checked = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                            AssemblerMachineLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if {rhs} is not strictly positive.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::int32_less_than_or_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(right_w32),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        BranchHint::None,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // Negate {rhs}, might still produce a negative result in case of
                                // -2^31, but that is handled safely below.
                                let temp = AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::new(0),
                                    ConstOrV::<Word32, u32>::from_v(right_w32),
                                );
                                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    temp,
                                    frame_state,
                                    DeoptimizeReason::DivisionByZero,
                                    &raw const feedback,
                                );
                                goto!(this, rhs_checked, temp);
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                goto!(this, rhs_checked, right_w32);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let rhs_value = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        rhs_checked,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                        BranchHint::None,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // The {lhs} is a negative integer. This is very unlikely and
                                // we intentionally don't use the build_uint32_mod() here, which
                                // would try to figure out whether {rhs} is a power of two,
                                // since this is intended to be a slow-path.
                                let temp = AssemblerOpInterfaceMachineLoweringReducer::uint32_mod(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::new(0),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::from_v(rhs_value),
                                );
                                // Check if we would have to return -0.
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(temp),
                                        ConstOrV::<Word32, u32>::new(0),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::MinusZero,
                                    &raw const feedback,
                                );
                                goto!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(0),
                                        ConstOrV::<Word32, u32>::from_v(temp)
                                    )
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                // The {lhs} is a non-negative integer.
                                goto!(
                                    this,
                                    done,
                                    Self::build_uint32_mod::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                        this, left_w32, rhs_value
                                    )
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                    V::<Word>::from_v::<Word32>(result)
                } else {
                    let left_w64 = V::<Word64>::cast::<Word>(left);
                    let right_w64 = V::<Word64>::cast::<Word>(right);
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // While the mod-result cannot overflow, the underlying instruction is
                    // `idiv` and will trap when the accompanying div-result overflows.
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word64, usize>::from_v(left_w64),
                                            ConstOrV::<Word64, usize>::new(isize::MIN as usize),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    AssemblerOpInterfaceMachineLoweringReducer::word64_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word64, usize>::from_v(right_w64),
                                        ConstOrV::<Word64, usize>::new(usize::MAX),
                                    ),
                                    frame_state,
                                    DeoptimizeReason::Overflow,
                                    &raw const feedback,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    V::<Word>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::int64_mod(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(left_w64),
                        ConstOrV::<Word64, usize>::from_v(right_w64),
                    ))
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedDiv => {
                let left_w32 = V::<Word32>::cast::<Word>(left);
                let right_w32 = V::<Word32>::cast::<Word>(right);
                // Check if the {rhs} is a known power of two.
                let mut divisor: i32 = 0;
                if (*AssemblerOpInterfaceMachineLoweringReducer::matcher(
                    (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const AssemblerOpInterfaceMachineLoweringReducer,
                ))
                .match_power_of_two_word32_constant(V::<Any>::from_v::<Word32>(right_w32), &raw mut divisor)
                {
                    // Since we know that {rhs} is a power of two, we can perform a fast
                    // check to see if the relevant least significant bits of the {lhs}
                    // are all zero, and if so we know that we can perform a division
                    // safely (and fast by doing a logical - aka zero extending - right
                    // shift on {lhs}).
                    let check = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(left_w32),
                                ConstOrV::<Word32, u32>::new(divisor.wrapping_sub(1) as u32),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(0),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        check,
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        &raw const feedback,
                    );
                    V::<Word>::from_v::<Word32>(AssemblerOpInterfaceMachineLoweringReducer::word32_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::new(which_power_of_two_i32(divisor) as u32),
                    ))
                } else {
                    // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(right_w32),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // Perform the actual unsigned integer division.
                    let value = AssemblerOpInterfaceMachineLoweringReducer::uint32_div(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                    );
                    // Check if the remainder is non-zero.
                    let lossless = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(right_w32),
                            ConstOrV::<Word32, u32>::from_v(value),
                        )),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        lossless,
                        frame_state,
                        DeoptimizeReason::LostPrecision,
                        &raw const feedback,
                    );
                    V::<Word>::from_v::<Word32>(value)
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedMod => {
                let left_w32 = V::<Word32>::cast::<Word>(left);
                let right_w32 = V::<Word32>::cast::<Word>(right);
                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::DivisionByZero,
                    &raw const feedback,
                );
                V::<Word>::from_v::<Word32>(
                    Self::build_uint32_mod::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                        this, left_w32, right_w32,
                    ),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        frame_state: V<EagerFrameState>,
        kind: BigIntBinopOpKind,
    ) -> V<BigInt> {
        let builtin = Self::get_builtin_for_bigint_binop(this, kind);
        match kind {
            BigIntBinopOpKind::Add
            | BigIntBinopOpKind::Sub
            | BigIntBinopOpKind::BitwiseAnd
            | BigIntBinopOpKind::BitwiseXor
            | BigIntBinopOpKind::ShiftLeft
            | BigIntBinopOpKind::ShiftRightArithmetic => {
                let result =
                    V::<Numeric>::from_op_index(Self::call_builtin_for_bigint_op::<
                        AssemblerMachineLoweringReducer,
                        List1GraphEmitter,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig.
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Numeric>(result),
                    ),
                    frame_state,
                    DeoptimizeReason::BigIntTooBig,
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast::<Numeric>(result)
            }
            BigIntBinopOpKind::Mul | BigIntBinopOpKind::Div | BigIntBinopOpKind::Mod => {
                let result =
                    V::<Numeric>::from_op_index(Self::call_builtin_for_bigint_op::<
                        AssemblerMachineLoweringReducer,
                        List1GraphEmitter,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 1 is returned to signal
                // TerminationRequested.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<MaybeObject>::from_v::<Numeric>(result),
                                            V::<MaybeObject>::from_v::<Smi>(
                                                AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word32, u32>::new(1),
                                                ),
                                            ),
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceMachineLoweringReducer::call_runtime_no_arguments::<
                                Object,
                                { TerminateExecution::FUNCTION as i32 },
                                TerminateExecution,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Context>::from_v::<NativeContext>(
                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<NativeContext>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        NativeContextRef::object(&JSHeapBroker::target_native_context((*this).broker)),
                                    ),
                                ),
                                &NoArguments { _empty: 0 },
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<
                                AssemblerData,
                                _,
                                _,
                            >(
                                Self::asm(this)
                            ));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig or DivisionByZero.
                AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Numeric>(result),
                    ),
                    frame_state,
                    if matches!(kind, BigIntBinopOpKind::Mul) {
                        DeoptimizeReason::BigIntTooBig
                    } else {
                        DeoptimizeReason::DivisionByZero
                    },
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast::<Numeric>(result)
            }
            BigIntBinopOpKind::BitwiseOr => {
                V::<BigInt>::from_op_index(Self::call_builtin_for_bigint_op::<
                    AssemblerMachineLoweringReducer,
                    List1GraphEmitter,
                >(
                    this, builtin, initializer_list::of(&[left.base, right.base])
                ))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_comparison(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        kind: BigIntComparisonOpKind,
    ) -> V<Boolean> {
        match kind {
            BigIntComparisonOpKind::Equal => V::<Boolean>::from_op_index(Self::call_builtin_for_bigint_op::<
                AssemblerMachineLoweringReducer,
                List1GraphEmitter,
            >(
                this,
                builtin::BigIntEqual,
                initializer_list::of(&[left.base, right.base]),
            )),
            BigIntComparisonOpKind::LessThan => V::<Boolean>::from_op_index(Self::call_builtin_for_bigint_op::<
                AssemblerMachineLoweringReducer,
                List1GraphEmitter,
            >(
                this,
                builtin::BigIntLessThan,
                initializer_list::of(&[left.base, right.base]),
            )),
            BigIntComparisonOpKind::LessThanOrEqual => V::<Boolean>::from_op_index(Self::call_builtin_for_bigint_op::<
                AssemblerMachineLoweringReducer,
                List1GraphEmitter,
            >(
                this,
                builtin::BigIntLessThanOrEqual,
                initializer_list::of(&[left.base, right.base]),
            )),
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_unary(this: *mut Self, input: V<BigInt>, kind: BigIntUnaryOpKind) -> V<BigInt> {
        V::<BigInt>::from_op_index(
            Self::call_builtin_for_bigint_op::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                this,
                builtin::BigIntUnaryMinus,
                initializer_list::of(&[input.base]),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_string_at(
        this: *mut Self,
        string: V<String>,
        pos: V<Word64>,
        kind: StringAtOpKind,
    ) -> V<Word32> {
        if matches!(kind, StringAtOpKind::CharCode) {
            rt::object!(
                Label<LabelBase<false, Word32>>,
                done = Label::<LabelBase<false, Word32>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let cst = (*AssemblerOpInterfaceMachineLoweringReducer::matcher(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceMachineLoweringReducer,
            ))
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<String>(string));
            if !cst.is_null() && matches!((*cst).kind, ConstantOpKind::HeapObject) {
                // For constant SeqString, we have a fast-path that doesn't run through
                // the loop. It requires fewer loads (we only load the map once, but not
                // the instance type), uses static 1/2-byte, and only uses a single
                // comparison to check that the string has indeed the correct SeqString
                // map.
                rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
                let ref_ = make_ref_handle_heap_object((*this).broker, ConstantOp::handle(cst));
                if ObjectRef::is_string(&raw const ref_.base) {
                    let str_ = ObjectRef::as_string(&raw const ref_.base);
                    let map = HeapObjectRef::map(&raw const str_.base.base, (*this).broker);
                    if MapRef::is_seq_string_map(&raw const map) {
                        let dynamic_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<String>(string),
                            SharedFlag::new(false),
                        );
                        let expected_map = MapRef::object(&raw const map);
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<MaybeObject>::from_v::<Map>(dynamic_map),
                                                V::<MaybeObject>::from_v::<Map>(
                                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<
                                                        Map,
                                                    >(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        expected_map,
                                                    ),
                                                ),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    let one_byte = MapRef::is_one_byte_string_map(&raw const map);
                                    goto!(
                                        this,
                                        done,
                                        Self::load_from_seq_string::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                            this,
                                            V::<Object>::from_v::<String>(string),
                                            pos,
                                            AssemblerOpInterfaceMachineLoweringReducer::word32_constant_i32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                one_byte as i32
                                            )
                                        )
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
            }
            rt::object!(
                Label<LabelBase_2<false>>,
                seq_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                cons_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                sliced_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                thin_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // TODO(dmercadier): the runtime label should be deferred, and because
            // Labels/Blocks don't have deferred annotation, we achieve this by
            // marking all branches to this Label as UNLIKELY, but 1) it's easy to
            // forget one, and 2) it makes the code less clear: `if(x) {} else
            // if(likely(y)) {} else {}` looks like `y` is more likely than `x`, but
            // it just means that `y` is more likely than `!y`.
            rt::object!(
                Label<LabelBase_2<false>>,
                runtime = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // We need a loop here to properly deal with indirect strings
            // (SlicedString, ConsString and ThinString).
            rt::object!(
                LoopLabel_2,
                loop_ = LoopLabel_2::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, SourceLocation::current_if_debug())
            );
            rt::object!(ScopedVar<String, AssemblerMachineLoweringReducer>, receiver = ScopedVar::<String, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<String>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, string));
            rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, position = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, ConstOrV::<Word64, usize>::from_v(pos)));
            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<
                LabelBase_2<true>,
                LabelBaseBlockData_2<true>,
                optional<tuple_0>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
            let mut run_loop_2644 =
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_loop::<
                    LabelBase_2<true>,
                    LabelBaseBlockData_2<true>,
                    optional<tuple_0>,
                    TupleBool,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()
                )
                .parts()
                .0;
            while run_loop_2644 {
                let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    >(receiver as *const Var<String, AssemblerMachineLoweringReducer>),
                    SharedFlag::new(false),
                );
                let map_bits = AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceMachineLoweringReducer::bitcast_tagged_to_word_ptr_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<Map>(map),
                        ),
                    ),
                );
                // Check the string map ranges in dense increasing order, to avoid
                // needing to subtract away the lower bound.
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::SEQ_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    seq_string
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::EXTERNAL_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    external_string
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::CONS_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    cons_string
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::SLICED_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    sliced_string
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::THIN_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    thin_string
                );
                AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<AssemblerData, _, _>(
                    Self::asm(this),
                ));
                let is_bound_2698 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    seq_string,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2698 {
                    let is_one_byte = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(map_bits),
                                ConstOrV::<Word32, u32>::new(STRING_MAP_ENCODING_MASK),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(ONE_BYTE_STRING_MAP_BIT),
                    );
                    goto!(
                        this,
                        done,
                        Self::load_from_seq_string::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                            this,
                            Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                receiver as *const Var<String, AssemblerMachineLoweringReducer>
                            ),
                            Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                position as *const Var<Word64, AssemblerMachineLoweringReducer>
                            ),
                            is_one_byte
                        )
                    );
                }
                let is_bound_2712 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    external_string,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2712 {
                    // We need to bailout to the runtime for uncached external
                    // strings.

                    let is_uncached_external_string =
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(map_bits),
                                ConstOrV::<Word32, u32>::new(
                                    UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first,
                                ),
                            )),
                            ConstOrV::<Word32, u32>::new(
                                UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING
                                    .second
                                    .wrapping_sub(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first),
                            ),
                        );
                    goto_if!(this, ConditionWithHint::new(is_uncached_external_string, BranchHint::False), runtime);
                    let data = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Any, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(receiver as *const Var<String, AssemblerMachineLoweringReducer>),
                        &AccessBuilder::for_external_string_resource_data(),
                    )
                    .base;
                    let is_two_byte = AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(map_bits),
                                ConstOrV::<Word32, u32>::new(STRING_MAP_ENCODING_MASK),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(TWO_BYTE_STRING_MAP_BIT),
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(is_two_byte, BranchHint::None),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let twobyte_size_log2: u8 = 1;
                                let value = V::<Word32>::from_op_index(
                                    AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        data,
                                        Var::<Word64, AssemblerMachineLoweringReducer>::to_optional_op_index::<
                                            MachineLoweringReducer<
                                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                            >,
                                        >(
                                            position as *const Var<Word64, AssemblerMachineLoweringReducer>
                                        ),
                                        LoadOpKind::aligned(BaseTaggedness::UntaggedBase),
                                        MemoryRepresentation::uint16(),
                                        0,
                                        twobyte_size_log2,
                                    ),
                                );
                                goto!(this, done, value);
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let onebyte_size_log2: u8 = 0;
                                let value = V::<Word32>::from_op_index(
                                    AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        data,
                                        Var::<Word64, AssemblerMachineLoweringReducer>::to_optional_op_index::<
                                            MachineLoweringReducer<
                                                EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                            >,
                                        >(
                                            position as *const Var<Word64, AssemblerMachineLoweringReducer>
                                        ),
                                        LoadOpKind::aligned(BaseTaggedness::UntaggedBase),
                                        MemoryRepresentation::uint8(),
                                        0,
                                        onebyte_size_log2,
                                    ),
                                );
                                goto!(this, done, value);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                let is_bound_2757 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    cons_string,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2757 {
                    let second = AssemblerOpInterfaceMachineLoweringReducer::load_field::<String, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(receiver as *const Var<String, AssemblerMachineLoweringReducer>),
                        &AccessBuilder::for_cons_string_second(),
                    );
                    goto_if_not_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<String>(second),
                                V::<MaybeObject>::from_v::<InternalizedString>(
                                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<
                                        InternalizedString,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::empty_string(
                                            (*this).factory as *mut FactoryBase<Factory>
                                        )
                                    )
                                )
                            ),
                            BranchHint::True
                        ),
                        runtime
                    );
                    Var::<String, AssemblerMachineLoweringReducer>::assign::<
                        V<String>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        receiver as *mut Var<String, AssemblerMachineLoweringReducer>,
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<String, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                receiver as *const Var<String, AssemblerMachineLoweringReducer>
                            ),
                            &AccessBuilder::for_cons_string_first(),
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<
                        LabelBase_2<true>,
                        LabelBaseBlockData_2<true>,
                        optional<tuple_0>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0)
                    );
                }
                let is_bound_2768 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    sliced_string,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2768 {
                    let offset = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Smi, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(receiver as *const Var<String, AssemblerMachineLoweringReducer>),
                        &AccessBuilder::for_sliced_string_offset(),
                    );
                    Var::<String, AssemblerMachineLoweringReducer>::assign::<
                        V<String>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        receiver as *mut Var<String, AssemblerMachineLoweringReducer>,
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<String, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                receiver as *const Var<String, AssemblerMachineLoweringReducer>
                            ),
                            &AccessBuilder::for_sliced_string_parent(),
                        ),
                    );
                    // Clamp accumulated offsets using 32-bit wrapping arithmetic to
                    // prevent out-of-sandbox reads under memory corruption (see
                    // b/519768343).
                    let position_32 = AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_const_or_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(position as *const Var<Word64, AssemblerMachineLoweringReducer>),
                    );
                    let new_position_32 = AssemblerOpInterfaceMachineLoweringReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(position_32),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            offset,
                        )),
                    );
                    Var::<Word64, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word64, usize>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        position as *mut Var<Word64, AssemblerMachineLoweringReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_uint_ptr(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                new_position_32,
                            ),
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<
                        LabelBase_2<true>,
                        LabelBaseBlockData_2<true>,
                        optional<tuple_0>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0)
                    );
                }
                let is_bound_2783 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    thin_string,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2783 {
                    Var::<String, AssemblerMachineLoweringReducer>::assign::<
                        V<String>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        receiver as *mut Var<String, AssemblerMachineLoweringReducer>,
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<String, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerMachineLoweringReducer>::to_object_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(
                                receiver as *const Var<String, AssemblerMachineLoweringReducer>
                            ),
                            &AccessBuilder::for_thin_string_actual(),
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<
                        LabelBase_2<true>,
                        LabelBaseBlockData_2<true>,
                        optional<tuple_0>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0)
                    );
                }
                let is_bound_2789 = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    runtime,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .0;
                if is_bound_2789 {
                    let value = AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::call_runtime::<
                            StringCharCodeAtArguments,
                            Smi,
                            { StringCharCodeAt::FUNCTION as i32 },
                            StringCharCodeAt,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<
                                AssemblerData,
                                _,
                                _,
                            >(
                                Self::asm(this)
                            )),
                            &StringCharCodeAtArguments {
                                string: Var::<String, AssemblerMachineLoweringReducer>::to_string_v::<
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                >(
                                    receiver as *const Var<String, AssemblerMachineLoweringReducer>
                                ),
                                index: V::<Number>::from_v::<Smi>(
                                    AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_const_or_v::<
                                                    MachineLoweringReducer<
                                                        EmitProjectionReducer<
                                                            AssemblerOpInterfaceMachineLoweringReducer,
                                                        >,
                                                    >,
                                                >(
                                                    position as *const Var<Word64, AssemblerMachineLoweringReducer>
                                                ),
                                            ),
                                        ),
                                    ),
                                ),
                            },
                        ),
                    );
                    goto!(this, done, value);
                }
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_loop::<
                    LabelBase_2<true>,
                    LabelBaseBlockData_2<true>,
                    optional<tuple_0>,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
                run_loop_2644 = false;
            }
            let result =
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1GraphEmitter,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts()
                .1;
            result
        } else {
            Self::load_surrogate_pair_at::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                this,
                string,
                OptionalV::<Word64>::new(),
                pos,
                UnicodeEncoding::UTF32,
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_string_length(this: *mut Self, string: V<String>) -> V<Word32> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold StringLength(Constant).
        AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<String>(string),
            &AccessBuilder::for_string_length(),
        )
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length(
        this: *mut Self,
        typed_array: V<JSTypedArray>,
        elements_kind: ElementsKind,
    ) -> V<Word64> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold
        // typed_array_length(Constant).
        let byte_length = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word64, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSTypedArray>(typed_array),
            &AccessBuilder::for_js_typed_array_byte_length(),
        );
        check!(
            !is_rab_gsab_typed_array_elements_kind(elements_kind),
            c"!IsRabGsabTypedArrayElementsKind(elements_kind)"
        );
        AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(byte_length),
            ConstOrV::<Word32, u32>::new(elements_kind_to_shift_size(elements_kind) as u32),
        )
    }

    #[inline]
    pub unsafe fn reduce_string_index_of(
        this: *mut Self,
        string: V<String>,
        search: V<String>,
        position: V<Smi>,
    ) -> V<Smi> {
        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_index_of(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &StringIndexOfArguments { s: string, search_string: search, start: position },
        )
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at(this: *mut Self, string: V<String>, index: V<Word64>) -> V<String> {
        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_from_code_point_at(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &StringFromCodePointAtArguments { receiver: string, position: index },
        )
    }

    #[inline]
    pub unsafe fn reduce_string_to_case_intl(
        this: *mut Self,
        string: V<String>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: StringToCaseIntlOpKind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<String> {
        if matches!(kind, StringToCaseIntlOpKind::Lower) {
            AssemblerOpInterfaceMachineLoweringReducer::call_builtin_lazy_frame_state_context_string_to_lower_case_intl(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &StringToLowerCaseIntlArguments { string },
                lazy_deopt_on_throw,
            )
        } else {
            AssemblerOpInterfaceMachineLoweringReducer::call_runtime_lazy_frame_state::<
                StringToUpperCaseIntlArguments,
                String,
                { StringToUpperCaseIntl::FUNCTION as i32 },
                StringToUpperCaseIntl,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &StringToUpperCaseIntlArguments { string },
                lazy_deopt_on_throw,
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_string_substring(
        this: *mut Self,
        string: V<String>,
        start: V<Word32>,
        end: V<Word32>,
    ) -> V<String> {
        let s = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(start),
        );
        let e = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(end),
        );
        // TODO(marja): This can be replaced with create_substring too, but we need
        // bounds checking outside.
        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_substring(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &StringSubstringArguments { string, from: s, to: e },
        )
    }

    #[inline]
    pub unsafe fn reduce_string_slice(
        this: *mut Self,
        string: V<String>,
        start: V<Word32>,
        end: V<Word32>,
    ) -> V<String> {
        let length = AssemblerOpInterfaceMachineLoweringReducer::string_length_machine_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            string,
        );
        // Avoid negating `start` and `end`, so that INT32_MIN is handled correctly.

        rt::scoped!(ScopedVar<Word32, AssemblerMachineLoweringReducer>, relative_start = ScopedVar::<Word32, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(start),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_start.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::from_v(start),
                        )),
                    );
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_start.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                        MachineLoweringReducer<
                                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                        >,
                                    >(&raw const relative_start.base),
                                    ConstOrV::<Word32, u32>::new(0),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                            Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(&raw const relative_start.base),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_start.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(start),
                                    ConstOrV::<Word32, u32>::from_v(length),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::from_v(start),
                            ConstOrV::<Word32, u32>::from_v(length),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        rt::scoped!(ScopedVar<Word32, AssemblerMachineLoweringReducer>, relative_end = ScopedVar::<Word32, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(end),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_end.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length),
                            ConstOrV::<Word32, u32>::from_v(end),
                        )),
                    );
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_end.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                        MachineLoweringReducer<
                                            EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                        >,
                                    >(&raw const relative_end.base),
                                    ConstOrV::<Word32, u32>::new(0),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                            Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(&raw const relative_end.base),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut relative_end.base,
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(end),
                                    ConstOrV::<Word32, u32>::from_v(length),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::from_v(end),
                            ConstOrV::<Word32, u32>::from_v(length),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // substring() and slice() handle end < start differently; return empty here
        // if end <= start.
        rt::scoped!(ScopedVar<String, AssemblerMachineLoweringReducer>, result = ScopedVar::<String, AssemblerMachineLoweringReducer>::new::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::int32_less_than_or_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                >(&raw const relative_end.base),
                                Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_const_or_v::<
                                    MachineLoweringReducer<
                                        EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    >,
                                >(&raw const relative_start.base),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<String, AssemblerMachineLoweringReducer>::assign::<
                        V<String>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut result.base,
                        V::<String>::from_v::<InternalizedString>(
                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<InternalizedString>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::empty_string((*this).factory as *mut FactoryBase<Factory>),
                            ),
                        ),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<String, AssemblerMachineLoweringReducer>::assign::<
                        V<String>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        &raw mut result.base,
                        Self::create_substring::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(
                            this,
                            string,
                            Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(&raw const relative_start.base),
                            Var::<Word32, AssemblerMachineLoweringReducer>::to_word32_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(&raw const relative_end.base),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<String, AssemblerMachineLoweringReducer>::to_string_v::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(&raw const result.base)
    }

    #[inline]
    pub unsafe fn reduce_string_concat(
        this: *mut Self,
        length: V<Smi>,
        left: V<String>,
        right: V<String>,
    ) -> V<String> {
        // TODO(nicohartmann@): Port StringBuilder once it is stable.
        AssemblerOpInterfaceMachineLoweringReducer::call_builtin_context_string_add_no_map_check(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(
                Self::asm(this),
            )),
            &StringAddNoMapCheckArguments { left, right },
        )
    }

    #[inline]
    pub unsafe fn reduce_string_comparison(
        this: *mut Self,
        left: V<String>,
        right: V<String>,
        kind: StringComparisonOpKind,
    ) -> V<Boolean> {
        match kind {
            StringComparisonOpKind::Equal => {
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Boolean>,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<String>(left),
                            V::<MaybeObject>::from_v::<String>(right),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<True>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                );
                Self::generate_string_equal_builtin_call::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                    this, left, right, done,
                );
                let result =
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                        LabelBase<false, Boolean>,
                        TupleBoolV<V<Boolean>>,
                        List1GraphEmitter,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            StringComparisonOpKind::LessThan => {
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_comparison::<
                    { builtin::StringLessThan },
                    { BuiltinStringComparison::<{ builtin::StringLessThan }>::FUNCTION_STRING_LESS_THAN },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &StringComparisonArguments::<{ builtin::StringLessThan }> { left, right },
                )
            }
            StringComparisonOpKind::LessThanOrEqual => {
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_string_comparison::<
                    { builtin::StringLessThanOrEqual },
                    {
                        BuiltinStringComparison::<{ builtin::StringLessThanOrEqual }>::FUNCTION_STRING_LESS_THAN_OR_EQUAL
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &StringComparisonArguments::<{ builtin::StringLessThanOrEqual }> { left, right },
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal(
        this: *mut Self,
        left: V<HeapObject>,
        right: V<HeapObject>,
    ) -> V<Boolean> {
        rt::object!(
            Label<LabelBase<false, Boolean>>,
            done = Label::<LabelBase<false, Boolean>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<HeapObject>(left),
                    V::<MaybeObject>::from_v::<HeapObject>(right),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<True>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        // This code is only used for strict equality. If either left or right
        // is not a string, then they must be non-equal (they cannot be the
        // same oddball, since that was checked above).

        let left_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(left),
            SharedFlag::new(false),
        );
        let left_instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            left_map,
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(left_instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<False>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        let right_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(right),
            SharedFlag::new(false),
        );
        let right_instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            right_map,
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(right_instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<False>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        Self::generate_string_equal_builtin_call::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this,
            V::<String>::cast::<HeapObject>(left),
            V::<String>::cast::<HeapObject>(right),
            done,
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Boolean>,
            TupleBoolV<V<Boolean>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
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
        this: *mut Self,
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
            let c = Operation::try_cast_op_mask_t::<
                ConstantOp,
                { OP_MASK_T_MASK_1095216660735 },
                { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
            >(AssemblerMachineLoweringReducer::get(Self::asm(this), value.base));
            if c.is_null() {
                return true;
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
            let map = HeapObjectRef::map_direct_read(
                &make_ref_handle_heap_object((*this).broker, ConstantOp::handle(c)),
                (*this).broker,
            );
            !map.has_value()
                || MapRef::is_seq_one_byte_string_map(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow()))
        };
        let always_bail = !can_be_seq_one_byte(receiver) || !can_be_seq_one_byte(compare_str);
        rt::object!(
            Label<LabelBase<false, Smi>>,
            done = Label::<LabelBase<false, Smi>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            bailout = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBaseWord32>,
            weight_compare = Label::<LabelBaseWord32>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let emit_bailout = move || {
            AssemblerOpInterfaceMachineLoweringReducer::call_builtin_lazy_frame_state_context_string_fast_locale_compare(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &StringFastLocaleCompareArguments { locale_compare_fn, left: receiver, right: compare_str, locales },
                lazy_deopt_on_throw,
            )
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
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        value
                    ),
                    BranchHint::None
                ),
                bailout
            );
            goto_if_not_4!(
                this,
                ConditionWithHint::new(
                    Self::is_seq_one_byte_string_map::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                        this,
                        AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            value,
                            SharedFlag::new(false)
                        )
                    ),
                    BranchHint::None
                ),
                bailout
            );
        };
        check_seq_1byte(receiver);
        check_seq_1byte(compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right type_error).
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Object>(receiver),
                    V::<MaybeObject>::from_v::<Object>(compare_str),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceMachineLoweringReducer::smi_constant_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(0),
                ),
            ),
        );
        let left = V::<String>::cast::<Object>(receiver);
        let right = V::<String>::cast::<Object>(compare_str);
        let left_length = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<String>(left),
            &AccessBuilder::for_string_length(),
        );
        let right_length = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<String>(right),
            &AccessBuilder::for_string_length(),
        );
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(right_length),
                ConstOrV::<Word32, u32>::from_v(left_length),
            )),
            ConstOrV::<Word32, u32>::from_v(right_length),
            ConstOrV::<Word32, u32>::from_v(left_length),
        );
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::new(Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH as u32),
                    ConstOrV::<Word32, u32>::from_v(min_length)
                ),
                BranchHint::None
            ),
            bailout
        );
        let mut min_length_ptr = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(min_length),
        );
        {
            rt::object!(ScopedVar<Word64, AssemblerMachineLoweringReducer>, i = ScopedVar::<Word64, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, ConstOrV<Word64, usize>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, ConstOrV::<Word64, usize>::new(0)));
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<V<Word32>>);
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<V<Word32>>::construct::<
                                ReduceStringLocaleCompareIntlClosure<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    AssemblerMachineLoweringReducer,
                                >,
                            >(
                                t.p(),
                                ReduceStringLocaleCompareIntlClosure::<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                    AssemblerMachineLoweringReducer,
                                > {
                                    this_: this,
                                    i,
                                    min_length_ptr: &raw mut min_length_ptr,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_3259 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                while *run_loop_3259 {
                    let lc = Self::load_from_seq_one_byte_string::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                        this,
                        V::<Object>::from_v::<String>(left),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(i as *const Var<Word64, AssemblerMachineLoweringReducer>),
                    );
                    let rc = Self::load_from_seq_one_byte_string::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                        this,
                        V::<Object>::from_v::<String>(right),
                        Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_v::<
                            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        >(i as *const Var<Word64, AssemblerMachineLoweringReducer>),
                    );
                    // If bytes differ, lookup L1 weights.
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<
                        LabelBaseWord32,
                        *const TupleWord32ConstOrV,
                        TupleVV<V<Word32>>,
                        TupleWord32ConstOrV,
                        List1GraphEmitter,
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(lc),
                                ConstOrV::<Word32, u32>::from_v(rc),
                            ),
                            BranchHint::None,
                        ),
                        weight_compare,
                        &TupleWord32ConstOrV::new(lc, rc),
                    );
                    // Bytes equal but >=128: contraction with the next char is possible,
                    // so bail. Sound because COLLATION_WEIGHTS_L1[i] == 0 for i >= 128
                    // (see static_assert in src/objects/intl-objects.cc).
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::new(127),
                                ConstOrV::<Word32, u32>::from_v(lc)
                            ),
                            BranchHint::None
                        ),
                        bailout
                    );
                    Var::<Word64, AssemblerMachineLoweringReducer>::assign::<
                        ConstOrV<Word64, usize>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        i as *mut Var<Word64, AssemblerMachineLoweringReducer>,
                        ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<Word64, AssemblerMachineLoweringReducer>::to_word64_const_or_v::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                            >(i as *const Var<Word64, AssemblerMachineLoweringReducer>),
                            ConstOrV::<Word64, usize>::new(1),
                        )),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_while_loop(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        loop_header_xx,
                        loop_exit_xx,
                    );
                    *run_loop_3259 = false;
                }
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(left_length),
                    ConstOrV::<Word32, u32>::from_v(right_length),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceMachineLoweringReducer::smi_constant_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(0),
                ),
            ),
        );
        goto_3!(this, bailout);
        let (_, lc, rc) = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBaseWord32,
            TupleBoolWord32,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            weight_compare,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let l1_base = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineLoweringReducer::external_constant_external_reference(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::intl_ascii_collation_weights_l1(),
            ),
        );
        let lw = V::<Word32>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            l1_base.base,
            OptionalOpIndex::from_op_index(
                AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lc),
                )
                .base,
            ),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint8(),
            0,
            0,
        ));
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lw),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            bailout
        );
        let rw = V::<Word32>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            l1_base.base,
            OptionalOpIndex::from_op_index(
                AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(rc),
                )
                .base,
            ),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint8(),
            0,
            0,
        ));
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(rw),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            bailout
        );
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lw),
                    ConstOrV::<Word32, u32>::from_v(rw)
                ),
                BranchHint::None
            ),
            bailout
        );
        let sign = AssemblerOpInterfaceMachineLoweringReducer::word32_select_3(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(lw),
                ConstOrV::<Word32, u32>::from_v(rw),
            )),
            ConstOrV::<Word32, u32>::new(u32::MAX),
            ConstOrV::<Word32, u32>::new(1),
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(sign),
            )),
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            bailout,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(emit_bailout()),
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Smi>,
            TupleBoolV<V<Smi>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_arguments_length(
        this: *mut Self,
        kind: ArgumentsLengthOpKind,
        formal_parameter_count: i32,
    ) -> V<Smi> {
        let count = V::<Word64>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_off_heap_i32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::frame_pointer_assembler(rt::base_after::<AssemblerData, _, _>(
                Self::asm(this),
            ))
            .base,
            StandardFrameConstants::ARG_C_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let arguments_length = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_sub(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(count),
            ConstOrV::<Word64, usize>::new(kJSArgcReceiverSlots as usize),
        );
        if matches!(kind, ArgumentsLengthOpKind::Arguments) {
            AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(arguments_length),
                    ),
                ),
            )
        } else {
            let rest_length = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(arguments_length),
                ConstOrV::<Word64, usize>::new(formal_parameter_count as usize),
            );
            rt::object!(
                Label<LabelBase<false, Word64>>,
                done = Label::<LabelBase<false, Word64>>::construct::<
                    MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                    AssemblerMachineLoweringReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::int_ptr_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(rest_length),
                                    ConstOrV::<Word64, usize>::new(0),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Word64>,
                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                            TupleV<V<Word64>>,
                            TupleConstOrV<ConstOrV<Word64, usize>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Word64>,
                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                            TupleV<V<Word64>>,
                            TupleConstOrV<ConstOrV<Word64, usize>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(rest_length),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            let value =
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1GraphEmitter,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts()
                .1;
            AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceMachineLoweringReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(value),
                    ),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements(
        this: *mut Self,
        arguments_count: V<Smi>,
        type_: CreateArgumentsType,
        formal_parameter_count: i32,
    ) -> V<Object> {
        let frame =
            AssemblerOpInterfaceMachineLoweringReducer::frame_pointer_assembler(rt::base_after::<AssemblerData, _, _>(
                Self::asm(this),
            ));
        let p_count = AssemblerOpInterfaceMachineLoweringReducer::int_ptr_constant(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            formal_parameter_count as isize,
        );
        match type_ {
            CreateArgumentsType::MappedArguments => {
                V::<Object>::from_v::<FixedArray>(AssemblerOpInterfaceMachineLoweringReducer::call_builtin::<
                    { builtin::NewSloppyArgumentsElements },
                    {
                        NewArgumentsElements::<{ builtin::NewSloppyArgumentsElements }>::FUNCTION_NEW_SLOPPY_ARGUMENTS_ELEMENTS
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NewArgumentsElementsArguments::<{ builtin::NewSloppyArgumentsElements }> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ))
            }
            CreateArgumentsType::UnmappedArguments => {
                V::<Object>::from_v::<FixedArray>(AssemblerOpInterfaceMachineLoweringReducer::call_builtin::<
                    { builtin::NewStrictArgumentsElements },
                    {
                        NewArgumentsElements::<{ builtin::NewStrictArgumentsElements }>::FUNCTION_NEW_STRICT_ARGUMENTS_ELEMENTS
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NewArgumentsElementsArguments::<{ builtin::NewStrictArgumentsElements }> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ))
            }
            CreateArgumentsType::RestParameter => {
                V::<Object>::from_v::<FixedArray>(AssemblerOpInterfaceMachineLoweringReducer::call_builtin::<
                    { builtin::NewRestArgumentsElements },
                    {
                        NewArgumentsElements::<{ builtin::NewRestArgumentsElements }>::FUNCTION_NEW_REST_ARGUMENTS_ELEMENTS
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NewArgumentsElementsArguments::<{ builtin::NewRestArgumentsElements }> {
                        frame,
                        formal_parameter_count: p_count,
                        arguments_count,
                    },
                ))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_load_typed_element(
        this: *mut Self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<Word64>,
        index: V<Word64>,
        array_type: ExternalArrayType,
    ) -> V<Any> {
        let data_ptr = Self::build_typed_array_data_pointer::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this, base, external,
        );
        // Perform the actual typed element access.
        let result = AssemblerOpInterfaceMachineLoweringReducer::load_array_buffer_element(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            data_ptr,
            &AccessBuilder::for_typed_array_element(array_type, true),
            index,
        );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterfaceMachineLoweringReducer::retain_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_op_index(buffer),
        );
        result
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument(this: *mut Self, base: V<Word64>, index: V<Word64>) -> V<Object> {
        let offset = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP - SYSTEM_POINTER_SIZE;
        V::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            base.base,
            OptionalOpIndex::from_op_index(index.base),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::any_tagged(),
            offset,
            SYSTEM_POINTER_SIZE_LOG2 as u8,
        ))
    }

    #[inline]
    pub unsafe fn reduce_store_typed_element(
        this: *mut Self,
        buffer: OpIndex,
        base: V<Object>,
        external: V<Word64>,
        index: V<Word64>,
        value: V<Any>,
        array_type: ExternalArrayType,
    ) -> V<None_> {
        let data_ptr = Self::build_typed_array_data_pointer::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this, base, external,
        );
        // Perform the actual typed element access.
        AssemblerOpInterfaceMachineLoweringReducer::store_array_buffer_element(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            data_ptr,
            &AccessBuilder::for_typed_array_element(array_type, true),
            index,
            value,
        );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterfaceMachineLoweringReducer::retain_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_op_index(buffer),
        );
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element(
        this: *mut Self,
        array: V<JSArray>,
        index: V<Word64>,
        value: OpIndex,
        kind: TransitionAndStoreArrayElementOpKind,
        fast_map: MaybeHandle<Map>,
        double_map: MaybeHandle<Map>,
    ) -> V<None_> {
        let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSArray>(array),
            SharedFlag::new(false),
        );
        let bitfield2 = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Map>(map),
            &AccessBuilder::for_map_bit_field2(),
        );
        let elements_kind = AssemblerOpInterfaceMachineLoweringReducer::word32_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(bitfield2),
                ConstOrV::<Word32, u32>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
            )),
            ConstOrV::<Word32, u32>::new(BIT_FIELD_SHIFT_2 as u32),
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
                    Label<LabelBase<false, Word32>>,
                    do_store = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // We can store a smi anywhere.
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_op_index(value),
                        ),
                        BranchHint::None,
                    ),
                    do_store,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind),
                );
                // {value} is a HeapObject.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        ConstOrV::<Word32, u32>::from_v(elements_kind),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_DOUBLE_ELEMENTS
                            // or to HOLEY_ELEMENTS.
                            let value_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_op_index(value),
                                SharedFlag::new(false),
                            );
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(value_map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // {value} is a HeapNumber.
                                        Self::transition_elements_to::<
                                            AssemblerMachineLoweringReducer,
                                            List1GraphEmitter,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_SMI_ELEMENTS,
                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                            double_map.to_handle_checked(),
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                            LabelBase<false, Word32>,
                                            *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                            TupleV<V<Word32>>,
                                            TupleConstOrV<ConstOrV<Word32, u32>>,
                                            (),
                                            (),
                                            (),
                                            (),
                                            List1GraphEmitter,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            do_store,
                                            &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                            ),
                                        );
                                    } else if iteration == 1 && {
                                        bound =
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                &raw mut state,
                                            ) as i32;
                                        bound
                                    } != 0
                                    {
                                        Self::transition_elements_to::<
                                            AssemblerMachineLoweringReducer,
                                            List1GraphEmitter,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_SMI_ELEMENTS,
                                            ElementsKind::HOLEY_ELEMENTS,
                                            fast_map.to_handle_checked(),
                                        );
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                            LabelBase<false, Word32>,
                                            *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                            TupleV<V<Word32>>,
                                            TupleConstOrV<ConstOrV<Word32, u32>>,
                                            (),
                                            (),
                                            (),
                                            (),
                                            List1GraphEmitter,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            do_store,
                                            &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                                ElementsKind::HOLEY_ELEMENTS,
                                            ),
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1GraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                            ConstOrV::<Word32, u32>::from_v(elements_kind),
                        ),
                        BranchHint::True,
                    ),
                    do_store,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind),
                );
                // We have double elements kind. Only a HeapNumber can be stored
                // without effecting a transition.
                let value_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(value),
                    SharedFlag::new(false),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<MaybeObject>::from_v::<Map>(value_map),
                                        V::<MaybeObject>::from_v::<Map>(
                                            AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                FactoryBase::<Factory>::heap_number_map(
                                                    (*this).factory as *mut FactoryBase<Factory>,
                                                ),
                                            ),
                                        ),
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Self::transition_elements_to::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                this,
                                array,
                                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                ElementsKind::HOLEY_ELEMENTS,
                                fast_map.to_handle_checked(),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Word32>,
                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                TupleV<V<Word32>>,
                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                (),
                                (),
                                (),
                                (),
                                List1GraphEmitter,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                do_store,
                                &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(
                                    ElementsKind::HOLEY_ELEMENTS,
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                goto!(this, do_store, elements_kind);
                let store_kind = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1GraphEmitter,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    do_store,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
                let elements = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                        ConstOrV::<Word32, u32>::from_v(store_kind),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0 && {
                                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConditionWithHint::new(
                                                AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    V::<Object>::from_op_index(value),
                                                ),
                                                BranchHint::None,
                                            ),
                                            &raw mut state,
                                        ) as i32;
                                        bound
                                    } != 0
                                    {
                                        let float_value =
                                            AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Word32, u32>::from_v(
                                                    AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        V::<Smi>::from_op_index(value),
                                                    ),
                                                ),
                                            );
                                        AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<
                                            Object,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            elements,
                                            &AccessBuilder::for_fixed_double_array_element(),
                                            index,
                                            V::<Any>::from_v::<Float64>(float_value),
                                            false,
                                        );
                                    } else if iteration == 1 && {
                                        bound =
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                &raw mut state,
                                            ) as i32;
                                        bound
                                    } != 0
                                    {
                                        let float_value =
                                            AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                V::<HeapNumber>::cast_op_index(value),
                                            );
                                        AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<
                                            Object,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            elements,
                                            &AccessBuilder::for_fixed_double_array_element(),
                                            index,
                                            V::<Any>::from_v::<Float64>(
                                                AssemblerOpInterfaceMachineLoweringReducer::float64_silence_nan::<(), ()>(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Float64, f64>::from_v(float_value),
                                                ),
                                            ),
                                            false,
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                elements,
                                &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS),
                                index,
                                V::<Any>::from_op_index(value),
                                false,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            TransitionAndStoreArrayElementOpKind::NumberElement => {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    done = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        AssemblerMachineLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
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
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        ConstOrV::<Word32, u32>::from_v(elements_kind),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to
                            // HOLEY_DOUBLE_ELEMENTS.
                            Self::transition_elements_to::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                this,
                                array,
                                ElementsKind::HOLEY_SMI_ELEMENTS,
                                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                double_map.to_handle_checked(),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // We expect that our input array started at HOLEY_SMI_ELEMENTS, and
                            // climbs the lattice up to HOLEY_DOUBLE_ELEMENTS. However, loop
                            // peeling can break this assumption, because in the peeled iteration,
                            // the array might have transitioned to HOLEY_ELEMENTS kind, so we
                            // handle this as well.
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0 && {
                                        bound =
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConditionWithHint::new(
                                                    AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                        ConstOrV::<Word32, u32>::from_v(elements_kind),
                                                        ConstOrV::<Word32, u32>::new(
                                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32,
                                                        ),
                                                    ),
                                                    BranchHint::True,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                        bound
                                    } != 0
                                    {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(elements_kind), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    let elements =
                                                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                                                            Object,
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            V::<Object>::from_v::<JSArray>(array),
                                                            &AccessBuilder::for_js_object_elements(),
                                                        );
                                                    // Our ElementsKind is HOLEY_ELEMENTS.
                                                    AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS), index, V::<Any>::from_v::<HeapNumber>(Self::allocate_heap_number::<AssemblerMachineLoweringReducer, List1GraphEmitter>(this, V::<Float64>::from_op_index(value))), false);
                                                    goto_3!(this, done);
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                        AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<
                                            AssemblerData,
                                            _,
                                            _,
                                        >(
                                            Self::asm(this)
                                        ));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let elements = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &AccessBuilder::for_fixed_double_array_element(),
                    index,
                    V::<Any>::from_v::<Float64>(AssemblerOpInterfaceMachineLoweringReducer::float64_silence_nan::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(value),
                    )),
                    false,
                );
                goto_3!(this, done);
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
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
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32),
                                        ConstOrV::<Word32, u32>::from_v(elements_kind),
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_ELEMENTS.
                            Self::transition_elements_to::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                                this,
                                array,
                                ElementsKind::HOLEY_SMI_ELEMENTS,
                                ElementsKind::HOLEY_ELEMENTS,
                                fast_map.to_handle_checked(),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0 && {
                                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConditionWithHint::new(
                                                AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                                    ConstOrV::<Word32, u32>::from_v(elements_kind),
                                                ),
                                                BranchHint::False,
                                            ),
                                            &raw mut state,
                                        ) as i32;
                                        bound
                                    } != 0
                                    {
                                        Self::transition_elements_to::<
                                            AssemblerMachineLoweringReducer,
                                            List1GraphEmitter,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                            ElementsKind::HOLEY_ELEMENTS,
                                            fast_map.to_handle_checked(),
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let elements = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                let mut access = AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS);
                if matches!(kind, TransitionAndStoreArrayElementOpKind::OddballElement) {
                    access.type_ = Type::boolean_or_null_or_undefined();
                    access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
                AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &raw const access,
                    index,
                    V::<Any>::from_op_index(value),
                    false,
                );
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
                let elements = AssemblerOpInterfaceMachineLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceMachineLoweringReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                                        ConstOrV::<Word32, u32>::from_v(elements_kind),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            let f64_ = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_op_index(value),
                            );
                            AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                elements,
                                &AccessBuilder::for_fixed_double_array_element(),
                                index,
                                V::<Any>::from_v::<Float64>(f64_),
                                false,
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            // In this case, we know our value is a signed small, and we can
                            // optimize the ElementAccess information.
                            let mut access = AccessBuilder::for_fixed_array_element();
                            access.type_ = Type::signed_small();
                            access.machine_type = MachineType::TaggedSigned();
                            access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                            AssemblerOpInterfaceMachineLoweringReducer::store_non_array_buffer_element::<Object>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                elements,
                                &raw const access,
                                index,
                                V::<Any>::from_v::<Smi>(AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_op_index(value),
                                )),
                                false,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_compare_maps(
        this: *mut Self,
        heap_object: V<HeapObject>,
        mut map: OptionalV<Map>,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> V<Word32> {
        if !map.base.has_value() {
            map = OptionalV::<Map>::from_v(AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<HeapObject>(heap_object),
                SharedFlag::new(false),
            ));
        }
        Self::compare_map_against_multiple_maps::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
            this,
            map.value(),
            maps,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_maps(
        this: *mut Self,
        heap_object: V<HeapObject>,
        frame_state: V<EagerFrameState>,
        map: OptionalV<Map>,
        maps: *const ZoneCompactSet<MapRef>,
        flags: CheckMapsFlags,
        feedback: *const FeedbackSource,
    ) -> V<None_> {
        if (*maps).is_empty() {
            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_deoptimize_reason_assembler(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                frame_state,
                DeoptimizeReason::WrongMap,
                feedback,
            );
            return V::new();
        }
        let mut heap_object_map: V<Map> = if map.base.has_value() {
            map.value()
        } else {
            AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<HeapObject>(heap_object),
                SharedFlag::new(false),
            )
        };
        if bitand_4::<CheckMapsFlag, u8>(flags, CheckMapsFlag::TryMigrateInstance).to_u8() != 0 {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                Self::compare_map_against_multiple_maps::<
                                    AssemblerMachineLoweringReducer,
                                    List1GraphEmitter,
                                >(this, heap_object_map, maps),
                                BranchHint::True,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        // Reloading the map slightly reduces register pressure, and we are on a
                        // slow path here anyway.
                        Self::migrate_instance_or_deopt::<AssemblerMachineLoweringReducer, List1GraphEmitter>(
                            this,
                            heap_object,
                            heap_object_map,
                            frame_state,
                            feedback,
                        );
                        heap_object_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<HeapObject>(heap_object),
                            SharedFlag::new(false),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceMachineLoweringReducer::compare_maps(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                heap_object,
                                OptionalV::<Map>::from_v(heap_object_map),
                                *maps,
                            ),
                            frame_state,
                            DeoptimizeReason::WrongMap,
                            feedback,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else if bitand_4::<CheckMapsFlag, u8>(flags, CheckMapsFlag::TryMigrateInstanceAndDeopt).to_u8() != 0 {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                Self::compare_map_against_multiple_maps::<
                                    AssemblerMachineLoweringReducer,
                                    List1GraphEmitter,
                                >(this, heap_object_map, maps),
                                BranchHint::True,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Self::try_migrate_instance_and_mark_map_as_migration_target::<
                            AssemblerMachineLoweringReducer,
                            List1GraphEmitter,
                        >(this, heap_object, heap_object_map, frame_state, feedback);
                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_deoptimize_reason_assembler(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            frame_state,
                            DeoptimizeReason::WrongMap,
                            feedback,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else {
            AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceMachineLoweringReducer::compare_maps(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    heap_object,
                    OptionalV::<Map>::from_v(heap_object_map),
                    *maps,
                ),
                frame_state,
                DeoptimizeReason::WrongMap,
                feedback,
            );
        }
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        AssemblerOpInterfaceMachineLoweringReducer::assume_map_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_object,
            *maps,
        );
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler_value: i32,
        check_heap_object: bool,
        feedback: *const FeedbackSource,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase<false, Map>>,
            done = Label::<LabelBase<false, Map>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if check_heap_object {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    heap_object,
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Map>,
                            *const TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Map>>::from_u(AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                heap_object,
                                SharedFlag::new(false),
                            )),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Map>,
                            *const TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Map>>::from_u(
                                AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else {
            // TODO(leszeks): Assert that the object is not a Smi.
            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                LabelBase<false, Map>,
                *const TupleV<V<Map>>,
                TupleV<V<Map>>,
                TupleV<V<Map>>,
                (),
                (),
                (),
                (),
                List1GraphEmitter,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleV::<V<Map>>::from_u(AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    heap_object,
                    SharedFlag::new(false),
                )),
            );
        }
        let map = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Map>,
            TupleBoolV<V<Map>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        let handler = handler_value;
        let descriptor_index = BitField::<u32, 19, 11, u32>::decode::<
            { BitField::<u32, 19, 11, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_19 },
        >(handler as u32) as i32;
        let map_word = AssemblerOpInterfaceMachineLoweringReducer::bitcast_tagged_to_word_ptr_2(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Map>(map),
        );
        let cache_index = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(map_word),
                    ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_constant::<
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V8_FLAGS.homomorphic_ic_count.to_u32().wrapping_sub(1) as usize,
            )),
        );
        let array = AssemblerOpInterfaceMachineLoweringReducer::heap_constant_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            HeapObjectRef::object(&raw const homomorphic_array.base),
        );
        let weak_map = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(map_word),
            ConstOrV::<Word64, usize>::new(WEAK_HEAP_OBJECT_MASK),
        );
        let array_entry =
            V::<Object>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array.base,
                OptionalOpIndex::from_op_index(cache_index.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                TAGGED_SIZE_LOG2 as u8,
            ));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word_ptr_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::bitcast_tagged_to_word_ptr_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        array_entry,
                                    ),
                                ),
                                ConstOrV::<Word64, usize>::from_v(weak_map),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // 0. Special receivers must deopt. Access checks and named interceptors
                    // imply special receiver.
                    let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // 1. Check descriptor count.
                    let bitfield3 =
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<Map>(map),
                            &AccessBuilder::for_map_bit_field3(),
                        );
                    let nof_desc = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield3),
                        ConstOrV::<Word32, u32>::new(<BitField<i32, 10, 10>>::MASK_I32),
                    );
                    let encoded_descriptor_index = <BitField<i32, 10, 10>>::encode::<
                        { <BitField<i32, 10, 10>>::MAX },
                        { BIT_FIELD_SHIFT_10 },
                    >(descriptor_index);
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(nof_desc),
                            ConstOrV::<Word32, u32>::new(encoded_descriptor_index),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // 2. Load descriptor array.
                    let descriptors = AssemblerOpInterfaceMachineLoweringReducer::load_field::<
                        DescriptorArray,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        &AccessBuilder::for_map_descriptors(),
                    );
                    // 3. Check key.
                    let key_offset =
                        DescriptorArray::offset_of_descriptor_at(descriptor_index) + DescriptorArray::ENTRY_KEY_OFFSET;
                    let key = AssemblerOpInterfaceMachineLoweringReducer::load_tagged_field::<Object>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<DescriptorArray>(descriptors),
                        key_offset,
                    );
                    let name_node = V::<Object>::from_v::<Name>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Name>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            NameRef::object(&raw const name),
                        ),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(key),
                            V::<MaybeObject>::from_v::<Object>(name_node),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // 4. Check details.
                    let details_offset = DescriptorArray::offset_of_descriptor_at(descriptor_index)
                        .wrapping_add(DescriptorArray::ENTRY_DETAILS_OFFSET);
                    let details_smi = V::<Smi>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        descriptors.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_signed(),
                        details_offset,
                    ));
                    let details = AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        details_smi,
                    );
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
                    let masked_details = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(details),
                        ConstOrV::<Word32, u32>::new(expected_details_mask),
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(masked_details),
                            ConstOrV::<Word32, u32>::new(expected_details),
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
                        let masked_repr = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(details),
                            ConstOrV::<Word32, u32>::new(repr_mask),
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(masked_repr),
                                ConstOrV::<Word32, u32>::new(expected_repr),
                            ),
                            frame_state,
                            DeoptimizeReason::WrongMap,
                            feedback,
                        );
                    }
                    AssemblerOpInterfaceMachineLoweringReducer::store_optional_op_index_op_index_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        array.base,
                        OptionalOpIndex::from_op_index(cache_index.base),
                        AssemblerOpInterfaceMachineLoweringReducer::bitcast_word_ptr_to_tagged_object_assembler(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(weak_map),
                        )
                        .base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::any_tagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                        TAGGED_SIZE_LOG2 as u8,
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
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
                    let input_f64 = V::<Float64>::cast::<Float>(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 = AssemblerOpInterfaceMachineLoweringReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        4503599627370496.0E0,
                    );
                    let minus_two_52 = AssemblerOpInterfaceMachineLoweringReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        -4503599627370496.0E0,
                    );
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::True,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64)
                                            ),
                                            BranchHint::False
                                        ),
                                        done,
                                        input_f64
                                    );
                                    let temp1 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    goto_if_not_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::from_v(input_f64)
                                            ),
                                            BranchHint::None
                                        ),
                                        done,
                                        temp1
                                    );
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1GraphEmitter,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1GraphEmitter,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state =
                                                        rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 =
                                                                AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::new(-0.0),
                                                                    ConstOrV::<Float64, f64>::from_v(input_f64),
                                                                );
                                                            let temp2 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), done, AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2)));
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::True,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64)
                                            ),
                                            BranchHint::False
                                        ),
                                        done,
                                        input_f64
                                    );
                                    let temp1 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    goto_if_not_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(temp1)
                                            ),
                                            BranchHint::None
                                        ),
                                        done,
                                        temp1
                                    );
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1GraphEmitter,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                                ConstOrV::<Float64, f64>::new(1.0),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1GraphEmitter,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state =
                                                        rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 =
                                                                AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::new(-0.0),
                                                                    ConstOrV::<Float64, f64>::from_v(input_f64),
                                                                );
                                                            let temp2 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2)));
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-1.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        let value = AssemblerOpInterfaceMachineLoweringReducer::float64_round_down::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(input_f64),
                        );
                        let temp1 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(input_f64),
                            ConstOrV::<Float64, f64>::from_v(value),
                        );
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp1),
                                    ConstOrV::<Float64, f64>::new(0.5)
                                ),
                                BranchHint::None
                            ),
                            done,
                            value
                        );
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::new(0.5),
                                    ConstOrV::<Float64, f64>::from_v(temp1)
                                ),
                                BranchHint::None
                            ),
                            done,
                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value),
                                ConstOrV::<Float64, f64>::new(1.0)
                            )
                        );
                        let temp2 = AssemblerOpInterfaceMachineLoweringReducer::float64_mod::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value),
                            ConstOrV::<Float64, f64>::new(2.0),
                        );
                        goto_if_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp2),
                                    ConstOrV::<Float64, f64>::new(0.0)
                                ),
                                BranchHint::None
                            ),
                            done,
                            value
                        );
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            (),
                            (),
                            (),
                            List1GraphEmitter,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                    ConstOrV::<Float64, f64>::new(1.0),
                                ),
                            ),
                        );
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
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
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>,
                                >,
                                AssemblerMachineLoweringReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::new(0.0),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                            BranchHint::None,
                                        ),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64)
                                            ),
                                            BranchHint::False
                                        ),
                                        done,
                                        input_f64
                                    );
                                    let temp1 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(temp1)
                                            ),
                                            BranchHint::None
                                        ),
                                        done,
                                        AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(temp1),
                                            ConstOrV::<Float64, f64>::new(1.0)
                                        )
                                    );
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                        LabelBase<false, Float64>,
                                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                        TupleV<V<Float64>>,
                                        TupleConstOrV<ConstOrV<Float64, f64>>,
                                        (),
                                        (),
                                        (),
                                        (),
                                        List1GraphEmitter,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        done,
                                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::new(0.0)
                                            ),
                                            BranchHint::False
                                        ),
                                        done,
                                        input_f64
                                    );
                                    goto_if_3!(
                                        this,
                                        ConditionWithHint::new(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_less_than_or_equal(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(input_f64),
                                                ConstOrV::<Float64, f64>::from_v(minus_two_52)
                                            ),
                                            BranchHint::False
                                        ),
                                        done,
                                        input_f64
                                    );
                                    let temp1 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::new(-0.0),
                                        ConstOrV::<Float64, f64>::from_v(input_f64),
                                    );
                                    let temp2 = AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<(), (), (), ()>(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(
                                            AssemblerOpInterfaceMachineLoweringReducer::float64_add::<(), (), (), ()>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                ConstOrV::<Float64, f64>::from_v(two_52),
                                                ConstOrV::<Float64, f64>::from_v(temp1),
                                            ),
                                        ),
                                        ConstOrV::<Float64, f64>::from_v(two_52),
                                    );
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1GraphEmitter,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                                        AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            ConstOrV::<Float64, f64>::new(-0.0),
                                                            ConstOrV::<Float64, f64>::from_v(
                                                                AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<
                                                                    (),
                                                                    (),
                                                                    (),
                                                                    (),
                                                                >(
                                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(
                                                                        this,
                                                                    )),
                                                                    ConstOrV::<Float64, f64>::from_v(temp2),
                                                                    ConstOrV::<Float64, f64>::new(1.0),
                                                                ),
                                                            ),
                                                        ),
                                                    ),
                                                );
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                                                    LabelBase<false, Float64>,
                                                    *const TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    TupleV<V<Float64>>,
                                                    TupleConstOrV<ConstOrV<Float64, f64>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1GraphEmitter,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    done,
                                                    &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                                        AssemblerOpInterfaceMachineLoweringReducer::float64_sub::<
                                                            (),
                                                            (),
                                                            (),
                                                            (),
                                                        >(
                                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                            ConstOrV::<Float64, f64>::new(-0.0),
                                                            ConstOrV::<Float64, f64>::from_v(temp2),
                                                        ),
                                                    ),
                                                );
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1GraphEmitter,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                        return V::from_v::<Float64>(result);
                    }
                    unreachable!();
                }
                _ => {}
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineLoweringReducer>::reduce_float_unary_2::<
            V<Float>,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineLoweringReducer>,
            input,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_checked_closure(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback_cell: Handle<FeedbackCell>,
    ) -> V<Object> {
        // Check that {input} is actually a JSFunction.
        let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            SharedFlag::new(false),
        );
        let instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            map,
        );
        let is_function_type = AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than_or_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word32_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(instance_types::FIRST_JS_FUNCTION_TYPE as u32),
            )),
            ConstOrV::<Word32, u32>::new(
                (instance_types::LAST_JS_FUNCTION_TYPE as u32)
                    .wrapping_sub(instance_types::FIRST_JS_FUNCTION_TYPE as u32),
            ),
        );
        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            is_function_type,
            frame_state,
            DeoptimizeReason::WrongCallTarget,
            &FeedbackSource::new(),
        );
        // Check that the {input}s feedback vector cell matches the one
        // we recorded before.
        let cell = AssemblerOpInterfaceMachineLoweringReducer::load_field::<HeapObject, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            &AccessBuilder::for_js_function_feedback_cell(),
        );
        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<MaybeObject>::from_v::<HeapObject>(cell),
                V::<MaybeObject>::from_v::<FeedbackCell>(
                    AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<FeedbackCell>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        feedback_cell,
                    ),
                ),
            ),
            frame_state,
            DeoptimizeReason::WrongFeedbackCell,
            &FeedbackSource::new(),
        );
        input
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string(
        this: *mut Self,
        expected: V<Object>,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if {expected} and {value} are the same, which is the likely case.
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Object>(expected),
                    V::<MaybeObject>::from_v::<Object>(value)
                ),
                BranchHint::True
            ),
            done
        );
        // Now {value} could still be a non-internalized String that matches
        // {expected}.
        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
            ),
            frame_state,
            DeoptimizeReason::WrongName,
            &FeedbackSource::new(),
        );
        let value_map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            value,
            SharedFlag::new(false),
        );
        let value_instance_type = AssemblerOpInterfaceMachineLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            value_map,
        );
        let value_representation = AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(value_instance_type),
            ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
        );
        // ThinString
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value_representation),
                                ConstOrV::<Word32, u32>::new(kThinStringTag),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // The {value} is a ThinString, let's check the actual value.
                    let value_actual =
                        AssemblerOpInterfaceMachineLoweringReducer::load_field::<String, (), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            value,
                            &AccessBuilder::for_thin_string_actual(),
                        );
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(expected),
                            V::<MaybeObject>::from_v::<String>(value_actual),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        &FeedbackSource::new(),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Check that the {value} is a non-internalized String, if it's anything
                    // else it cannot match the recorded feedback {expected} anyways.
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(value_instance_type),
                                    ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(STRING_TAG | kNotInternalizedTag),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        &FeedbackSource::new(),
                    );
                    // Try to find the {value} in the string table.
                    let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                        AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                        1,
                        2,
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_return(
                        &raw mut builder,
                        MachineType::AnyTagged(),
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_param(
                        &raw mut builder,
                        MachineType::Pointer(),
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_param(
                        &raw mut builder,
                        MachineType::AnyTagged(),
                    );
                    let try_string_to_index_or_lookup_existing =
                        AssemblerOpInterfaceMachineLoweringReducer::external_constant_external_reference(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ExternalReference::try_string_to_index_or_lookup_existing(),
                        );
                    let isolate_ptr = AssemblerOpInterfaceMachineLoweringReducer::external_constant_external_reference(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ExternalReference::isolate_address(),
                    );
                    let value_internalized =
                        V::<String>::cast::<AnyOrNone>(AssemblerOpInterfaceMachineLoweringReducer::call::<AnyOrNone>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<CallTarget>::from_op_index(try_string_to_index_or_lookup_existing),
                            initializer_list::of(&[isolate_ptr, value.base]),
                            TSCallDescriptor::create(
                                Linkage::get_simplified_c_descriptor(
                                    AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                                    SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
                                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                        CallDescriptorFlag::NoFlags,
                                    ),
                                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                        OperatorProperty::NoThrow,
                                    ),
                                ),
                                CanThrow::new(false),
                                LazyDeoptOnThrow::new(false),
                                AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
                                std::ptr::null::<JSWasmCallParameters>(),
                            ),
                            OpEffects::new().can_call_anything(),
                        ));
                    // Now see if the results match.
                    AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(expected),
                            V::<MaybeObject>::from_v::<String>(value_internalized),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongName,
                        &FeedbackSource::new(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        goto_3!(this, done);
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_load_message(this: *mut Self, addr: V<Word64>) -> V<Object> {
        V::<Object>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            addr.base,
            MemoryRepresentation::uncompressed_tagged_pointer(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_store_message(this: *mut Self, offset: V<Word64>, object: V<Object>) -> V<None_> {
        AssemblerOpInterfaceMachineLoweringReducer::store_field::<Word64>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            offset,
            &AccessBuilder::for_external_int_ptr(),
            V::<Any>::from_v::<Word64>(AssemblerOpInterfaceMachineLoweringReducer::bitcast_tagged_to_word_ptr_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object,
            )),
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_same_value(
        this: *mut Self,
        left: V<Object>,
        right: V<Object>,
        mode: SameValueOpMode,
    ) -> V<Boolean> {
        match mode {
            SameValueOpMode::SameValue => AssemblerOpInterfaceMachineLoweringReducer::call_builtin_same_value(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &SameValueArguments { left, right },
            ),
            SameValueOpMode::SameValueNumbersOnly => {
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_same_value_numbers_only(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &SameValueNumbersOnlyArguments { left, right },
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value(this: *mut Self, left: V<Float64>, right: V<Float64>) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(dmercadier): Optimize if one of the sides is a constant.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(left),
                                ConstOrV::<Float64, f64>::from_v(right),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Even if the values are float64-equal, we still need to distinguish
                    // zero and minus zero.
                    let left_hi = AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(left),
                    );
                    let right_hi = AssemblerOpInterfaceMachineLoweringReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(right),
                    );
                    goto!(
                        this,
                        done,
                        AssemblerOpInterfaceMachineLoweringReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left_hi),
                            ConstOrV::<Word32, u32>::from_v(right_hi)
                        )
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Return true iff both {lhs} and {rhs} are NaN.
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(left),
                                ConstOrV::<Float64, f64>::from_v(left)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    goto_if!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(right),
                                ConstOrV::<Float64, f64>::from_v(right)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        (),
                        (),
                        (),
                        List1GraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort(this: *mut Self, reason: AbortReason) -> V<None_> {
        if !FlagValues::TRAP_ON_ABORT.to_bool() {
            AssemblerOpInterfaceMachineLoweringReducer::call_runtime::<
                AbortArguments,
                Object,
                { RuntimeAbort::FUNCTION as i32 },
                RuntimeAbort,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &AbortArguments {
                    message_or_message_id: AssemblerOpInterfaceMachineLoweringReducer::smi_constant_3(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_enum_abort_reason(reason),
                    ),
                },
            );
        }
        // runtime_abort exits the function and should thus be a block terminator,
        // but we currently don't allow Simplified operations to be block
        // terminators. We thus manually add an Unreachable after it.
        AssemblerOpInterfaceMachineLoweringReducer::unreachable_2(rt::base_after::<AssemblerData, _, _>(Self::asm(
            this,
        )));
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_ensure_writable_fast_elements(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Load the current map of {elements}.
        let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            elements,
            SharedFlag::new(false),
        );
        // Check if {elements} is not a copy-on-write FixedArray.
        // Nothing to do if the {elements} are not copy-on-write.
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Map>(map),
                    V::<MaybeObject>::from_v::<Map>(
                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::fixed_array_map((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                ),
                BranchHint::True,
            ),
            done,
            &TupleV::<V<Object>>::from_u(elements),
        );
        // We need to take a copy of the {elements} and set them up for {object}.
        let copy = AssemblerOpInterfaceMachineLoweringReducer::call_builtin_copy_fast_smi_or_object_elements(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &CopyFastSmiOrObjectElementsArguments { object },
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u(copy));
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_maybe_grow_fast_elements(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
        index: V<Word32>,
        elements_length: V<Word32>,
        frame_state: V<EagerFrameState>,
        mode: GrowFastElementsMode,
        feedback: *const FeedbackSource,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if we need to grow the {elements} backing store.
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceMachineLoweringReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(index),
                    ConstOrV::<Word32, u32>::from_v(elements_length),
                ),
                BranchHint::True,
            ),
            done,
            &TupleV::<V<Object>>::from_u(elements),
        );
        // We need to grow the {elements} for {object}.
        let new_elements: V<Object> = match mode {
            GrowFastElementsMode::DoubleElements => {
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_grow_fast_elements::<
                    { builtin::GrowFastDoubleElements },
                    { GrowFastElements::<{ builtin::GrowFastDoubleElements }>::FUNCTION_GROW_FAST_DOUBLE_ELEMENTS },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &GrowFastElementsArguments::<{ builtin::GrowFastDoubleElements }> {
                        object,
                        size: AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(index),
                        ),
                    },
                )
            }
            GrowFastElementsMode::SmiOrObjectElements => {
                AssemblerOpInterfaceMachineLoweringReducer::call_builtin_grow_fast_elements::<
                    { builtin::GrowFastSmiOrObjectElements },
                    {
                        GrowFastElements::<{ builtin::GrowFastSmiOrObjectElements }>::FUNCTION_GROW_FAST_SMI_OR_OBJECT_ELEMENTS
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &GrowFastElementsArguments::<{ builtin::GrowFastSmiOrObjectElements }> {
                        object,
                        size: AssemblerOpInterfaceMachineLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(index),
                        ),
                    },
                )
            }
        };
        // Ensure that we were able to grow the {elements}.
        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                new_elements,
            ),
            frame_state,
            DeoptimizeReason::CouldNotGrowElements,
            feedback,
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u(new_elements)
        );
        let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1GraphEmitter,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind(
        this: *mut Self,
        object: V<HeapObject>,
        transition: *const ElementsTransition,
    ) -> V<None_> {
        let source_map = AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MapRef::object(&ElementsTransition::source(transition)),
        );
        let target_map = AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MapRef::object(&ElementsTransition::target(transition)),
        );
        // Load the current map of {object}.
        let map = AssemblerOpInterfaceMachineLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(object),
            SharedFlag::new(false),
        );
        // Check if {map} is the same as {source_map}.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<Map>(map),
                                V::<MaybeObject>::from_v::<Map>(source_map),
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    match ElementsTransition::mode(transition) {
                        ElementsTransitionMode::FastTransition => {
                            // In-place migration of {object}, just store the {target_map}.
                            AssemblerOpInterfaceMachineLoweringReducer::store_field::<HeapObject>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                                V::<Any>::from_v::<Map>(target_map),
                            );
                        }
                        ElementsTransitionMode::SlowTransition => {
                            // Instance migration, call out to the runtime for {object}.
                            AssemblerOpInterfaceMachineLoweringReducer::call_runtime::<
                                TransitionElementsKindArguments,
                                Object,
                                { RuntimeTransitionElementsKind::FUNCTION as i32 },
                                RuntimeTransitionElementsKind,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<
                                    AssemblerData,
                                    _,
                                    _,
                                >(
                                    Self::asm(this)
                                )),
                                &TransitionElementsKindArguments { object, target_map },
                            );
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_transition_elements_kind_or_check_map(
        this: *mut Self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        transition: *const ElementsTransitionWithMultipleSources,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                AssemblerMachineLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let target = ElementsTransitionWithMultipleSources::target(transition);
        let target_map = AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MapRef::object(&raw const target),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<Map>(map),
                                V::<MaybeObject>::from_v::<Map>(target_map),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    goto_3!(this, done);
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let transition_sources = ElementsTransitionWithMultipleSources::sources(transition);
        let mut begin = ZoneCompactSet::<MapRef>::begin(transition_sources);
        let end = ZoneCompactSet::<MapRef>::end(transition_sources);
        while begin.ne(end) {
            let transition_source = begin.deref();
            let is_simple = is_simple_map_change_transition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const target),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(
                                        AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            MapRef::object(&raw const transition_source),
                                        ),
                                    ),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        if is_simple {
                            // In-place migration of {object}, just store the {target_map}.
                            AssemblerOpInterfaceMachineLoweringReducer::store_field::<HeapObject>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                                V::<Any>::from_v::<Map>(target_map),
                            );
                        } else {
                            // Instance migration, call out to the runtime for {object}.
                            AssemblerOpInterfaceMachineLoweringReducer::call_runtime::<
                                TransitionElementsKindArguments,
                                Object,
                                { RuntimeTransitionElementsKind::FUNCTION as i32 },
                                RuntimeTransitionElementsKind,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<
                                    AssemblerData,
                                    _,
                                    _,
                                >(
                                    Self::asm(this)
                                )),
                                &TransitionElementsKindArguments { object, target_map },
                            );
                        }
                        goto_3!(this, done);
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        // Successful transitions jumped to `done`. If we didn't jump, we know the
        // map is not the target map.
        AssemblerOpInterfaceMachineLoweringReducer::deoptimize_deoptimize_reason_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            frame_state,
            DeoptimizeReason::WrongMap,
            ElementsTransitionWithMultipleSources::feedback(transition),
        );
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        let maps = ZoneCompactSet::<MapRef>::with_handles(
            initializer_list::of(&[target]),
            AssemblerMachineLoweringReducer::graph_zone(Self::asm(this)),
        );
        AssemblerOpInterfaceMachineLoweringReducer::assume_map_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object,
            maps,
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry(
        this: *mut Self,
        data_structure: V<Object>,
        key: OpIndex,
        kind: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        match kind {
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntry => AssemblerOpInterfaceMachineLoweringReducer::call_builtin_context::<{ builtin::FindOrderedHashMapEntry }, { FindOrderedHashEntry::<{ builtin::FindOrderedHashMapEntry }>::FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntryForInt32Key => {
                // Compute the integer hash code.
                let mut hash = AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Self::compute_unseeded_hash(this, V::<Word32>::from_op_index(key)));
                let number_of_buckets = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceMachineLoweringReducer::load_field::<Smi, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure, &AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets()))));
                hash = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(number_of_buckets), ConstOrV::<Word64, usize>::new(1))));
                let first_entry = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                rt::object!(Label<LabelBase<false, Word64>>, done = Label::<LabelBase<false, Word64>>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, AssemblerMachineLoweringReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::object!(LoopLabelWord64, loop_ = LoopLabelWord64::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, AssemblerMachineLoweringReducer>(this, SourceLocation::current_if_debug()));
                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(first_entry));
                let (mut run_loop_4332, entry) = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_loop::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, TupleBoolV<V<Word64>>, List1GraphEmitter, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()).parts();
                while run_loop_4332 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::<Word64, usize>::new(NOT_FOUND as usize)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(entry));
                    let candidate = AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_mul(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE as usize))), ConstOrV::<Word64, usize>::from_v(number_of_buckets));
                    let candidate_key = V::<Object>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), 0, 0));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::object_is_smi_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(candidate_key))), ConstOrV::<Word32, u32>::from_op_index(key)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0 {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(candidate_key), V::<MaybeObject>::from_v::<HashTableHole>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<HashTableHole>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hash_table_hole_value::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            // Deleted entry, continue to the next one.
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            {
                                                let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    } else if iteration == 0 && {
                                                        bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::load_map_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key, SharedFlag::new(false))), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0 {
                                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineLoweringReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(candidate_key))), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(key)))), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let next_entry = AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_optional_op_index_u8_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset().wrapping_add(OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET * TAGGED_SIZE) as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto_loop_label_ref::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), (), (), (), List1GraphEmitter>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(next_entry));
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_loop::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
                    run_loop_4332 = false;
                }
                let result = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind::<LabelBase<false, Word64>, TupleBoolV<V<Word64>>, List1GraphEmitter, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result.base
            }
            FindOrderedHashEntryOpKind::FindOrderedHashSetEntry => AssemblerOpInterfaceMachineLoweringReducer::call_builtin_context::<{ builtin::FindOrderedHashSetEntry }, { FindOrderedHashEntry::<{ builtin::FindOrderedHashSetEntry }>::FUNCTION_FIND_ORDERED_HASH_SET_ENTRY }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashSetEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
        }
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get(
        this: *mut Self,
        receiver: V<JSWeakCollection>,
        key: V<Object>,
    ) -> V<Object> {
        let table = AssemblerOpInterfaceMachineLoweringReducer::load_field::<EphemeronHashTable, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSWeakCollection>(receiver),
            &AccessBuilder::for_js_weak_collection_table(),
        );
        let index = AssemblerOpInterfaceMachineLoweringReducer::call_builtin_context_weak_map_lookup_hash_index(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(
                Self::asm(this),
            )),
            &WeakMapLookupHashIndexArguments { table, key },
        );
        rt::object!(ScopedVar<Object, AssemblerMachineLoweringReducer>, result = ScopedVar::<Object, AssemblerMachineLoweringReducer>::construct::<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, V<Object>, MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>, List1GraphEmitter>(this, V::<Object>::from_v::<Undefined>(AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Undefined>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>)))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateMachineLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceMachineLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<Smi>(index),
                                V::<MaybeObject>::from_v::<Smi>(
                                    AssemblerOpInterfaceMachineLoweringReducer::smi_constant_3(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        Smi::from_int(-1),
                                    ),
                                ),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var::<Object, AssemblerMachineLoweringReducer>::assign::<
                        V<Object>,
                        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
                        List1GraphEmitter,
                    >(
                        result as *mut Var<Object, AssemblerMachineLoweringReducer>,
                        AssemblerOpInterfaceMachineLoweringReducer::load_fixed_array_element_word64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<FixedArray>::from_v::<EphemeronHashTable>(table),
                            AssemblerOpInterfaceMachineLoweringReducer::change_int32_to_int_ptr(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceMachineLoweringReducer::untag_smi_smi(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        index,
                                    ),
                                ),
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, AssemblerMachineLoweringReducer>::to_object_v_2::<
            MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
        >(result as *const Var<Object, AssemblerMachineLoweringReducer>)
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data(this: *mut Self) -> V<Object> {
        V::<Object>::from_op_index(AssemblerOpInterfaceMachineLoweringReducer::load_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                IsolateFieldId::ContinuationPreservedEmbedderData,
            ),
            MemoryRepresentation::uncompressed_tagged_pointer(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data(this: *mut Self, data: V<Object>) -> V<None_> {
        AssemblerOpInterfaceMachineLoweringReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceMachineLoweringReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                IsolateFieldId::ContinuationPreservedEmbedderData,
            ),
            data.base,
            MemoryRepresentation::uncompressed_tagged_pointer(),
            0,
        );
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_prepare_for_loop(
        this: *mut Self,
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
    pub unsafe fn allocate_bigint(this: *mut Self, bitfield: V<Word32>, digit: V<Word64>) -> V<BigInt> {
        if AssemblerMachineLoweringReducer::generating_unreachable_operations(Self::asm(this)) {
            return V::invalid();
        }
        let map = AssemblerOpInterfaceMachineLoweringReducer::heap_constant_handle::<Map>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<Factory>::bigint_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>),
        );
        let mut bigint = AssemblerOpInterfaceMachineLoweringReducer::allocate_2::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                BigInt::size_for(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(map),
        );
        AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_bigint_bitfield(),
            V::<Any>::from_v::<Word32>(if bitfield.base.valid() {
                bitfield
            } else {
                AssemblerOpInterfaceMachineLoweringReducer::word32_constant_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ZERO_BITFIELD,
                )
            }),
        );
        if digit.base.valid() {
            AssemblerOpInterfaceMachineLoweringReducer::initialize_field_field_access::<FreshlyAllocatedBigInt>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut bigint,
                &AccessBuilder::for_bigint_least_significant_digit64(),
                V::<Any>::from_v::<Word64>(digit),
            );
        }
        V::cast::<FreshlyAllocatedBigInt>(AssemblerOpInterfaceMachineLoweringReducer::finish_initialization::<
            FreshlyAllocatedBigInt,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut bigint
        ))
    }

    #[inline]
    pub unsafe fn tag_smi_or_overflow(
        this: *mut Self,
        input: V<Word32>,
        overflow: *mut Label<LabelBase_2<false>>,
        done: *mut Label<LabelBase<false, Number>>,
    ) {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterfaceMachineLoweringReducer::int32_add_check_overflow(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(input),
            ConstOrV::<Word32, u32>::from_v(input),
        );
        let check = AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 1>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            add,
        );
        goto_if!(this, ConditionWithHint::new(check, BranchHint::False), overflow);
        AssemblerOpInterfaceMachineLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Number>,
            *const TupleV<V<Number>>,
            TupleV<V<Number>>,
            TupleV<V<Number>>,
            (),
            (),
            (),
            (),
            List1GraphEmitter,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(
                AssemblerOpInterfaceMachineLoweringReducer::bitcast_word32_to_smi_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceMachineLoweringReducer::projection_word32::<Word32, 0>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        add,
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn compute_unseeded_hash(this: *mut Self, value: V<Word32>) -> V<Word32> {
        // Must match v8::base::hash32 followed by the SMI_HASH_MASK mask (i.e. the
        // body of smi_hash32 in utils.h). We use rapidhash "mum" on 64-bit
        // targets; on 32-bit targets the Turboshaft ia32 backend has no 64-bit
        // integer instruction selection, so we keep Wang's 32-bit mixer.

        let key = AssemblerOpInterfaceMachineLoweringReducer::change_uint32_to_uint64(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(value),
        );
        let a = AssemblerOpInterfaceMachineLoweringReducer::word64_bitwise_xor(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(key),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word64_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                RAPIDHASH_SECRET1,
            )),
        );
        let b = AssemblerOpInterfaceMachineLoweringReducer::word64_bitwise_xor(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(key),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word64_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                RAPIDHASH_SECRET2,
            )),
        );
        let lo = AssemblerOpInterfaceMachineLoweringReducer::word64_mul(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(a),
            ConstOrV::<Word64, usize>::from_v(b),
        );
        let hi = AssemblerOpInterfaceMachineLoweringReducer::uint64_mul_overflown_bits(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(a),
            ConstOrV::<Word64, usize>::from_v(b),
        );
        let hash = AssemblerOpInterfaceMachineLoweringReducer::truncate_word64_to_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineLoweringReducer::word64_bitwise_xor(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(lo),
                ConstOrV::<Word64, usize>::from_v(hi),
            )),
        );
        AssemblerOpInterfaceMachineLoweringReducer::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(hash),
            ConstOrV::<Word32, u32>::new(SMI_HASH_MASK),
        )
    }
}
