// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::type_traits;
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseWord64, optional, optional_2};
use crate::lib::source_location::{source_location, source_location_impl};
use crate::lib::tuple::{TupleBoolLoopLabel, TupleBoolV, TupleBoolWord32, TupleConstOrV, TupleV, TupleVV, tuple_0};
use crate::lib::utility::pair;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_30,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BitField,
};
use crate::src::base::flags::{CheckMapsFlags, Flags, bitand_4};
use crate::src::base::hashing::{RAPIDHASH_SECRET1, RAPIDHASH_SECRET2};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::memory::read_unaligned_value_str;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::base::vector::{ConstVector, vector_of};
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
    SMI_HASH_MASK, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2, StubCallMode, TAGGED_SIZE, TAGGED_SIZE_LOG2,
    UNDEFINED_NAN_UPPER32, UnicodeEncoding, WEAK_HEAP_OBJECT_MASK, kJSArgcReceiverSlots,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::common_operator::DeoptimizeParameters;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{
    BaseTaggedness, CheckForMinusZeroMode, MINUS_ZERO_BITS, MINUS_ZERO_HI_BITS, MINUS_ZERO_LO_BITS,
};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef, StringRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded, make_ref_handle_heap_object};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::{OperatorProperty, bitor};
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementAccess, ElementsTransition, ElementsTransitionMode, ElementsTransitionWithMultipleSources,
    GrowFastElementsMode,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    Allocate, Asm, AssemblerData, AssemblerOpInterface,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, BitcastHeapObjectToWordPtr, BitcastTaggedToWordPtr, Call,
    ChangeUint32ToUint64, ConditionWithHint, ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer,
    Data, EmitProjectionReducer, ExternalConstant, GeneratingUnreachableOperations, GraphEmitter, GraphZone,
    HeapConstant, Label, LabelBase, LabelBaseBlockData, LabelBaseBlockData_2, LabelBaseLikelyness, LabelBaseWord32,
    LabelBase_2, LabelFixedArray, LabelHeapNumber, Load, LoadExternalPointer, LoopLabelWord64, LoopLabel_2,
    OutputGraph, ReduceChangeOrDeopt, ReduceFloatUnary, ReduceIfReachableComment, ReduceIfReachableDeoptimizeIf,
    ReduceIfReachableShift, ReduceIfReachableWordBinop, ReduceObjectIs, ReduceTruncateJsPrimitiveToWord32OrDeopt,
    ReduceWordBinopDeoptOnOverflow, ReducerBase, Resolve, ScopedVar, SmiConstant, StackBottom, Store, Uninitialized,
    Var, Word32Constant, Word32ConstantI32, Word32Equal, WordConstant,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinLoadIC, BuiltinNumberToString, BuiltinStringComparison, BuiltinStringIndexOf, BuiltinStringSubstring,
    BuiltinToBoolean, CAN_TRIGGER_LAZY_DEOPT, CopyFastSmiOrObjectElements, CopyFastSmiOrObjectElementsArguments,
    FindOrderedHashEntry, FindOrderedHashEntryArguments, GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT, GrowFastElements,
    GrowFastElementsArguments, LoadICArguments, LoadSuperIC, LoadSuperICArguments,
    NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT, NewArgumentsElements, NewArgumentsElementsArguments,
    NumberToStringArguments, PlainPrimitiveToNumber, PlainPrimitiveToNumberArguments,
    STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT, SameValue, SameValueArguments, SameValueNumbersOnly,
    SameValueNumbersOnlyArguments, StringAddNoMapCheck, StringAddNoMapCheckArguments, StringComparisonArguments,
    StringEqualArguments, StringFastLocaleCompare, StringFastLocaleCompareArguments, StringFromCodePointAt,
    StringFromCodePointAtArguments, StringIndexOfArguments, StringSubstringArguments, StringToLowerCaseIntl,
    StringToLowerCaseIntlArguments, StringToNumber, StringToNumberArguments, ToBooleanArguments, ToObjectArguments,
    WeakMapLookupHashIndex, WeakMapLookupHashIndexArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{
    ReduceArgumentsLength, ReduceBigintBinop, ReduceBigintComparison, ReduceBigintUnary,
    ReduceCheckEqualsInternalizedString, ReduceCheckHomomorphic, ReduceCheckMaps, ReduceCheckedClosure,
    ReduceCompareMaps, ReduceConvert, ReduceConvertJsPrimitiveToObject, ReduceConvertJsPrimitiveToUntagged,
    ReduceConvertJsPrimitiveToUntaggedOrDeopt, ReduceConvertUntaggedToJsPrimitive, ReduceConvertWordToSmiOrDeopt,
    ReduceDeoptimizeIf, ReduceDoubleArrayMinMax, ReduceEnsureWritableFastElements, ReduceFindOrderedHashEntry,
    ReduceFloat64SameValue, ReduceFloatIs, ReduceGetContinuationPreservedEmbedderData, ReduceLoadDictionaryField,
    ReduceLoadFieldByIndex, ReduceLoadMessage, ReduceLoadStackArgument, ReduceLoadTypedElement,
    ReduceMaybeGrowFastElements, ReduceNewArgumentsElements, ReduceNewArray, ReduceNewConsString,
    ReduceObjectIsNumericValue, ReducePrepareForLoop, ReduceRuntimeAbort, ReduceSameValue,
    ReduceSetContinuationPreservedEmbedderData, ReduceStoreMessage, ReduceStoreTypedElement, ReduceStringAt,
    ReduceStringComparison, ReduceStringConcat, ReduceStringFromCodePointAt, ReduceStringIndexOf, ReduceStringLength,
    ReduceStringLocaleCompareIntl, ReduceStringOrOddballStrictEqual, ReduceStringSlice, ReduceStringSubstring,
    ReduceStringToCaseIntl, ReduceTransitionAndStoreArrayElement, ReduceTransitionElementsKind,
    ReduceTransitionElementsKindOrCheckMap, ReduceTruncateJsPrimitiveToUntagged, ReduceTypedArrayLength,
    ReduceWeakCollectionGet,
};
use crate::src::compiler::turboshaft::define_assembler_macros::{
    goto_2, goto_3, goto_if_2, goto_if_4, goto_if_not_2, goto_if_not_3,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::{FastApiCallLoweringReducer, Word32BitwiseAnd};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float, Float32, Float64, LazyFrameState, None_, OpIndex,
    OptionalOpIndex, OptionalV, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, BigIntBinopOpKind, BigIntComparisonOpKind, BigIntUnaryOpKind, ChangeOrDeoptOpKind,
    ConstantOp, ConstantOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DeoptimizeOp, DoubleArrayMinMaxOpKind, FindOrderedHashEntryOpKind,
    FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, LoadOpKind, LoadRootRegisterOp, NewArrayOpKind, NumericKind,
    OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT,
    Operation, OperationT, PhiOp, RetainOp, SameValueOpMode, StringAtOpKind, StringComparisonOpKind,
    StringToCaseIntlOpKind, TSCallDescriptor, TransitionAndStoreArrayElementOpKind,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind, UnreachableOp,
    WordBinopDeoptOnOverflowOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    AbortArguments, RuntimeAbort, RuntimeDescriptor, RuntimeTransitionElementsKind, StringCharCodeAt,
    StringCharCodeAtArguments, StringToUpperCaseIntl, StringToUpperCaseIntlArguments, TerminateExecution,
    TransitionElementsKindArguments, TryMigrateInstance, TryMigrateInstanceAndMarkMapAsMigrationTarget,
    TryMigrateInstanceAndMarkMapAsMigrationTargetArguments, TryMigrateInstanceArguments,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::which_power_of_two_i32;
use crate::src::copies::base::logging::cmp_eq_impl_input_interpretation;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::bit::bit_floor;
use crate::src::copies::lib::tuple::{TupleBool, TupleWord32ConstOrV};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::{BigInt, FreshlyAllocatedBigInt};
use crate::src::objects::code::Code;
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
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::ordered_hash_table::{NOT_FOUND, OrderedHashMap, OrderedHashTable};
use crate::src::objects::property_details::{PropertyDetails, PropertyKind, PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, FlatContent, ObjectTraitsSeqOneByteString, SeqOneByteString, SeqTwoByteString,
    SharedStringAccessGuardIfNeeded, SlicedString, String,
};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{JSAny, JSPrimitive, MaybeObject, Number, Numeric, Union};
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use std::ptr;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;

/// MachineLoweringReducer, formerly known as EffectControlLinearizer, lowers
/// simplified operations to machine operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringReducer<Next> {
    pub base: Next,
    pub isolate: *mut Isolate,
    pub factory: *mut Factory,
    pub broker: *mut JSHeapBroker,
    pub undetectable_objects_protector: optional<bool>,
}

impl<Next: Copy> MachineLoweringReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        Next: Construct<U, V, W, (), (), (), (), (), (), ()>,
        T: Data,
        Self: Asm<T>,
    {
        <Next as Construct<U, V, W, (), (), (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).isolate = PipelineData::isolate(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        (*this).factory = if !(*this).isolate.is_null() { Isolate::factory((*this).isolate) } else { ptr::null_mut() };
        (*this).broker = PipelineData::broker(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        (*this).undetectable_objects_protector = optional::<bool>::new_bool();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn needs_heap_object_check(this: *mut Self, input_assumptions: ObjectIsOpInputAssumptions) -> bool {
        // TODO(nicohartmann@): Consider type information once we have that.
        match input_assumptions {
            ObjectIsOpInputAssumptions::None => true,
            ObjectIsOpInputAssumptions::HeapObject | ObjectIsOpInputAssumptions::BigInt => false,
        }
    }

    #[inline]
    pub unsafe fn js_any_is_not_primitive_heap_object<T: Copy, U: Copy>(
        this: *mut Self,
        value: V<Object>,
        mut value_map: V<Map>,
    ) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            LoadMapField + Uint32LessThan + TruncateWordPtrToWord32 + BitcastHeapObjectToWordPtr<(), (), (), ()>,
        Self: Asm<T>,
    {
        if !value_map.base.valid() {
            value_map =
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as LoadMapField>::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    value,
                    SharedFlag::new(false),
                );
        }
        // Assumes only primitive objects and JS_RECEIVER's are passed here. All
        // primitive object's maps are in RO space and are allocated before all
        // JS_RECEIVER maps. Thus primitive object maps have smaller (compressed)
        // addresses.
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Uint32LessThan>::uint32_less_than(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::new(crate::static_roots::NonJsReceiverMapLimit), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as TruncateWordPtrToWord32>::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word64, usize>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastHeapObjectToWordPtr<(), (), (), ()>>::bitcast_heap_object_to_word_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), V::<HeapObject>::from_v(value_map))))))
    }

    #[inline]
    pub unsafe fn get_string_encoding<T: Copy>(
        this: *mut Self,
        string: V<String>,
    ) -> MachineLoweringReducerStringEncoding
    where
        T: Get,
        Self: Asm<T>,
    {
        let constant = Operation::try_cast_op_mask_t::<
            ConstantOp,
            { OP_MASK_T_MASK_1095216660735 },
            { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
        >(<T as Get>::get(<Self as Asm<T>>::asm(this), string.base));
        if constant.is_null() {
            return MachineLoweringReducerStringEncoding::Unknown;
        }
        rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
        let ref_ = make_ref_handle_heap_object((*this).broker, ConstantOp::handle(constant));
        if !ObjectRef::is_string(&raw const ref_.base) {
            // This can only happen in unreachable code.
            return MachineLoweringReducerStringEncoding::Unknown;
        }
        if StringRef::is_one_byte_representation(&ObjectRef::as_string(&raw const ref_.base)) {
            MachineLoweringReducerStringEncoding::OneByte
        } else {
            MachineLoweringReducerStringEncoding::TwoByte
        }
    }

    #[inline]
    pub unsafe fn allocate_seq_two_byte_string<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized<SeqTwoByteString>
    where
        T: Data,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComment
            + Allocate<SeqTwoByteString>
            + Store
            + Word32ConstantI32
            + SeqTwoByteStringMapConstant
            + Word32Constant
            + ReduceIfReachableShift<Word, V<Word>>,
        Self: Asm<T>,
        Next: AllocateSeqTwoByteStringValue,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::code_comment(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            MessageWithSourceLocation::new(
                c"AllocateSeqTwoByteString".as_ptr(),
                SourceLocation::current(source_location {
                    __ptr: <Next as AllocateSeqTwoByteStringValue>::value().p(),
                }),
            ),
        );
        // DCHECK_GT(length, 0);
        // Allocate a new string object.
        let mut string = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Allocate<
            SeqTwoByteString,
        >>::allocate(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word64, usize>::new(SeqTwoByteString::size_for(length as i32) as usize),
            type_,
            AllocationAlignment::TaggedAligned,
        );
        // Set padding to 0.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut string,
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                0,
            )
            .base,
            MemoryRepresentation::uint32(),
            WriteBarrierKind::NoWriteBarrier,
            SeqTwoByteString::size_for(length as i32).wrapping_sub(OBJECT_ALIGNMENT as i32),
        );
        // Initialize remaining fields.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_object::<SeqTwoByteString>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), &raw mut string, &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as SeqTwoByteStringMapConstant>::seq_two_byte_string_map_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<
            SeqTwoByteString,
            String,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut string,
            &AccessBuilderTS::for_string_length(),
            ConstOrV::new(length),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<SeqTwoByteString, Name>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut string,
            &AccessBuilderTS::for_name_raw_hash_field(),
            ConstOrV::new(Name::EMPTY_HASH_FIELD as u32),
        );
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    /// Pass {bitfield} = {digit} = OpIndex::invalid() to construct the canonical
    /// 0n BigInt.
    #[inline]
    pub unsafe fn allocate_bigint<T: Copy, U: Copy>(this: *mut Self, bitfield: V<Word32>, digit: V<Word64>) -> V<BigInt>
    where
        T: GeneratingUnreachableOperations,
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: HeapConstant<Map>
            + Allocate<FreshlyAllocatedBigInt>
            + WordConstant<(), (), (), (), ()>
            + ReduceIfReachableShift<Word, V<Word>>
            + Word32Constant
            + Store,
    {
        if <T as GeneratingUnreachableOperations>::generating_unreachable_operations(<Self as Asm<T>>::asm(this)) {
            return V::invalid();
        }
        // DCHECK(Is64());
        // DCHECK_EQ(bitfield.valid(), digit.valid());
        let map =
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                FactoryBase::<Factory>::bigint_map((*this).factory as *mut FactoryBase<Factory>),
            );
        let mut bigint = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Allocate<
            FreshlyAllocatedBigInt,
        >>::allocate(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    BigInt::size_for(if digit.base.valid() { 1i32 } else { 0i32 } as u32) as isize,
                ),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_field_access::<
            FreshlyAllocatedBigInt,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::from_v(map),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_field_access::<
            FreshlyAllocatedBigInt,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut bigint,
            &AccessBuilder::for_bigint_bitfield(),
            V::from_v::<Word32>(if bitfield.base.valid() {
                bitfield
            } else {
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ZERO_BITFIELD,
                )
            }),
        );
        if digit.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_field_access::<
                FreshlyAllocatedBigInt,
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                &raw mut bigint,
                &AccessBuilder::for_bigint_least_significant_digit64(),
                V::from_v(digit),
            );
        }
        V::cast(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            &raw mut bigint,
        ))
    }

    /// `is_non_zero` converts any non-0 value into 1.
    #[inline]
    pub unsafe fn is_non_zero<T: Copy, U: Copy>(this: *mut Self, value: V<Word32>) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32Equal,
        Self: Asm<T>,
    {
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Equal>::word32_equal(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Equal>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(value),
                    ConstOrV::<Word32, u32>::new(0),
                ),
            ),
            ConstOrV::<Word32, u32>::new(0),
        )
    }

    #[inline]
    pub unsafe fn allocate_heap_number<T: Copy, U: Copy>(this: *mut Self, value: V<Float64>) -> V<HeapNumber>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Allocate<HeapNumber>
            + WordConstant<(), (), (), (), ()>
            + HeapConstant<Map>
            + ReduceIfReachableShift<Word, V<Word>>
            + Word32Constant
            + Store,
        Self: Asm<T>,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::allocate_heap_number_with_value(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            value,
            (*this).factory,
        )
    }

    /// Accepts the sequential, internalized and shared one-byte string maps
    /// alike, matching InstanceTypeChecker::is_seq_one_byte_string(Tagged<Map>).
    /// Guards on a string constant's map need the whole set: the string can be
    /// internalized or shared in place afterwards, which stores one of the other
    /// maps without changing the layout the guarded code reads.
    #[inline]
    pub unsafe fn is_seq_one_byte_string_map<T: Copy, U: Copy>(this: *mut Self, map: V<Map>) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: TruncateWordPtrToWord32
            + BitcastTaggedToWordPtr<(), (), (), (), (), (), (), ()>
            + Word32BitwiseAnd
            + Uint32LessThanOrEqual
            + Word32Equal,
        Self: Asm<T>,
    {
        let map_bits = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as TruncateWordPtrToWord32>::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word64, usize>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastTaggedToWordPtr<(), (), (), (), (), (), (), ()>>::bitcast_tagged_to_word_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), V::<Object>::from_v(map))));
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Uint32LessThanOrEqual>::uint32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::SEQ_STRING.second))), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Equal>::word32_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::<Word32, u32>::new(STRING_MAP_ENCODING_MASK))), ConstOrV::<Word32, u32>::new(ONE_BYTE_STRING_MAP_BIT))))
    }

    #[inline]
    pub unsafe fn load_from_seq_one_byte_string<T: Copy, U: Copy>(
        this: *mut Self,
        receiver: V<Object>,
        position: V<Word64>,
    ) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadNonArrayBufferElement,
        Self: Asm<T>,
    {
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as LoadNonArrayBufferElement>::load_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), receiver, &AccessBuilder::for_seq_one_byte_string_character(), position)
    }

    #[inline]
    pub unsafe fn migrate_instance_or_deopt<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), (), (), ()>
            + ReduceIfReachableShift<Word, V<Word>>
            + Word32Constant
            + Word32BitwiseAnd
            + ReduceIfReachableDeoptimizeIf<(), (), (), (), (), (), (), ()>
            + ExternalConstant<(), (), (), (), ()>
            + Word32ConstantI32
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + SmiConstant
            + ObjectIsSmi
            + Load,
        Self: Asm<T>,
        T: GeneratingUnreachableOperations + OutputGraph + Data,
    {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            V::from_v(heap_object_map),
            &AccessBuilder::for_map_bit_field3(),
        );
        let deprecated = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield3), ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            deprecated,
            frame_state,
            DeoptimizeReason::WrongMap,
            feedback,
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<
            TryMigrateInstance,
            TryMigrateInstanceArguments,
            Object,
            { TryMigrateInstance::FUNCTION as i32 },
            { TryMigrateInstance::CAN_TRIGGER_LAZY_DEOPT },
            RuntimeDescriptor<TryMigrateInstance>,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::no_context_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ),
            &TryMigrateInstanceArguments { heap_object },
        );
        // TryMigrateInstance returns a Smi value to signal failure.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as ObjectIsSmi>::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                result,
            ),
            frame_state,
            DeoptimizeReason::InstanceMigrationFailed,
            feedback,
        );
    }

    #[inline]
    pub unsafe fn try_migrate_instance_and_mark_map_as_migration_target<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), (), (), ()>
            + ReduceIfReachableShift<Word, V<Word>>
            + Word32Constant
            + Word32BitwiseAnd
            + ReduceIfReachableDeoptimizeIf<(), (), (), (), (), (), (), ()>
            + ExternalConstant<(), (), (), (), ()>
            + Word32ConstantI32
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + SmiConstant
            + Load,
        Self: Asm<T>,
        T: GeneratingUnreachableOperations + OutputGraph + Data,
    {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            V::from_v(heap_object_map),
            &AccessBuilder::for_map_bit_field3(),
        );
        let deprecated = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield3), ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            deprecated,
            frame_state,
            DeoptimizeReason::WrongMap,
            feedback,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<
            TryMigrateInstanceAndMarkMapAsMigrationTarget,
            TryMigrateInstanceAndMarkMapAsMigrationTargetArguments,
            Object,
            { TryMigrateInstanceAndMarkMapAsMigrationTarget::FUNCTION as i32 },
            { TryMigrateInstanceAndMarkMapAsMigrationTarget::CAN_TRIGGER_LAZY_DEOPT },
            RuntimeDescriptor<TryMigrateInstanceAndMarkMapAsMigrationTarget>,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::no_context_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ),
            &TryMigrateInstanceAndMarkMapAsMigrationTargetArguments { heap_object },
        );
    }

    /// TODO(nicohartmann@): Might use the CallBuiltinDescriptors here.
    #[inline]
    pub unsafe fn call_builtin_for_bigint_op<T: Copy, U: Copy>(
        this: *mut Self,
        builtin: Builtin,
        arguments: initializer_list<OpIndex>,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            SmiConstant + Call<AnyOrNone> + HeapConstant<Code>,
        Self: Asm<T>,
        T: GraphZone,
    {
        // DCHECK_IMPLIES(builtin == Builtin::kBigIntUnaryMinus, arguments.size() == 1);
        // DCHECK_IMPLIES(builtin != Builtin::kBigIntUnaryMinus, arguments.size() == 2);
        rt::object!(SmallVector<OpIndex, 4>, args = <SmallVector<OpIndex, 4>>::construct_with_init::<{ INLINE_SIZE_4 }>(arguments, rt::zeroed!(allocator<OpIndex>)));
        SmallVector::push_back(
            args,
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::no_context_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            )
            .base,
        );
        let callable = Builtins::CallableFor((*this).isolate, builtin);
        let descriptor = Linkage::get_stub_call_descriptor(
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            bitor(OperatorProperty::Foldable, OperatorProperty::NoThrow),
            StubCallMode::CallCodeObject,
        );
        let ts_descriptor = TSCallDescriptor::create(
            descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            ptr::null(),
        );
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Call<AnyOrNone>>::call(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), V::<CallTarget>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Code>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), callable.code())), OptionalV::from_v(V::<LazyFrameState>::invalid()), vector_of::<_, OpIndex>(args).to_vector(), ts_descriptor, OpEffects::new().can_call_anything()).base
    }

    #[inline]
    pub unsafe fn get_builtin_for_bigint_binop(this: *mut Self, kind: BigIntBinopOpKind) -> Builtin {
        match kind {
            BigIntBinopOpKind::Add => builtin::BigIntAddNoThrow,
            BigIntBinopOpKind::Sub => builtin::BigIntSubtractNoThrow,
            BigIntBinopOpKind::Mul => builtin::BigIntMultiplyNoThrow,
            BigIntBinopOpKind::Div => builtin::BigIntDivideNoThrow,
            BigIntBinopOpKind::Mod => builtin::BigIntModulusNoThrow,
            BigIntBinopOpKind::BitwiseAnd => builtin::BigIntBitwiseAndNoThrow,
            BigIntBinopOpKind::BitwiseOr => builtin::BigIntBitwiseOrNoThrow,
            BigIntBinopOpKind::BitwiseXor => builtin::BigIntBitwiseXorNoThrow,
            BigIntBinopOpKind::ShiftLeft => builtin::BigIntShiftLeftNoThrow,
            BigIntBinopOpKind::ShiftRightArithmetic => builtin::BigIntShiftRightNoThrow,
        }
    }

    #[inline]
    pub unsafe fn build_typed_array_data_pointer<T: Copy, U: Copy>(
        this: *mut Self,
        base: V<Object>,
        external: V<Word64>,
    ) -> V<Word64>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: BitcastTaggedToWordPtr<(), (), (), (), (), (), (), ()>
            + ChangeUint32ToUint64
            + TruncateWordPtrToWord32
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize, (), (), (), (), ()>,
    {
        if (*AssemblerOpInterface::matcher((<Self as Asm<T>>::asm(this) as *const u8).add(size_of::<AssemblerData>())
            as *const AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>))
        .match_zero(V::from_v(base))
        {
            return external;
        }
        let mut untagged_base =
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastTaggedToWordPtr<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >>::bitcast_tagged_to_word_ptr(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), base
            );
        // Zero-extend Tagged_t to uint_ptr according to current compression
        // scheme so that the addition with |external_pointer| (which already
        // contains compensated offset value) will decompress the tagged value.
        // See JSTypedArray::external_pointer_compensation_for_on_heap_array() for
        // details.
        untagged_base = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as TruncateWordPtrToWord32>::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), ConstOrV::<Word64, usize>::from_v(untagged_base)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
            ConstOrV::<Word64, usize>::from_v(untagged_base),
            ConstOrV::<Word64, usize>::from_v(external),
        )
    }

    #[inline]
    pub unsafe fn transition_elements_to<T: Copy, U: Copy>(
        this: *mut Self,
        array: V<JSArray>,
        from: ElementsKind,
        to: ElementsKind,
        target_map: Handle<Map>,
    ) where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: HeapConstant<Map>
            + ExternalConstant<(), (), (), (), ()>
            + Word32ConstantI32
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + SmiConstant
            + ReduceIfReachableShift<Word, V<Word>>
            + Word32Constant
            + Store,
        T: GeneratingUnreachableOperations + Data + OutputGraph,
    {
        // DCHECK(is_more_general_elements_kind_transition(from, to));
        // DCHECK(to == HOLEY_ELEMENTS || to == HOLEY_DOUBLE_ELEMENTS);
        if is_simple_map_change_transition(from, to) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_field::<JSArray>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), array, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), target_map)));
        } else {
            // Instance migration, call out to the runtime for {array}.
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<
                RuntimeTransitionElementsKind,
                TransitionElementsKindArguments,
                Object,
                { RuntimeTransitionElementsKind::FUNCTION as i32 },
                { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT },
                RuntimeDescriptor<RuntimeTransitionElementsKind>,
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                ),
                &TransitionElementsKindArguments {
                    object: V::from_v(array),
                    target_map: <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<
                        Map,
                    >>::heap_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), target_map
                    ),
                },
            );
        }
    }

    #[inline]
    pub unsafe fn compare_map_against_multiple_maps<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object_map: V<Map>,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
            + HeapConstant<Map>
            + TaggedEqual
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Word32Constant,
        Self: Asm<T>,
    {
        if (*maps).is_empty() {
            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), 0);
        }
        let mut result = V::<Word32>::new();
        let mut i: usize = 0;
        while i < (*maps).size() {
            let map = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)), MapRef::object(&(*maps).index(i)));
            if i == 0 {
                result =
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as TaggedEqual>::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        V::<MaybeObject>::from_v(heap_object_map),
                        V::<MaybeObject>::from_v(map),
                    );
            } else {
                result =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(result),
                        ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as TaggedEqual>::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm<T>>::asm(this)),
                            V::<MaybeObject>::from_v(heap_object_map),
                            V::<MaybeObject>::from_v(map),
                        )),
                    );
            }
            i += 1;
        }
        result
    }

    #[inline]
    pub unsafe fn depend_on_no_undetectable_objects_protector(this: *mut Self) -> bool {
        if !(*this).undetectable_objects_protector.to_bool() {
            rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
            (*this).undetectable_objects_protector =
                optional::from_value(CompilationDependencies::depend_on_no_undetectable_objects_protector(
                    JSHeapBroker::dependencies((*this).broker),
                ));
        }
        *optional::deref_mut(&raw mut (*this).undetectable_objects_protector)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Construct<T, U, V, W, (), (), (), (), (), ()>
    for MachineLoweringReducer<Next>
where
    Next: Construct<U, V, W, (), (), (), (), (), (), ()>,
    T: Data,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MachineLoweringReducer::<Next>::construct::<T, U, V, W>(this) }
}

impl<Next: Copy> Destroy for MachineLoweringReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MachineLoweringReducer::<Next>::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MachineLoweringReducerStringEncoding {
    OneByte,
    TwoByte,
    Unknown,
}

impl
    MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>
{
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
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
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(V::cast(input)), ConstOrV::new(0)), frame_state, DeoptimizeReason::LostPrecision, feedback);
                input
            }
            ChangeOrDeoptOpKind::Int64ToInt32 => {
                let i64_input = V::<Word64>::cast(input);
                let i32_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(i32_))), ConstOrV::<Word64, usize>::from_v(i64_input)), frame_state, DeoptimizeReason::LostPrecision, feedback);
                V::<Untagged>::from_v(i32_)
            }
            ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger => {
                let i64_input = V::<Word64>::cast(input);
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_input), ConstOrV::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize))), ConstOrV::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32))), ConstOrV::new(0));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v(i64_input)
            }
            ChangeOrDeoptOpKind::Uint64ToInt32 => {
                let i64_input = V::<Word64>::cast(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                        ConstOrV::new(MAX_INT as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_input)))
            }
            ChangeOrDeoptOpKind::Uint64ToInt64 => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(V::cast(input)),
                        ConstOrV::new(isize::MAX as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                input
            }
            ChangeOrDeoptOpKind::Float64ToInt32 => {
                let f64_input = V::<Float64>::cast(input);
                let i32_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(i32_))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(i32_), ConstOrV::<Word32, u32>::new(0)), BranchHint::False), &raw mut state) {
                            // In case of 0, we need to check the high bits for the IEEE -0
                            // pattern.
                            let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(0));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                V::<Untagged>::from_v(i32_)
            }
            ChangeOrDeoptOpKind::Float64ToUint32 => {
                let f64_input = V::<Float64>::cast(input);
                let ui32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_uint32_overflow_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(ui32))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(ui32), ConstOrV::<Word32, u32>::new(0)), BranchHint::False), &raw mut state) {
                            // In case of 0, we need to check the high bits for the IEEE -0
                            // pattern.
                            let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(0));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                V::<Untagged>::from_v(ui32)
            }
            ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger => {
                let f64_input = V::<Float64>::cast(input);
                let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) {
                            // In case of 0, we need to check the high bits for the IEEE -0
                            // pattern.
                            let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(0));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize))), ConstOrV::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32))), ConstOrV::new(0));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToInt64 => {
                let f64_input = V::<Float64>::cast(input);
                let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) {
                            // In case of 0, we need to check the high bits for the IEEE -0
                            // pattern.
                            let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(0));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                V::<Untagged>::from_v(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToUint64 => {
                let f64_input = V::<Float64>::cast(input);
                let ui64 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_uint64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(ui64))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(ui64), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) {
                            // In case of 0, we need to check the high bits for the IEEE -0
                            // pattern.
                            let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(0));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                V::<Untagged>::from_v(ui64)
            }
            ChangeOrDeoptOpKind::Int32ToUint64 => {
                let v32 = V::<Word32>::cast(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::new(0)), frame_state, DeoptimizeReason::OutOfBounds, feedback);
                V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))
            }
            ChangeOrDeoptOpKind::Int64ToUint64 => {
                let v64 = V::<Word64>::cast(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(v64),
                        ConstOrV::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    feedback,
                );
                V::<Untagged>::from_v(v64)
            }
            ChangeOrDeoptOpKind::Float64NotHole => {
                let f64_input = V::<Float64>::cast(input);
                // First check whether {value} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input), ConstOrV::<Float64, f64>::from_v(f64_input)), BranchHint::True), &raw mut state) {
                        // ...and only if {value} is a NaN, perform the expensive bit
                        // check. See http://crbug.com/v8/8264 for details.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(HOLE_NAN_UPPER32)), frame_state, DeoptimizeReason::Hole, feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::new(UNDEFINED_NAN_UPPER32)), frame_state, DeoptimizeReason::Hole, feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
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
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm(this), condition.base),
            ) {
                if negated {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(condition, BranchHint::True), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, DeoptimizeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), frame_state, parameters);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(condition, BranchHint::False), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, DeoptimizeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), frame_state, parameters);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                return V::invalid();
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >::reduce_deoptimize_if_assembler(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >,
            condition,
            frame_state,
            negated,
            parameters,
        )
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
                // DCHECK_IMPLIES(kind == ObjectIsOp::Kind::BigInt64, Is64());
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if !matches!(input_assumptions, ObjectIsOpInputAssumptions::BigInt) {
                    if Self::needs_heap_object_check(this, input_assumptions) {
                        // Check for Smi.
                        goto_if_2!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
                    let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                    let is_bigint_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::bigint_map((*this).factory as *mut FactoryBase<Factory>))));
                    goto_if_not_2!(this, ConditionWithHint::new(is_bigint_map, BranchHint::None), done, 0);
                }
                if matches!(kind, ObjectIsOpKind::BigInt) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        _,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                    );
                } else {
                    // DCHECK_EQ(kind, ObjectIsOp::Kind::BigInt64);
                    // We have to perform check for BigInt64 range.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        &AccessBuilder::for_bigint_bitfield(),
                    );
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(0)), BranchHint::None), done, 1);
                    // Length must be 1.
                    let length_field = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BIT_FIELD_MASK_8));
                    goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(length_field), ConstOrV::new(1 << BIT_FIELD_SHIFT_8)), BranchHint::None), done, 0);
                    // Check if it fits in 64 bit signed int.
                    let lsd =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input,
                            &AccessBuilder::for_bigint_least_significant_digit64(),
                        );
                    let magnitude_check =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(lsd),
                            ConstOrV::new(isize::MAX as usize),
                        );
                    goto_if_2!(this, ConditionWithHint::new(magnitude_check, BranchHint::None), done, 1);
                    // The BigInt probably doesn't fit into signed int64. The only
                    // exception is int64_t::min. We check for this.
                    let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(<BitField<bool, 0, 1>>::MASK_BOOL));
                    let sign_check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(sign), ConstOrV::new(<BitField<bool, 0, 1>>::MASK_BOOL));
                    goto_if_not_2!(this, ConditionWithHint::new(sign_check, BranchHint::None), done, 0);
                    let min_check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(lsd), ConstOrV::new(isize::MIN as usize));
                    goto_if_2!(this, ConditionWithHint::new(min_check, BranchHint::None), done, 1);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        _,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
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
                        let is_undefined = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(input), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                        let is_null = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(input), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_null(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::null_value((*this).factory as *mut FactoryBase<Factory>))));
                        return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(is_undefined),
                            ConstOrV::<Word32, u32>::from_v(is_null),
                        );
                    }
                }
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(input))))), ConstOrV::new(crate::static_roots::NullValue)), BranchHint::None), done, 1);
                }
                // Load bitfield from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(map),
                    &AccessBuilder::for_map_bit_field(),
                );
                let mut check = V::<Word32>::new();
                match kind {
                    ObjectIsOpKind::Callable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32))));
                    }
                    ObjectIsOpKind::Constructor => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32))));
                    }
                    ObjectIsOpKind::DetectableCallable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32 | BitField::<bool, 1, 1, u8>::MASK_BOOL as u32))));
                    }
                    ObjectIsOpKind::NonCallable | ObjectIsOpKind::Receiver => {
                        if kind == ObjectIsOpKind::NonCallable {
                            check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(0), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32))));
                            goto_if_not_2!(this, ConditionWithHint::new(check, BranchHint::None), done, 0);
                        }
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                        // Null and Undefined have already been checked before loading the
                        // map.
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::Undetectable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32))));
                    }
                    _ => {
                        unreachable!();
                    }
                }
                goto_2!(this, done, check);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::Smi => {
                // If we statically know that this is a heap object, it cannot be a Smi.
                if !Self::needs_heap_object_check(this, input_assumptions) {
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 0);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                )
            }
            ObjectIsOpKind::Number => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::NumberOrUndefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, 1);
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map((*this).factory as *mut FactoryBase<Factory>)))));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::NumberFitsInt32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, 0);
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast(input)), NumericKind::Int32));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::NumberOrBigInt => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // DCHECK_NE(input_assumptions, ObjectIsOp::InputAssumptions::kBigInt);
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, 1);
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::bigint_map((*this).factory as *mut FactoryBase<Factory>)))));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::StringOrOddball => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::ODDBALL_TYPE as u32)), BranchHint::None), done, 1);
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v(map)
                    )
                );
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::String => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v(map)
                    )
                );
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::Symbol => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::from_v(map))))), ConstOrV::<Word32, u32>::new(crate::static_roots::SymbolMap)));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::ArrayBufferView => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                let mut check: V<Word32> = match kind {
                    ObjectIsOpKind::ArrayBufferView => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32))), ConstOrV::new((instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE as u32).wrapping_sub(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32).wrapping_add(1))),
                    _ => unreachable!(),
                };
                goto_2!(this, done, check);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            ObjectIsOpKind::InternalizedString => {
                // DCHECK_EQ(input_assumptions, ObjectIsOp::InputAssumptions::kHeapObject);
                // Load instance type from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK))), ConstOrV::new(kInternalizedTag))
            }
            ObjectIsOpKind::StringOrStringWrapper => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input, SharedFlag::new(false));
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::FIRST_NONSTRING_TYPE as u32)), BranchHint::None), done, 1);
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as u32)), BranchHint::None), done, 0);
                let bitfield2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(map),
                    &AccessBuilder::for_map_bit_field2(),
                );
                let elements_kind = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield2), ConstOrV::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32));
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(((ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::None), done, 1);
                let mut check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(((ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32), ConstOrV::<Word32, u32>::from_v(elements_kind));
                goto_2!(this, done, check);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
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
                    let value_f32 = V::<Float32>::cast(value);
                    let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_sub::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                    );
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_equal::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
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
        // DCHECK_EQ(rep, FloatRepresentation::Float64());
        let value_f64 = V::<Float64>::cast(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(value_f64)), BranchHint::True), done, 0);
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Float64Undefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(value_f64)), BranchHint::True), done, 0);
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(value_f64)), BranchHint::True), done, 0);
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(hi), ConstOrV::new(UNDEFINED_NAN_UPPER32)), BranchHint::None), done, 1);
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(hi), ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)));
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Finite => {
                let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(value_f64));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::from_v(diff),
                )
            }
            NumericKind::Integer => {
                let trunc = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_to_zero(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(trunc));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::new(0.0),
                )
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let trunc = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_to_zero(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(trunc));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(diff), ConstOrV::new(0.0)), BranchHint::None), done, 0);
                let in_range = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_abs_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(trunc))), ConstOrV::new(MAX_SAFE_INTEGER));
                goto_2!(this, done, in_range);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Int32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), done, 0);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                        // Checking -0.
                        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::new(0)), BranchHint::None), done, 0);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), done, 0);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                        // Checking -0.
                        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::new(0)), BranchHint::None), done, 0);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let add =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_add_check_overflow_2::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(v32),
                        ConstOrV::<Word32, u32>::from_v(v32),
                    );
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    add,
                );
                goto_if_2!(this, ConditionWithHint::new(overflow, BranchHint::None), done, 0);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result
            }
            NumericKind::MinusZero => {
                if is64() {
                    let value64 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_float64_to_word64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(value64), ConstOrV::new(MINUS_ZERO_BITS as usize))
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_low_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_lo), ConstOrV::new(MINUS_ZERO_LO_BITS as u32)), BranchHint::None), done, 0);
                    let value_hi =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_hi), ConstOrV::<Word32, u32>::new(MINUS_ZERO_HI_BITS as u32)));
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(value_f64));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(diff), ConstOrV::new(0))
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
        // DCHECK_EQ(input_rep, FloatRepresentation::Float64());
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        match kind {
            NumericKind::Finite
            | NumericKind::Integer
            | NumericKind::SafeInteger
            | NumericKind::Int32
            | NumericKind::Smi => {
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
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
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                input,
                SharedFlag::new(false),
            );
        goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, 0);
        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(input));
        goto_2!(
            this,
            done,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
                kind
            )
        );
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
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
                    V::<Object>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                            PlainPrimitiveToNumber,
                            *const PlainPrimitiveToNumberArguments,
                            Number,
                            _,
                            { PlainPrimitiveToNumber::FUNCTION },
                            { PlainPrimitiveToNumber::CAN_TRIGGER_LAZY_DEOPT },
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &PlainPrimitiveToNumberArguments { input: V::cast(input) },
                        ),
                    )
                } else {
                    V::<Object>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                            StringToNumber,
                            *const StringToNumberArguments,
                            Number,
                            _,
                            { StringToNumber::FUNCTION },
                            { StringToNumber::CAN_TRIGGER_LAZY_DEOPT },
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &StringToNumberArguments { input: V::cast(input) },
                        ),
                    )
                }
            }
            ConvertOpKind::Boolean => {
                V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    BuiltinToBoolean,
                    *const ToBooleanArguments,
                    Boolean,
                    _,
                    { BuiltinToBoolean::FUNCTION },
                    { BuiltinToBoolean::CAN_TRIGGER_LAZY_DEOPT },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &ToBooleanArguments { input },
                ))
            }
            ConvertOpKind::String => {
                V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    BuiltinNumberToString,
                    *const NumberToStringArguments,
                    String,
                    _,
                    { BuiltinNumberToString::FUNCTION },
                    { BuiltinNumberToString::CAN_TRIGGER_LAZY_DEOPT },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NumberToStringArguments { input: V::cast(input) },
                ))
            }
            ConvertOpKind::Smi => {
                // DCHECK_EQ(from, ConvertOp::Kind::kNumberOrOddball);
                rt::object!(
                    Label<LabelBase<false, Smi>>,
                    done = Label::<LabelBase<false, Smi>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input,
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(V::<Smi>::cast(input)),
                );
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Float64,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    &AccessBuilder::for_heap_number_or_oddball_value(),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value))))));
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<Smi>>,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Object>::from_v(result)
            }
            ConvertOpKind::HeapObject => {
                // DCHECK_EQ(from, ConvertOp::Kind::kObject);
                rt::object!(ScopedVar<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, V<HeapObject>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, V::<HeapObject>::cast(input)));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input,
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) {
                        Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(result as *mut Var<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, V::<HeapObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_int32_to_heap_number::<(), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(input)))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                Var::to_v_2::<Object, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                    result as *const Var<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                )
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
                // DCHECK(Is64());
                // DCHECK_EQ(input_rep, RegisterRepresentation::word64());
                let input_w64 = V::<Word64>::cast(input);
                rt::object!(
                    Label<LabelBase<false, BigInt>>,
                    done = Label::<LabelBase<false, BigInt>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<BigInt>>, TupleV<V<BigInt>>, TupleV<V<BigInt>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::new(0)), BranchHint::None), done, &TupleV::from_value(Self::allocate_bigint::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, V::invalid(), V::invalid())));
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(BitField::<u32, 8, 24, u32>::encode::<{ BitField::<u32, 8, 24, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(1)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::new((63 - BIT_FIELD_SHIFT_0) as u32))))));
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::new(63));
                    let absolute_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_bitwise_xor(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::<Word64, usize>::from_v(sign_mask))), ConstOrV::<Word64, usize>::from_v(sign_mask));
                    goto_2!(
                        this,
                        done,
                        Self::allocate_bigint::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, bitfield, absolute_value),
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>
                    );
                } else {
                    // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Unsigned);
                    let bitfield: u32 = 256;
                    goto_2!(this, done, Self::allocate_bigint::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), bitfield), input_w64), *const TupleV<V<BigInt>>, TupleV<V<BigInt>>);
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<BigInt>>,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)));
                        }
                        // DCHECK(smi_values_are31_bits());
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            overflow = Label::<LabelBase_2<false>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        Self::tag_smi_or_overflow(this, input_w32, overflow, done);
                        let is_bound_979 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), overflow, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_979 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)))));
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBoolV<V<Number>>, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v(result)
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32), ConstOrV::new(Smi::MAX_VALUE as u32)), BranchHint::None), done, &TupleV::<V<Number>>::from_value_2::<_, Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)))));
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBoolV<V<Number>>, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            outside_smi_range =
                                Label::<LabelBase_2<false>>::construct::<
                                    MachineLoweringReducer<
                                        FastApiCallLoweringReducer<
                                            VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                        >,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                >(
                                    this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                                )
                        );
                        let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64));
                        let v64 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32));
                        goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(v64), ConstOrV::<Word64, usize>::from_v(input_w64)), BranchHint::None), outside_smi_range);
                        Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                        let is_bound_1016 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), outside_smi_range, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_1016 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64)))));
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBoolV<V<Number>>, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v(result)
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::new(Smi::MAX_VALUE as usize)), BranchHint::None), done, &TupleV::<V<Number>>::from_value_2::<_, Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64)))));
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBoolV<V<Number>>, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v(result)
                    }
                } else {
                    // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    rt::object!(
                        Label<LabelBase<false, Number>>,
                        done = Label::<LabelBase<false, Number>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase_2<false>>,
                        outside_smi_range = Label::<LabelBase_2<false>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64));
                    goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), outside_smi_range);
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                            goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::new(0)), BranchHint::None), outside_smi_range);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                    }
                    Self::tag_smi_or_overflow(this, v32, outside_smi_range, done);
                    let is_bound_1062 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            _,
                            TupleBool,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            outside_smi_range,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                    if is_bound_1062 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            _,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this, input_f64
                            )),
                        );
                    }
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            _,
                            TupleBoolV<V<Number>>,
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<JSPrimitive>::from_v(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(V::cast(input)))
                } else {
                    V::<Float64>::cast(input)
                };
                V::<JSPrimitive>::from_v(Self::allocate_heap_number::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, f64_input))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::Float64());
                let input_f64 = V::<Float64>::cast(input);
                // DCHECK_EQ(input_interpretation, any_of(ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrHole,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefined,
                //     ConvertUntaggedToJSPrimitiveOp::InputInterpretation:: DoubleOrUndefinedOrHole));
                rt::object!(
                    LabelHeapNumber,
                    done = LabelHeapNumber::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    allocate_heap_number = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is_nan(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input_f64,
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) {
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
                            high_word = OptionalV::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64)));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(high_word.value()), ConstOrV::new(HOLE_NAN_UPPER32)), BranchHint::None), done, &TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                        }
                        if need_undefined_check {
                            if !high_word.base.has_value() {
                                high_word = OptionalV::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64)));
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(high_word.value()), ConstOrV::new(UNDEFINED_NAN_UPPER32)), BranchHint::None), done, &TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, Undefined>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    (),
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_value_2::<_, HeapNumber>(
                        Self::allocate_heap_number::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input_f64),
                    ),
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<Union<HeapNumber, Undefined>>>,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v(result)
            }
            // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
            // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => V::<JSPrimitive>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(V::cast(input)),
                ),
            ),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                // DCHECK_EQ(input_interpretation, ConvertUntaggedToJSPrimitiveOp::InputInterpretation::Signed);
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(V::cast(input), BranchHint::None),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_value_2::<_, True>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_true(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_value_2::<_, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_false(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<Boolean>>,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                // DCHECK_EQ(input_rep, RegisterRepresentation::word32());
                let input_w32 = V::<Word32>::cast(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => V::<JSPrimitive>::from_v(Self::string_from_single_char_code(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32), ConstOrV::new(0xFFFF)))),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => V::<JSPrimitive>::from_v(Self::string_from_single_code_point(this, input_w32, UnicodeEncoding::UTF32)),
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
            let input_w32 = V::<Word32>::cast(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let test =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_add_check_overflow_2::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(input_w32),
                        ConstOrV::<Word32, u32>::from_v(input_w32),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        test,
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word32_to_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), test)))
            } else {
                // DCHECK_EQ(input_interpretation, ConvertWordToSmiOrDeoptOp::InputInterpretation::Unsigned);
                let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32), ConstOrV::new(Smi::MAX_VALUE as u32));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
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
                    feedback,
                );
                V::<JSPrimitive>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)))
            }
        } else {
            // DCHECK_EQ(input_rep, RegisterRepresentation::word64());
            let input_w64 = V::<Word64>::cast(input);
            if matches!(input_interpretation, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed) {
                let i32_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64));
                let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(i32_))), ConstOrV::<Word64, usize>::from_v(input_w64));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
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
                    feedback,
                );
                let test =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_add_check_overflow_2::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(i32_),
                        ConstOrV::<Word32, u32>::from_v(i32_),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        test,
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<JSPrimitive>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word32_to_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), test)))
            } else {
                // DCHECK_EQ(input_interpretation, ConvertWordToSmiOrDeoptOp::InputInterpretation::Unsigned);
                let check =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(input_w64),
                        ConstOrV::new(Smi::MAX_VALUE as usize),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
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
                    feedback,
                );
                V::<JSPrimitive>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64)))))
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
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32 => if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) { V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object))) } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                rt::object!(Label<LabelBase<false, Word32>>, done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_or_oddball_value());
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            } else {
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kPlainPrimitive);
                rt::object!(Label<LabelBase<false, Word32>>, done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))));
                let number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_plain_primitive_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(number)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(number))));
                let f64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(number));
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_)));
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64 => if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) { V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object))))) } else {
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kNumberOrOddball);
                rt::object!(Label<LabelBase<false, Word64>>, done = Label::<LabelBase<false, Word64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_or_oddball_value());
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32 => {
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball);
                rt::object!(Label<LabelBase<false, Word32>>, done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_or_oddball_value());
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_uint32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kBoolean);
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit => V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_true(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))))),
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64 => if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) { V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object))))) } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                rt::object!(Label<LabelBase<false, Float64>>, done = Label::<LabelBase<false, Float64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_or_oddball_value());
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                rt::scoped!(ScopedVar<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut result.base, ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut result.base, ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::from_bits(HOLE_NAN_INT64))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                Var::to_v_2::<Untagged, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const result.base)
            } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole) {
                rt::object!(Label<LabelBase<false, Float64>>, done = Label::<LabelBase<false, Float64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)))));
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(object), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_the_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::the_hole_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::from_bits(HOLE_NAN_INT64)));
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_value());
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value));
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            } else {
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp:: InputAssumptions::kPlainPrimitive);
                rt::object!(Label<LabelBase<false, Float64>>, done = Label::<LabelBase<false, Float64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)))));
                let number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_plain_primitive_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(number)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(number)))));
                let f64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(number));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(f64_));
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64 => {
    // DCHECK_EQ(input_assumptions, ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball);
                rt::object!(Label<LabelBase<false, Float64>>, done = Label::<LabelBase<false, Float64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(V::<HeapObject>::cast(object)), SharedFlag::new(false));
                        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::undefined_nan()));
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, UnreachableOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Float64, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_heap_number_or_oddball_value());
                        let silenced_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                let mut result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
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
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), frame_state, DeoptimizeReason::NotASmi, feedback);
                    V::<Untagged>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object)))
                } else {
                    // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) {
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, SharedFlag::new(false));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                        let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_int32_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                    V::<Untagged>::from_v(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, SharedFlag::new(false));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                        let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_additive_safe_integer_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64 => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, SharedFlag::new(false));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                        let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_int64_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64 => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp::JSPrimitiveKind::kNumber);
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        let untagged = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(untagged), ConstOrV::new(0)), frame_state, DeoptimizeReason::LostPrecision, feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(untagged))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, SharedFlag::new(false));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                        let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_uint64_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // In the Smi case, just convert to int32 and then float64.
                // Otherwise, check heap numberness and load the number.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            _,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            List1MachineLoweringReducer,
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                Self::convert_heap_object_to_float64_or_deopt(
                                    this,
                                    object,
                                    frame_state,
                                    from_kind,
                                    feedback,
                                    OptionalV::nullopt(),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            // TODO(nicohartmann): Consider merging this into
            // convert_heap_object_to_float64_or_deopt.
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::HoleyFloat64 => {
                // DCHECK(from_kind == ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::kNumberOrUndefined || from_kind
                //     == ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::kNumberOrOddball);
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(V::<HeapObject>::cast(object)), SharedFlag::new(false));
                        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::undefined_nan()));
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, UnreachableOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        if matches!(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined)
                        {
                            from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                        }
                        let value = Self::convert_heap_object_to_float64_or_deopt(
                            this,
                            object,
                            frame_state,
                            from_kind,
                            feedback,
                            OptionalV::from_v(map),
                        );
                        let silenced_value =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value),
                            );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            _,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            List1MachineLoweringReducer,
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value),
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex => {
                // DCHECK_EQ(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOp:: JSPrimitiveKind::NumberOrString);
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        // In the Smi case, just convert to intptr_t.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, SharedFlag::new(false));
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), &raw mut state) {
                                let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                                // Perform Turbofan's "CheckedFloat64ToIndex"
                                let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(heap_number_value));
                                // The TruncateKind above means there will be a precision loss
                                // in case INT64_MAX input is passed, but that precision loss
                                // would not be detected and would not lead to a deoptimization
                                // from the first check. But in this case, we'll deopt anyway
                                // because of the following checks.
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_))), ConstOrV::<Float64, f64>::from_v(heap_number_value)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::new(MAX_SAFE_INTEGER_UINT64)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(MAX_SAFE_INTEGER_UINT64.wrapping_neg()), ConstOrV::<Word64, usize>::from_v(i64_)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(i64_));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                let is_string_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), is_string_map, frame_state, DeoptimizeReason::NotAString, feedback);
                                // TODO(nicohartmann@): We might introduce a Turboshaft way for
                                // constructing call descriptors.
                                let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), 1, 1);
                                SignatureBuilder::add_return(&raw mut builder, MachineType::Int32());
                                SignatureBuilder::add_param(&raw mut builder, MachineType::TaggedPointer());
                                let desc = Linkage::get_simplified_c_descriptor(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), SignatureBuilder::get(&raw const builder), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow));
                                let ts_desc = TSCallDescriptor::create(desc, CanThrow::new(false), LazyDeoptOnThrow::new(false), AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), ptr::null());
                                let callee = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::string_to_array_index_function());
                                // NOTE: String::to_array_index() currently returns int32_t.
                                let index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(V::cast(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call::<AnyOrNone>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(callee), initializer_list::of(&[object.base]), ts_desc, OpEffects::new().can_call_anything()))));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(index), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(index));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Untagged>::from_v(result)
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
                    rt::scoped!(ScopedVar<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, tagged = ScopedVar::<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                            Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut tagged.base, V::<Object>::from_v(object));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                            Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut tagged.base, V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_zero_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const tagged.base))));
                }
                // DCHECK_EQ(input_assumptions, any_of(TruncateJSPrimitiveToUntaggedOp::InputAssumptions:: kNumberOrOddball,
                //     TruncateJSPrimitiveToUntaggedOp::InputAssumptions:: NumberOrOddballOrHole));
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v(object),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) {
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast(object)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        if matches!(
                            input_assumptions,
                            TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole
                        ) {
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_the_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::True), &raw mut state) {
                                    // Hole -> undefined -> NaN -> truncates to zero.
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0));
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                        }
                        let number_value =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_v(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(number_value)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Word>::from_v(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                // DCHECK_EQ(input_assumptions, TruncateJSPrimitiveToUntaggedOp::InputAssumptions::kBigInt);
                // DCHECK(Is64());
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(object),
                    &AccessBuilder::for_bigint_bitfield(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        let lsd = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field_graph_visitor(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_bigint_least_significant_digit64());
                        let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(<BitField<bool, 0, 1>>::MASK_BOOL));
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(sign), ConstOrV::<Word32, u32>::new(1)), BranchHint::None), &raw mut state) {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::new(0), ConstOrV::<Word64, usize>::from_v(lsd))));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            _,
                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                            TupleV<V<Word64>>,
                            TupleConstOrV<ConstOrV<Word64, usize>>,
                            (),
                            List1MachineLoweringReducer,
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(lsd),
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Word>::from_v(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object) {
                    // Perform Smi check.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(object)), BranchHint::False), &raw mut state) {
                            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(object), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0))))), ConstOrV::<Word32, u32>::new(0)));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    // Otherwise fall through into HeapObject case.
                    // DCHECK_EQ(input_assumptions, TruncateJSPrimitiveToUntaggedOp::InputAssumptions::kHeapObject);
                }
                // Check if {object} is a falsey root or the true value.
                // Undefined is the first root, so it's the smallest possible pointer
                // value, which means we don't have to subtract it for the range check.
                let object_as_word32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object))));
                let true_as_word32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), crate::static_roots::TrueValue);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(object_as_word32), ConstOrV::<Word32, u32>::from_v(true_as_word32)), BranchHint::None), done, 0);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(object_as_word32), ConstOrV::<Word32, u32>::from_v(true_as_word32)), BranchHint::None), done, 1);
                // Load the map of {object}.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), SharedFlag::new(false));
                if !Self::depend_on_no_undetectable_objects_protector(this) {
                    // Check if the {object} is undetectable and immediately return false.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(map),
                        &AccessBuilder::for_map_bit_field(),
                    );
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32)), BranchHint::None), done, 0);
                }
                // Check if {object} is a HeapNumber.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) {
                        // For HeapNumber {object}, just check that its value is not 0.0, -0.0
                        // or NaN.
                        let number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object));
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_abs_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(number_value)))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                // Check if {object} is a BigInt.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::bigint_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) {
                        let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Word32, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(object), &AccessBuilder::for_bigint_bitfield());
                        goto_2!(this, done, Self::is_non_zero::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::<Word32, u32>::new(BIT_FIELD_MASK_8))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                // All other values that reach here are true.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                V::<Word>::from_v(result)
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // In the Smi case, just convert to int32.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            _,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v(input),
                ),
                BranchHint::True,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Smi>::cast(input),
                ),
            ),
        );
        // Otherwise, check that it's a heap number or oddball and truncate the
        // value to int32.
        let number_value = Self::convert_heap_object_to_float64_or_deopt(
            this,
            V::from_v(input),
            frame_state,
            input_requirement,
            feedback,
            OptionalV::nullopt(),
        );
        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(number_value)));
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        V::from_v(result)
    }

    pub unsafe fn js_any_is_not_primitive_heap_object_by_pointer(
        this: *mut Self,
        value: V<Object>,
        value_map: V<Map>,
    ) -> V<Word32> {
        Self::js_any_is_not_primitive_heap_object::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, value, value_map)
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
            ConvertReceiverMode::NullOrUndefined => V::<Object>::from_v(global_proxy),
            ConvertReceiverMode::NotNullOrUndefined | ConvertReceiverMode::Any => {
                rt::object!(
                    Label<LabelBase<false, Object>>,
                    done = Label::<LabelBase<false, Object>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check if {value} is already a JSReceiver (or null/undefined).
                rt::object!(
                    Label<LabelBase_2<false>>,
                    convert_to_object = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v(value)
                        ),
                        BranchHint::False
                    ),
                    convert_to_object
                );
                goto_if_not_3!(
                    this,
                    ConditionWithHint::new(
                        Self::js_any_is_not_primitive_heap_object_by_pointer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v(value),
                            V::<Map>::invalid()
                        ),
                        BranchHint::True
                    ),
                    convert_to_object
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, JSPrimitive>(value),
                );
                // Wrap the primitive {value} into a JSPrimitiveWrapper.
                let is_bound_1918 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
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
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(value), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), done, &TupleV::<V<Object>>::from_value_2::<_, JSGlobalProxy>(global_proxy));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(value), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_null(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::null_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), done, &TupleV::<V<Object>>::from_value_2::<_, JSGlobalProxy>(global_proxy));
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_value_2::<_, JSReceiver>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer_context(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), native_context, &ToObjectArguments { input: V::from_v(value) })));
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<Object>>,
                        List1MachineLoweringReducer,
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
        rt::scoped!(ScopedVar<Map, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, map = ScopedVar::<Map, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
        // Determine the instance types of {first} and {second}.
        let first_encoding =
            Self::get_string_encoding::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, first);
        let second_encoding =
            Self::get_string_encoding::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, second);
        // Determine the proper map for the resulting ConsString.
        // If either of {first} or {second} is a 2-byte string, then we create a
        // 2-byte string. If both {first} and {second} are one-byte strings, we
        // create a new 1-byte string.
        if matches!(first_encoding, MachineLoweringReducerStringEncoding::TwoByte)
            || matches!(second_encoding, MachineLoweringReducerStringEncoding::TwoByte)
        {
            Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut map.base, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::cons_two_byte_string_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)));
        } else if matches!(first_encoding, MachineLoweringReducerStringEncoding::OneByte)
            && matches!(second_encoding, MachineLoweringReducerStringEncoding::OneByte)
        {
            Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut map.base, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::cons_one_byte_string_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)));
        } else {
            let all_ones_mask: i32 = -1;
            let first_type: V<Word32> = if matches!(first_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let first_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(first), SharedFlag::new(false));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    first_map,
                )
            } else {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), all_ones_mask)
            };
            let second_type: V<Word32> = if matches!(second_encoding, MachineLoweringReducerStringEncoding::Unknown) {
                let second_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(second), SharedFlag::new(false));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    second_map,
                )
            } else {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), all_ones_mask)
            };
            let instance_type = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(first_type), ConstOrV::<Word32, u32>::from_v(second_type));
            let encoding = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(STRING_ENCODING_MASK));
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(encoding), ConstOrV::<Word32, u32>::new(kTwoByteStringTag)), BranchHint::None), &raw mut state) {
                    Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut map.base, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::cons_two_byte_string_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                ) {
                    Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut map.base, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::cons_one_byte_string_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        }
        // Allocate the resulting ConsString.
        let mut string = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            ConsString,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    size_of::<ConsString>() as isize,
                ),
            ),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const map.base),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut string, &AccessBuilder::for_name_raw_hash_field(), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Name::EMPTY_HASH_FIELD)));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_string_length(),
            V::from_v(length),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_cons_string_first(),
            V::from_v(first),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &AccessBuilder::for_cons_string_second(),
            V::from_v(second),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length), ConstOrV::new(0)), BranchHint::None), done, &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_value_2::<_, FixedArray>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_fixed_array(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::empty_fixed_array((*this).factory as *mut FactoryBase<Factory>))));
        // Compute the effective size of the backing store.
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let size_log2: isize;
        let array_map: Handle<Map>;
        let access: ElementAccess;
        let the_hole_value: V<Any>;
        match kind {
            NewArrayOpKind::Double => {
                size_log2 = DOUBLE_SIZE_LOG2 as isize;
                array_map =
                    FactoryBase::fixed_double_array_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>);
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedDoubleArray::offset_of_data_start(),
                    Type::number_or_hole(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::from_bits(HOLE_NAN_INT64)));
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
                the_hole_value = V::<Any>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_the_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::the_hole_value((*this).factory as *mut FactoryBase<Factory>)));
            }
        }
        let size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(length),
                    ConstOrV::new(size_log2 as u32),
                ),
            ),
            ConstOrV::new(access.header_size as usize),
        );
        // Allocate the result and initialize the header.
        let mut uninitialized_array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            Union<FixedArray, FixedDoubleArray>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(size),
            allocation_type,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array_map)));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array, &AccessBuilder::for_fixed_array_length(), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length))));
        rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct(
                            t.p(),
                            ReduceNewArrayClosure::<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
            if *run_loop_2071 {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut uninitialized_array,
                    &raw const access,
                    Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                        index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ),
                    the_hole_value,
                );
                // Advance the {index}.
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
            }
        }
        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_fixed_array(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array), *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Union<FixedArray, FixedDoubleArray>>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_double_array_min_max(
        this: *mut Self,
        array: V<JSArray>,
        kind: DoubleArrayMinMaxOpKind,
    ) -> V<Number> {
        // DCHECK(kind == DoubleArrayMinMaxOp::Kind::Min || kind == DoubleArrayMinMaxOp::Kind::Max);
        let is_max = matches!(kind, DoubleArrayMinMaxOpKind::Max);
        // Iterate the elements and find the result.
        let mut array_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Smi, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(array), &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_DOUBLE_ELEMENTS)))));
        let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Object,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(array),
            &AccessBuilder::for_js_object_elements(),
        );
        rt::object!(ScopedVar<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Float64, f64>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Float64, f64>::new(if is_max { -f64::INFINITY } else { f64::INFINITY })));
        rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct(
                            t.p(),
                            ReduceDoubleArrayMinMaxClosure::<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
            if *run_loop_2101 {
                let element =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<
                        Float64,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        elements,
                        &AccessBuilder::for_fixed_double_array_element(),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Float64, f64>::from_v(if is_max {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_max::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    } else {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_min::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    }),
                );
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_float64_to_number(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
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
        let index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(field_index));
        rt::object!(
            Label<LabelBase_2<false>>,
            double_field = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if field is a mutable double field.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(index))), ConstOrV::<Word32, u32>::new(1))), ConstOrV::<Word32, u32>::new(1)), BranchHint::False), double_field);
        // The field is a proper Tagged field on {object}. The {index} is
        // shifted to the left by one in the code below.

        // Check if field is in-object or out-of-object.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(index),
                        ConstOrV::<Word64, usize>::new(0),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                // The field is located in the properties backing store of {object}.
                // The {index} is equal to the negated out of property index plus 1.
                let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                );
                let out_of_object_index =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::new(0),
                        ConstOrV::<Word64, usize>::from_v(index),
                    );
                let result = V::<Object>::from_op_index(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        properties.base,
                        OptionalOpIndex::from_op_index(out_of_object_index.base),
                        LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                        MemoryRepresentation::any_tagged(),
                        FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                        (TAGGED_SIZE_LOG2 - 1) as u8,
                    ),
                );
                goto_2!(this, done, result, *const TupleV<V<Object>>, TupleV<V<Object>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                // This field is located in the {object} itself.
                let result = V::<Object>::from_op_index(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object.base,
                        OptionalOpIndex::from_op_index(index.base),
                        LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                        MemoryRepresentation::any_tagged(),
                        JSObject::HEADER_SIZE,
                        (TAGGED_SIZE_LOG2 - 1) as u8,
                    ),
                );
                goto_2!(this, done, result, *const TupleV<V<Object>>, TupleV<V<Object>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let is_bound_2162 =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), double_field, SourceLocation::current_if_debug()
            )
            .parts()
            .0;
        if is_bound_2162 {
            // If field is a Double field, either unboxed in the object on 64 bit
            // architectures, or a mutable HeapNumber.
            let double_index =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(index),
                    ConstOrV::new(1),
                );
            rt::object!(
                Label<LabelBase<false, Object>>,
                loaded_field = Label::<LabelBase<false, Object>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // Check if field is in-object or out-of-object.
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(double_index),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        BranchHint::None,
                    ),
                    &raw mut state,
                ) {
                    let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Object,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    );
                    let out_of_object_index =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::new(0),
                            ConstOrV::<Word64, usize>::from_v(double_index),
                        );
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            properties.base,
                            OptionalOpIndex::from_op_index(out_of_object_index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                            TAGGED_SIZE_LOG2 as u8,
                        ),
                    );
                    goto_2!(this, loaded_field, result, *const TupleV<V<Object>>, TupleV<V<Object>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                ) {
                    // The field is located in the {object} itself.
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object.base,
                            OptionalOpIndex::from_op_index(double_index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            JSObject::HEADER_SIZE,
                            TAGGED_SIZE_LOG2 as u8,
                        ),
                    );
                    goto_2!(this, loaded_field, result, *const TupleV<V<Object>>, TupleV<V<Object>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            let (is_bound_2190, field) =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    _,
                    TupleBoolV<V<Object>>,
                    List1MachineLoweringReducer,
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
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            field,
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::from_value(field),
                );
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), field, SharedFlag::new(false));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, &TupleV::from_value(field));
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(field));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    TupleV<V<Object>>,
                    (),
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Object>>::from_value_2::<_, HeapNumber>(Self::allocate_heap_number::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, value)),
                );
            }
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            HeapObject,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(object),
            &AccessBuilder::for_js_object_properties_or_hash(),
        );
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
            .wrapping_add(index.as_int().wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE));
        let max_index =
            entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
        let length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(properties),
            &AccessBuilder::for_fixed_array_length(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(max_index as u32), ConstOrV::<Word32, u32>::from_v(length)), BranchHint::True), &raw mut state) {
                let key_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
                let key = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(properties), key_offset);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(key), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_name(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)))), BranchHint::True), &raw mut state) {
                        let details_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX));
                        let details = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Smi>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(properties), details_offset);
                        let details_int = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), details);
                        let kind = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(details_int), ConstOrV::new(<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND));
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(kind), ConstOrV::<Word32, u32>::new(<BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data))), BranchHint::True), &raw mut state) {
                                let value_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX));
                                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(properties), value_offset);
                                goto_2!(this, done, value, *const TupleV<V<Object>>, TupleV<V<Object>>);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let fallback_result: V<JSAny> = if is_super {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<LoadSuperIC, _, JSAny, { LoadSuperIC::FUNCTION }, { LoadSuperIC::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &LoadSuperICArguments { receiver, lookup_start_object: V::from_v(object), name: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_name(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)), slot: V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_index_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FeedbackSource::index(feedback))), vector: V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<_, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*feedback).vector)) }, lazy_deopt_on_throw)
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinLoadIC, _, JSAny, { BuiltinLoadIC::FUNCTION }, { BuiltinLoadIC::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &LoadICArguments { object: V::from_v(object), name: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_name(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)), slot: V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_index_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FeedbackSource::index(feedback))), vector: V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<_, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*feedback).vector)) }, lazy_deopt_on_throw)
        };
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_value_2::<_, JSAny>(fallback_result),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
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
                // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_add_check_overflow::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), left, right, rep);
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_tuple::<0, _, _, Word>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                    rep.base,
                )
            }
            WordBinopDeoptOnOverflowOpKind::SignedSub => {
                // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_sub_check_overflow::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), left, right, rep);
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_tuple::<0, _, _, Word>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                    rep.base,
                )
            }
            WordBinopDeoptOnOverflowOpKind::SignedMul => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast(left);
                    let right_w32 = V::<Word32>::cast(right);
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_mul_check_overflow_word32::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32));
                    let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        1,
                        _,
                        32,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32))), ConstOrV::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                    }
                    V::<Word>::from_v(value)
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK_EQ(mode, CheckForMinusZeroMode::DontCheckForMinusZero);
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_mul_check_overflow(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(V::cast(left)),
                            ConstOrV::<Word64, usize>::from_v(V::cast(right)),
                        );
                    let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        1,
                        _,
                        32,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    V::<Word>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        0,
                        _,
                        64,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result
                    ))
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedDiv => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast(left);
                    let right_w32 = V::<Word32>::cast(right);
                    // Check if the {rhs} is a known power of two.
                    let mut divisor: i32 = 0;
                    if (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                        (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                            as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                    ))
                    .match_power_of_two_word32_constant(V::from_v(right_w32), &raw mut divisor)
                    {
                        // Since we know that {rhs} is a power of two, we can perform a fast
                        // check to see if the relevant least significant bits of the {lhs}
                        // are all zero, and if so we know that we can perform a division
                        // safely (and fast by doing an arithmetic - aka sign preserving -
                        // right shift on {lhs}).
                        let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::new(divisor.wrapping_sub(1) as u32))), ConstOrV::new(0));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                        V::<Word>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_arithmetic_shift_out_zeros(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::new(which_power_of_two_i32(divisor) as u32)))
                    } else {
                        rt::object!(
                            Label<LabelBase<false, Word32>>,
                            done = Label::<LabelBase<false, Word32>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        // Check if {rhs} is positive (and not zero).
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0), ConstOrV::<Word32, u32>::from_v(right_w32)), BranchHint::None), &raw mut state) {
                            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_div_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32)));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                            // Check if {rhs} is zero.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                            // Check if {lhs} is zero, as that would produce minus zero.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                            // Check if {lhs} is MIN_INT and {rhs} is -1, in which case we'd
                            // have to return -kMinInt, which is not representable as Word32.
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(MIN_INT as u32)), BranchHint::False), &raw mut state) {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(u32::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_div_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32)));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        let lossless = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value), ConstOrV::<Word32, u32>::from_v(right_w32))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), lossless, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                        V::<Word>::from_v(value)
                    }
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK(Is64());
                    let left_w64 = V::<Word64>::cast(left);
                    let right_w64 = V::<Word64>::cast(right);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                    // Check if {lhs} is kMinInt64 and {rhs} is -1, in which case we'd
                    // have to return -kMinInt64, which is not representable as Word64.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(left_w64), ConstOrV::<Word64, usize>::new(isize::MIN as usize)), BranchHint::False), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    V::<Word>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_div(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(left_w64),
                        ConstOrV::<Word64, usize>::from_v(right_w64),
                    ))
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
                        Label<LabelBase<false, Word32>>,
                        rhs_checked = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if {rhs} is not strictly positive.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                        // Negate {rhs}, might still produce a negative result in case of
                        // -2^31, but that is handled safely below.
                        let temp = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(0), ConstOrV::<Word32, u32>::from_v(right_w32));
                        // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), temp, frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                        goto_2!(this, rhs_checked, temp);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        goto_2!(this, rhs_checked, right_w32);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    let rhs_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), rhs_checked, SourceLocation::current_if_debug()).parts().1;
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                        // The {lhs} is a negative integer. This is very unlikely and
                        // we intentionally don't use the build_uint32_mod() here, which
                        // would try to figure out whether {rhs} is a power of two,
                        // since this is intended to be a slow-path.
                        let temp = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_mod_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(0), ConstOrV::<Word32, u32>::from_v(left_w32))), ConstOrV::<Word32, u32>::from_v(rhs_value));
                        // Check if we would have to return -0.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(temp), ConstOrV::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0), ConstOrV::<Word32, u32>::from_v(temp)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                        // The {lhs} is a non-negative integer.
                        goto_2!(this, done, Self::build_uint32_mod(this, left_w32, rhs_value));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                    V::<Word>::from_v(result)
                } else {
                    // DCHECK_EQ(rep, WordRepresentation::word64());
                    // DCHECK(Is64());
                    let left_w64 = V::<Word64>::cast(left);
                    let right_w64 = V::<Word64>::cast(right);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                    // While the mod-result cannot overflow, the underlying instruction is
                    // `idiv` and will trap when the accompanying div-result overflows.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(left_w64), ConstOrV::<Word64, usize>::new(isize::MIN as usize)), BranchHint::False), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    V::<Word>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_mod(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(left_w64),
                        ConstOrV::<Word64, usize>::from_v(right_w64),
                    ))
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedDiv => {
                // DCHECK_EQ(rep, WordRepresentation::word32());
                let left_w32 = V::<Word32>::cast(left);
                let right_w32 = V::<Word32>::cast(right);
                // Check if the {rhs} is a known power of two.
                let mut divisor: i32 = 0;
                if (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                    (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                ))
                .match_power_of_two_word32_constant(V::from_v(right_w32), &raw mut divisor)
                {
                    // Since we know that {rhs} is a power of two, we can perform a fast
                    // check to see if the relevant least significant bits of the {lhs}
                    // are all zero, and if so we know that we can perform a division
                    // safely (and fast by doing a logical - aka zero extending - right
                    // shift on {lhs}).
                    let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::new(divisor.wrapping_sub(1) as u32))), ConstOrV::new(0));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                    V::<Word>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left_w32),
                            ConstOrV::new(which_power_of_two_i32(divisor) as u32),
                        ),
                    )
                } else {
                    // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                    // Perform the actual unsigned integer division.
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_div(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                    );
                    // Check if the remainder is non-zero.
                    let lossless = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::from_v(value))));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), lossless, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                    V::<Word>::from_v(value)
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedMod => {
                // DCHECK_EQ(rep, WordRepresentation::word32());
                let left_w32 = V::<Word32>::cast(left);
                let right_w32 = V::<Word32>::cast(right);
                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                V::<Word>::from_v(Self::build_uint32_mod(this, left_w32, right_w32))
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
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(result),
                    ),
                    frame_state,
                    DeoptimizeReason::BigIntTooBig,
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast(result)
            }
            BigIntBinopOpKind::Mul | BigIntBinopOpKind::Div | BigIntBinopOpKind::Mod => {
                let result =
                    V::<Numeric>::from_op_index(Self::call_builtin_for_bigint_op::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 1 is returned to signal
                // TerminationRequested.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(result), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(1)))), BranchHint::False), &raw mut state) {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_no_arguments::<TerminateExecution, Object, { TerminateExecution::FUNCTION as i32 }, { TerminateExecution::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<TerminateExecution>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<_, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NativeContextRef::object(&JSHeapBroker::target_native_context((*this).broker)))), &NoArguments { _empty: 0 });
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, UnreachableOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig or DivisionByZero.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(result),
                    ),
                    frame_state,
                    if matches!(kind, BigIntBinopOpKind::Mul) {
                        DeoptimizeReason::BigIntTooBig
                    } else {
                        DeoptimizeReason::DivisionByZero
                    },
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast(result)
            }
            BigIntBinopOpKind::BitwiseOr => {
                V::<BigInt>::from_op_index(Self::call_builtin_for_bigint_op::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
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
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(
                this,
                builtin::BigIntEqual,
                initializer_list::of(&[left.base, right.base]),
            )),
            BigIntComparisonOpKind::LessThan => V::<Boolean>::from_op_index(Self::call_builtin_for_bigint_op::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(
                this,
                builtin::BigIntLessThan,
                initializer_list::of(&[left.base, right.base]),
            )),
            BigIntComparisonOpKind::LessThanOrEqual => V::<Boolean>::from_op_index(Self::call_builtin_for_bigint_op::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(
                this,
                builtin::BigIntLessThanOrEqual,
                initializer_list::of(&[left.base, right.base]),
            )),
        }
    }

    #[inline]
    // DCHECK_EQ(kind, BigIntUnaryOp::Kind::Negate);
    pub unsafe fn reduce_bigint_unary(this: *mut Self, input: V<BigInt>, kind: BigIntUnaryOpKind) -> V<BigInt> {
        V::from_op_index(Self::call_builtin_for_bigint_op::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, builtin::BigIntUnaryMinus, initializer_list::of(&[input.base])))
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
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let cst = (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
            ))
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_v(string));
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
                        let dynamic_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(string), SharedFlag::new(false));
                        let expected_map = MapRef::object(&raw const map);
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(dynamic_map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), expected_map))), BranchHint::None), &raw mut state) {
                                let one_byte = MapRef::is_one_byte_string_map(&raw const map);
                                goto_2!(this, done, Self::load_from_seq_string(this, V::from_v(string), pos, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), one_byte as i32)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                    }
                }
            }
            rt::object!(
                Label<LabelBase_2<false>>,
                seq_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                cons_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                sliced_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                thin_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // We need a loop here to properly deal with indirect strings
            // (SlicedString, ConsString and ThinString).
            rt::object!(
                LoopLabel_2,
                loop_ = LoopLabel_2::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, SourceLocation::current_if_debug())
            );
            rt::object!(ScopedVar<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, receiver = ScopedVar::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, V<String>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, string));
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, position = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::from_v(pos)));
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<
                _,
                _,
                _,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
            let run_loop_2644 =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<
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
            if run_loop_2644 {
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), SharedFlag::new(false));
                let map_bits = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map))));
                // Check the string map ranges in dense increasing order, to avoid
                // needing to subtract away the lower bound.
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::SEQ_STRING.second)), BranchHint::None), seq_string);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::EXTERNAL_STRING.second)), BranchHint::None), external_string);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::CONS_STRING.second)), BranchHint::None), cons_string);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::SLICED_STRING.second)), BranchHint::None), sliced_string);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::THIN_STRING.second)), BranchHint::None), thin_string);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    UnreachableOp,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                let is_bound_2698 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        seq_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2698 {
                    let is_one_byte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(STRING_MAP_ENCODING_MASK))), ConstOrV::new(ONE_BYTE_STRING_MAP_BIT));
                    goto_2!(
                        this,
                        done,
                        Self::load_from_seq_string(
                            this,
                            Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            is_one_byte
                        )
                    );
                }
                let is_bound_2712 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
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

                    let is_uncached_external_string = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first))), ConstOrV::new(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.second.wrapping_sub(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first)));
                    goto_if_2!(this, ConditionWithHint::new(is_uncached_external_string, BranchHint::False), runtime);
                    let data = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Any,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                        &AccessBuilder::for_external_string_resource_data(),
                    )
                    .base;
                    let is_two_byte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_bits), ConstOrV::new(STRING_MAP_ENCODING_MASK))), ConstOrV::new(TWO_BYTE_STRING_MAP_BIT));
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(is_two_byte, BranchHint::None), &raw mut state) {
                            let twobyte_size_log2: u8 = 1;
                            let value = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data, Var::to_optional_op_index::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), LoadOpKind::aligned(BaseTaggedness::UntaggedBase), MemoryRepresentation::uint16(), 0, twobyte_size_log2));
                            goto_2!(this, done, value);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                            let onebyte_size_log2: u8 = 0;
                            let value = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data, Var::to_optional_op_index::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), LoadOpKind::aligned(BaseTaggedness::UntaggedBase), MemoryRepresentation::uint8(), 0, onebyte_size_log2));
                            goto_2!(this, done, value);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                }
                let is_bound_2757 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        cons_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2757 {
                    let second = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        String,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                        &AccessBuilder::for_cons_string_second(),
                    );
                    goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(second), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_internalized_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::empty_string((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), runtime);
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            &AccessBuilder::for_cons_string_first(),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2768 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        sliced_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2768 {
                    let offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Smi,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                        &AccessBuilder::for_sliced_string_offset(),
                    );
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            &AccessBuilder::for_sliced_string_parent(),
                        ),
                    );
                    // Clamp accumulated offsets using 32-bit wrapping arithmetic to
                    // prevent out-of-sandbox reads under memory corruption (see
                    // b/519768343).
                    let position_32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>));
                    let new_position_32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(position_32), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), offset)));
                    Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(position as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), new_position_32)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2783 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        thin_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2783 {
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_v_2::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            &AccessBuilder::for_thin_string_actual(),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2789 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBool,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        runtime,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2789 {
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<StringCharCodeAt, _, Smi, { StringCharCodeAt::FUNCTION as i32 }, { StringCharCodeAt::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<StringCharCodeAt>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &StringCharCodeAtArguments { string: Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), index: V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>))))) }));
                    goto_2!(this, done, value);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<
                    _,
                    _,
                    _,
                    List1MachineLoweringReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
            }
            let result =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
            result
        } else {
            Self::load_surrogate_pair_at(this, string, OptionalV::new(), pos, UnicodeEncoding::UTF32)
        }
    }

    #[inline]
    pub unsafe fn reduce_string_length(this: *mut Self, string: V<String>) -> V<Word32> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold StringLength(Constant).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(string),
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
        let byte_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field_graph_visitor(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(typed_array),
            &AccessBuilder::for_js_typed_array_byte_length(),
        );
        check!(
            !is_rab_gsab_typed_array_elements_kind(elements_kind),
            c"!IsRabGsabTypedArrayElementsKind(elements_kind)"
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(byte_length),
            ConstOrV::new(elements_kind_to_shift_size(elements_kind) as u32),
        )
    }

    #[inline]
    pub unsafe fn reduce_string_index_of(
        this: *mut Self,
        string: V<String>,
        search: V<String>,
        position: V<Smi>,
    ) -> V<Smi> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
            BuiltinStringIndexOf,
            *const StringIndexOfArguments,
            Smi,
            _,
            { BuiltinStringIndexOf::FUNCTION },
            { BuiltinStringIndexOf::CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &StringIndexOfArguments { s: string, search_string: search, start: position },
        )
    }

    #[inline]
    pub unsafe fn reduce_string_from_code_point_at(this: *mut Self, string: V<String>, index: V<Word64>) -> V<String> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
            StringFromCodePointAt,
            *const StringFromCodePointAtArguments,
            String,
            _,
            { StringFromCodePointAt::FUNCTION },
            { StringFromCodePointAt::CAN_TRIGGER_LAZY_DEOPT },
        >(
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
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<
                StringToLowerCaseIntl,
                _,
                String,
                { StringToLowerCaseIntl::FUNCTION },
                { StringToLowerCaseIntl::CAN_TRIGGER_LAZY_DEOPT },
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::from_v(frame_state),
                context,
                &StringToLowerCaseIntlArguments { string },
                lazy_deopt_on_throw,
            )
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_lazy_frame_state_2::<
                StringToUpperCaseIntl,
                _,
                String,
                { StringToUpperCaseIntl::FUNCTION as i32 },
                { StringToUpperCaseIntl::CAN_TRIGGER_LAZY_DEOPT },
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::from_v(frame_state),
                context,
                &StringToUpperCaseIntlArguments { string },
                lazy_deopt_on_throw,
            )
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn create_substring(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            right_type = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            single_char = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            slow = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(string),
                SharedFlag::new(false),
            );
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map,
            );
        // Fast path for INTERNALIZED_ONE_BYTE_STRING_TYPE /
        // SEQ_ONE_BYTE_STRING_TYPE and length < Substring::MIN_LENGTH.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as u32)), BranchHint::None), right_type);
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::SEQ_ONE_BYTE_STRING_TYPE as u32)), BranchHint::None), right_type);
        goto_3!(this, slow);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), right_type, SourceLocation::current_if_debug()).parts();
        {
            let length =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(end),
                    ConstOrV::<Word32, u32>::from_v(start),
                );
            let mut length_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(length));
            goto_if_not_3!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(length_ptr),
                        ConstOrV::new(SlicedString::MIN_LENGTH as usize)
                    ),
                    BranchHint::None
                ),
                slow
            );
            goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length_ptr), ConstOrV::new(1)), BranchHint::None), single_char);
            // Calculate the allocation size: Header + Length * 1 (ONE_BYTE_SIZE),
            // aligned to OBJECT_ALIGNMENT.
            let mut size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ObjectTraitsSeqOneByteString::HEADER_SIZE as isize,
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(length_ptr),
            );
            // Align: (size + OBJECT_ALIGNMENT_MASK) & ~OBJECT_ALIGNMENT_MASK
            size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(size),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                OBJECT_ALIGNMENT - 1,
                            ),
                        ),
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        !(OBJECT_ALIGNMENT - 1),
                    ),
                ),
            );
            let mut new_string = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
                SeqOneByteString,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_object(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_string,
                &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::seq_one_byte_string_map_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string, &AccessBuilderTS::for_name_raw_hash_field(), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Name::EMPTY_HASH_FIELD)));
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_string,
                &AccessBuilderTS::for_string_length(),
                ConstOrV::<Word32, u32>::from_v(length),
            );
            let access = AccessBuilderTS::for_seq_one_byte_string_character();
            let start_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start));
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
            // TODO(marja): Loop 4 bytes at once.
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<V<Word32>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<V<Word32>>::construct(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                > {
                                    this_: this,
                                    index,
                                    length_ptr: &raw mut length_ptr,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_2904 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                if *run_loop_2904 {
                    let char_code = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<Word32, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), string, &AccessBuilder::for_seq_one_byte_string_character(), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(start_ptr)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut new_string,
                        &raw const access,
                        Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                        char_code,
                    );
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    index
                                        as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
            // Padding must be zeroed.
            let mut payload_size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        access.header_size as isize,
                    ),
                ),
            );
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<V<Word32>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<V<Word32>>::construct(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure_2::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                > {
                                    this_: this,
                                    index,
                                    payload_size: &raw mut payload_size,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_2915 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                if *run_loop_2915 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string, &raw const access, Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 0));
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    index
                                        as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<String>>::from_value_2::<_, SeqOneByteString>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_seq_one_byte_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string)));
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), single_char, SourceLocation::current_if_debug()).parts();
        let start_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start));
        let char_code =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<
                Word32,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                string,
                &AccessBuilder::for_seq_one_byte_string_character(),
                start_ptr,
            );
        goto_2!(
            this,
            done,
            Self::string_from_single_char_code(this, char_code),
            *const TupleV<V<String>>,
            TupleV<V<String>>
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), slow, SourceLocation::current_if_debug()).parts();
        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer_string_substring_arguments(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &StringSubstringArguments { string, from: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start)), to: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end)) }), *const TupleV<V<String>>, TupleV<V<String>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_string_substring(
        this: *mut Self,
        string: V<String>,
        start: V<Word32>,
        end: V<Word32>,
    ) -> V<String> {
        let s = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start));
        let e = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end));
        // TODO(marja): This can be replaced with create_substring too, but we need
        // bounds checking outside.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
            BuiltinStringSubstring,
            *const StringSubstringArguments,
            String,
            _,
            { BuiltinStringSubstring::FUNCTION },
            { BuiltinStringSubstring::CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &StringSubstringArguments { string, from: s, to: e }
        )
    }

    #[inline]
    pub unsafe fn reduce_string_slice(
        this: *mut Self,
        string: V<String>,
        start: V<Word32>,
        end: V<Word32>,
    ) -> V<String> {
        let length =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::string_length_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                string,
            );
        // Avoid negating `start` and `end`, so that INT32_MIN is handled correctly.

        rt::scoped!(ScopedVar<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, relative_start = ScopedVar::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_start.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(length), ConstOrV::<Word32, u32>::from_v(start))));
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_start.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base), ConstOrV::new(0))), ConstOrV::new(0), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_start.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start), ConstOrV::<Word32, u32>::from_v(length))), ConstOrV::<Word32, u32>::from_v(start), ConstOrV::<Word32, u32>::from_v(length))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        rt::scoped!(ScopedVar<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, relative_end = ScopedVar::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_end.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(length), ConstOrV::<Word32, u32>::from_v(end))));
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_end.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base), ConstOrV::new(0))), ConstOrV::new(0), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut relative_end.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end), ConstOrV::<Word32, u32>::from_v(length))), ConstOrV::<Word32, u32>::from_v(end), ConstOrV::<Word32, u32>::from_v(length))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        // substring() and slice() handle end < start differently; return empty here
        // if end <= start.
        rt::scoped!(ScopedVar<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<u32, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base), Var::to_const_or_v::<u32, WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base)), BranchHint::None), &raw mut state) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(&raw mut result.base, V::<String>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_internalized_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::empty_string((*this).factory as *mut FactoryBase<Factory>))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    &raw mut result.base,
                    Self::create_substring(
                        this,
                        string,
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base),
                    ),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const result.base)
    }

    #[inline]
    pub unsafe fn reduce_string_concat(
        this: *mut Self,
        length: V<Smi>,
        left: V<String>,
        right: V<String>,
    ) -> V<String> {
        // TODO(nicohartmann@): Port StringBuilder once it is stable.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<
            StringAddNoMapCheck,
            _,
            String,
            { StringAddNoMapCheck::FUNCTION },
            { StringAddNoMapCheck::CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<
                AssemblerData,
                _,
                _,
            >(
                Self::asm(this)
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
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(left), V::from_v(right)), BranchHint::None), done, &TupleV::<V<Boolean>>::from_value_2::<_, True>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_true(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                Self::generate_string_equal_builtin_call(this, left, right, done);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        _,
                        TupleBoolV<V<Boolean>>,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                result
            }
            StringComparisonOpKind::LessThan => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    BuiltinStringComparison<{ builtin::StringLessThan }>,
                    *const StringComparisonArguments<{ builtin::StringLessThan }>,
                    Boolean,
                    StringComparisonArguments<{ builtin::StringLessThan }>,
                    { BuiltinStringComparison::<{ builtin::StringLessThan }>::FUNCTION_STRING_LESS_THAN },
                    { STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &StringComparisonArguments::<{ builtin::StringLessThan }> { left, right },
                )
            }
            StringComparisonOpKind::LessThanOrEqual => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    BuiltinStringComparison<{ builtin::StringLessThanOrEqual }>,
                    *const StringComparisonArguments<{ builtin::StringLessThanOrEqual }>,
                    Boolean,
                    StringComparisonArguments<{ builtin::StringLessThanOrEqual }>,
                    {
                        BuiltinStringComparison::<{ builtin::StringLessThanOrEqual }>::FUNCTION_STRING_LESS_THAN_OR_EQUAL
                    },
                    { STRING_COMPARISON_CAN_TRIGGER_LAZY_DEOPT },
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(left), V::from_v(right)), BranchHint::None), done, &TupleV::<V<Boolean>>::from_value_2::<_, True>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_true(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
        // This code is only used for strict equality. If either left or right
        // is not a string, then they must be non-equal (they cannot be the
        // same oddball, since that was checked above).

        let left_map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(left),
                SharedFlag::new(false),
            );
        let left_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                left_map,
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_instance_type), ConstOrV::new(instance_types::ODDBALL_TYPE as u32)), BranchHint::None), done, &TupleV::<V<Boolean>>::from_value_2::<_, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_false(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
        let right_map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(right),
                SharedFlag::new(false),
            );
        let right_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                right_map,
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_instance_type), ConstOrV::new(instance_types::ODDBALL_TYPE as u32)), BranchHint::None), done, &TupleV::<V<Boolean>>::from_value_2::<_, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_false(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
        Self::generate_string_equal_builtin_call(this, V::cast(left), V::cast(right), done);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Boolean>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn try_generate_short_constant_string_equal(
        this: *mut Self,
        mut left: V<String>,
        mut right: V<String>,
        done: *mut Label<LabelBase<false, Boolean>>,
    ) {
        let max_inline_length = V8_FLAGS.turboshaft_max_inline_string_equal_length.to_value();
        if max_inline_length == 0 {
            return;
        }
        let left_cst =
            Operation::try_cast_op_mask_t::<
                ConstantOp,
                { OP_MASK_T_MASK_1095216660735 },
                { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
            >(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm(this), left.base));
        let right_cst =
            Operation::try_cast_op_mask_t::<
                ConstantOp,
                { OP_MASK_T_MASK_1095216660735 },
                { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
            >(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm(this), right.base));
        if !left_cst.is_null() == !right_cst.is_null() {
            return;
        }
        let cst: *const ConstantOp = if !left_cst.is_null() { left_cst } else { right_cst };
        let other = *if !left_cst.is_null() { &raw mut right } else { &raw mut left };
        rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
        let ref_ = make_ref_handle_heap_object((*this).broker, ConstantOp::handle(cst));
        // Only InternalizedStrings are safe to read on a background thread:
        // non-internalized strings can be converted in-place to ThinStrings or
        // externalized on the main thread without holding
        // internalized_string_access.
        if !ObjectRef::is_internalized_string(&raw const ref_.base) {
            return;
        }
        let str_ = ObjectRef::as_string(&raw const ref_.base);
        if !StringRef::is_one_byte_representation(&raw const str_) {
            return;
        }
        let length = StringRef::length(&raw const str_);
        if length == 0 || length > max_inline_length {
            return;
        }
        // If {other} is not a SeqOneByteString, fall through to the StringEqual
        // builtin call in the caller.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(Self::is_seq_one_byte_string_map::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(other), SharedFlag::new(false))), BranchHint::True), &raw mut state) {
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
                    rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct_with_str(StringRef::object(&raw const str_).deref(), JSHeapBroker::local_isolate((*this).broker)));
                    let chars: ConstVector<u8> = {
                        let mut t = rt::room!(FlatContent);
                        String::get_flat_content_with_access_guard(&raw mut t, StringRef::object(&raw const str_).arrow().arrow(), &raw const no_gc, access_guard);
                        FlatContent::to_one_byte_vector(&raw mut t)
                    };
                    let mem_rep = &raw const mem_rep;
                    let load_chunk = move |offset: u32| V::<Word>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), other.base, LoadOpKind::tagged_base(), *mem_rep, header_size.wrapping_add(offset as i32)));
                    let expected_chunk = move |offset: u32| -> V<Word> {
                        let val: usize = match chunk_size {
                            1 => *chars.index(offset as usize) as usize,
                            2 => read_unaligned_value_str::<u16>(chars.index(offset as usize)) as usize,
                            4 => read_unaligned_value_str::<u32>(chars.index(offset as usize)) as usize,
                            8 => read_unaligned_value_str::<usize>(chars.index(offset as usize)),
                            _ => unreachable!(),
                        };
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_constant_2::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), val, word_rep)
                    };
                    let difference = move |offset: u32| AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_bitwise_xor(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), load_chunk(offset), expected_chunk(offset), word_rep);
                    let is_equal: V<Word32> = if length == chunk_size { AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v::<Word>(load_chunk(0)), V::from_v::<Word>(expected_chunk(0)), word_rep.base) } else {
                        // The final load overlaps the previous one when length is not a
                        // multiple of chunk_size.
                        let mut diff: V<Word> = difference(0);
                        let mut offset = chunk_size;
                        while offset.wrapping_add(chunk_size) < length {
                            diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), diff, difference(offset), word_rep);
                            offset = offset.wrapping_add(chunk_size);
                        }
                        diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), diff, difference(length.wrapping_sub(chunk_size)), word_rep);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(diff), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_constant_2::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 0, word_rep)), word_rep.base)
                    };
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(is_equal, BranchHint::None), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_value_2::<_, True>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_true(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_value_2::<_, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_false(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
    }

    #[inline]
    pub unsafe fn generate_string_equal_builtin_call(
        this: *mut Self,
        left: V<String>,
        right: V<String>,
        done: *mut Label<LabelBase<false, Boolean>>,
    ) {
        let left_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(left),
            &AccessBuilder::for_string_length(),
        );
        let right_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(right),
            &AccessBuilder::for_string_length(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length), ConstOrV::<Word32, u32>::from_v(right_length)), BranchHint::None), &raw mut state) {
                Self::try_generate_short_constant_string_equal(this, left, right, done);
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &StringEqualArguments { left, right, length: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length)) }), *const TupleV<V<Boolean>>, TupleV<V<Boolean>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_value_2::<_, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_false(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
            >(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                Self::asm(this),
                value.base,
            ));
            if c.is_null() {
                return true;
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
            let map = HeapObjectRef::map_direct_read(
                &make_ref_handle_heap_object((*this).broker, ConstantOp::handle(c)),
                (*this).broker,
            );
            !map.has_value() || MapRef::is_seq_one_byte_string_map(ArrowOperatorHelper::arrow(&mut map.arrow()))
        };
        let always_bail = !can_be_seq_one_byte(receiver) || !can_be_seq_one_byte(compare_str);
        rt::object!(
            Label<LabelBase<false, Smi>>,
            done = Label::<LabelBase<false, Smi>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            bailout = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBaseWord32>,
            weight_compare = Label::<LabelBaseWord32>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let emit_bailout = move || {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<
                StringFastLocaleCompare,
                _,
                Smi,
                { StringFastLocaleCompare::FUNCTION },
                { StringFastLocaleCompare::CAN_TRIGGER_LAZY_DEOPT },
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::from_v(frame_state),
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
            goto_if_2!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        value
                    ),
                    BranchHint::None
                ),
                bailout
            );
            goto_if_not_3!(this, ConditionWithHint::new(Self::is_seq_one_byte_string_map::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, SharedFlag::new(false))), BranchHint::None), bailout);
        };
        check_seq_1byte(receiver);
        check_seq_1byte(compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right type_error).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(receiver), V::from_v(compare_str)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(0))));
        let left = V::<String>::cast(receiver);
        let right = V::<String>::cast(compare_str);
        let left_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(left),
            &AccessBuilder::for_string_length(),
        );
        let right_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(right),
            &AccessBuilder::for_string_length(),
        );
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_length), ConstOrV::<Word32, u32>::from_v(left_length))), ConstOrV::<Word32, u32>::from_v(right_length), ConstOrV::<Word32, u32>::from_v(left_length));
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH as u32), ConstOrV::<Word32, u32>::from_v(min_length)), BranchHint::None), bailout);
        let mut min_length_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(min_length));
        {
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, i = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<V<Word32>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<V<Word32>>::construct(
                                t.p(),
                                ReduceStringLocaleCompareIntlClosure::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
                if *run_loop_3259 {
                    let lc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::from_v(left),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                    let rc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::from_v(right),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                    // If bytes differ, lookup L1 weights.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleWord32ConstOrV, TupleVV<V<Word32>>, TupleWord32ConstOrV, List1MachineLoweringReducer, List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lc), ConstOrV::<Word32, u32>::from_v(rc)), BranchHint::None), weight_compare, &TupleWord32ConstOrV::new(lc, rc));
                    // Bytes equal but >=128: contraction with the next char is possible,
                    // so bail. Sound because COLLATION_WEIGHTS_L1[i] == 0 for i >= 128
                    // (see static_assert in src/objects/intl-objects.cc).
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(127), ConstOrV::<Word32, u32>::from_v(lc)), BranchHint::None), bailout);
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        i as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length), ConstOrV::<Word32, u32>::from_v(right_length)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(0))));
        goto_3!(this, bailout);
        let (_, lc, rc) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                _,
                TupleBoolWord32,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                weight_compare,
                SourceLocation::current_if_debug(),
            )
            .parts();
        let l1_base = V::<Word64>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ConstantOp,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::intl_ascii_collation_weights_l1(),
            ),
        );
        let lw = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), l1_base.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lc)).base), LoadOpKind::raw_aligned(), MemoryRepresentation::uint8(), 0, 0));
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::new(0)), BranchHint::None), bailout);
        let rw = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), l1_base.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(rc)).base), LoadOpKind::raw_aligned(), MemoryRepresentation::uint8(), 0, 0));
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(rw), ConstOrV::new(0)), BranchHint::None), bailout);
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::<Word32, u32>::from_v(rw)), BranchHint::None), bailout);
        let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::<Word32, u32>::from_v(rw))), ConstOrV::<Word32, u32>::new(u32::MAX), ConstOrV::new(1));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            _,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(sign),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), bailout, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            _,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(emit_bailout()),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Smi>>,
            List1MachineLoweringReducer,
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
        let count = V::<Word64>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::frame_pointer::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    FrameConstantOp,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
                .base,
                StandardFrameConstants::ARG_C_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let arguments_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(count),
            ConstOrV::new(kJSArgcReceiverSlots as usize),
        );
        if matches!(kind, ArgumentsLengthOpKind::Arguments) {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(arguments_length))))
        } else {
            // DCHECK_EQ(kind, ArgumentsLengthOp::Kind::Rest);
            let rest_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(arguments_length),
                ConstOrV::new(formal_parameter_count as usize),
            );
            rt::object!(
                Label<LabelBase<false, Word64>>,
                done = Label::<LabelBase<false, Word64>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(rest_length),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        BranchHint::None,
                    ),
                    &raw mut state,
                ) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        _,
                        *const TupleConstOrV<ConstOrV<Word64, usize>>,
                        TupleV<V<Word64>>,
                        TupleConstOrV<ConstOrV<Word64, usize>>,
                        (),
                        List1MachineLoweringReducer,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                ) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        _,
                        *const TupleConstOrV<ConstOrV<Word64, usize>>,
                        TupleV<V<Word64>>,
                        TupleConstOrV<ConstOrV<Word64, usize>>,
                        (),
                        List1MachineLoweringReducer,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word64, usize>>::new(rest_length),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            let value =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    SourceLocation::current_if_debug(),
                )
                .parts()
                .1;
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(value))))
        }
    }

    #[inline]
    pub unsafe fn reduce_new_arguments_elements(
        this: *mut Self,
        arguments_count: V<Smi>,
        type_: CreateArgumentsType,
        formal_parameter_count: i32,
    ) -> V<Object> {
        let frame = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::frame_pointer::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            FrameConstantOp,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        let p_count = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            formal_parameter_count as isize,
        );
        match type_ {
            CreateArgumentsType::MappedArguments => {
                V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    NewArgumentsElements<{ builtin::NewSloppyArgumentsElements }>,
                    *const NewArgumentsElementsArguments<{ builtin::NewSloppyArgumentsElements }>,
                    FixedArray,
                    NewArgumentsElementsArguments<{ builtin::NewSloppyArgumentsElements }>,
                    {
                        NewArgumentsElements::<{ builtin::NewSloppyArgumentsElements }>::FUNCTION_NEW_SLOPPY_ARGUMENTS_ELEMENTS
                    },
                    { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT },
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
                V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    NewArgumentsElements<{ builtin::NewStrictArgumentsElements }>,
                    *const NewArgumentsElementsArguments<{ builtin::NewStrictArgumentsElements }>,
                    FixedArray,
                    NewArgumentsElementsArguments<{ builtin::NewStrictArgumentsElements }>,
                    {
                        NewArgumentsElements::<{ builtin::NewStrictArgumentsElements }>::FUNCTION_NEW_STRICT_ARGUMENTS_ELEMENTS
                    },
                    { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT },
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
                V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    NewArgumentsElements<{ builtin::NewRestArgumentsElements }>,
                    *const NewArgumentsElementsArguments<{ builtin::NewRestArgumentsElements }>,
                    FixedArray,
                    NewArgumentsElementsArguments<{ builtin::NewRestArgumentsElements }>,
                    {
                        NewArgumentsElements::<{ builtin::NewRestArgumentsElements }>::FUNCTION_NEW_REST_ARGUMENTS_ELEMENTS
                    },
                    { NEW_ARGUMENTS_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT },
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
        let data_ptr = Self::build_typed_array_data_pointer::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, base, external);
        // Perform the actual typed element access.
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_array_buffer_element(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            data_ptr,
            &AccessBuilder::for_typed_array_element(array_type, true),
            index,
        );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::retain::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            RetainOp,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(buffer));
        result
    }

    #[inline]
    pub unsafe fn reduce_load_stack_argument(this: *mut Self, base: V<Word64>, index: V<Word64>) -> V<Object> {
        let offset = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP - SYSTEM_POINTER_SIZE;
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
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
        let data_ptr = Self::build_typed_array_data_pointer::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, base, external);
        // Perform the actual typed element access.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_array_buffer_element(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            data_ptr,
            &AccessBuilder::for_typed_array_element(array_type, true),
            index,
            value,
        );
        // We need to keep the {buffer} alive so that the GC will not release the
        // ArrayBuffer (if there's any) as long as we are still operating on it.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::retain::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            RetainOp,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(buffer));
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
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(array),
                SharedFlag::new(false),
            );
        let bitfield2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(map),
            &AccessBuilder::for_map_bit_field2(),
        );
        let elements_kind = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield2), ConstOrV::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32))), ConstOrV::new(BIT_FIELD_SHIFT_2 as u32));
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
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // We can store a smi anywhere.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    _,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::from_op_index(value),
                        ),
                        BranchHint::None,
                    ),
                    do_store,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind),
                );
                // {value} is a HeapObject.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) {
                        // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_DOUBLE_ELEMENTS
                        // or to HOLEY_ELEMENTS.
                        let value_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(value), SharedFlag::new(false));
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(value_map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) {
                                // {value} is a HeapNumber.
                                Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS, double_map.to_handle_checked());
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_DOUBLE_ELEMENTS));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS, fast_map.to_handle_checked());
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_ELEMENTS));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind));
                // We have double elements kind. Only a HeapNumber can be stored
                // without effecting a transition.
                let value_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(value), SharedFlag::new(false));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(value_map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) {
                        Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS, fast_map.to_handle_checked());
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_ELEMENTS));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                goto_2!(this, do_store, elements_kind);
                let store_kind = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, SourceLocation::current_if_debug()).parts().1;
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(store_kind)), BranchHint::None), &raw mut state) {
                        // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_op_index(value)), BranchHint::None), &raw mut state) {
                                let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(value))));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::from_v(float_value), false);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast_op_index(value));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value))), false);
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS), index, V::from_op_index(value), false);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
            }
            TransitionAndStoreArrayElementOpKind::NumberElement => {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    done = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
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
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) {
                        // Transition {array} from HOLEY_SMI_ELEMENTS to
                        // HOLEY_DOUBLE_ELEMENTS.
                        Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS, double_map.to_handle_checked());
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        // We expect that our input array started at HOLEY_SMI_ELEMENTS, and
                        // climbs the lattice up to HOLEY_DOUBLE_ELEMENTS. However, loop
                        // peeling can break this assumption, because in the peeled iteration,
                        // the array might have transitioned to HOLEY_ELEMENTS kind, so we
                        // handle this as well.
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(elements_kind), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32)), BranchHint::True), &raw mut state) {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(elements_kind), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32)), BranchHint::None), &raw mut state) {
                                        let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Object, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(array), &AccessBuilder::for_js_object_elements());
                                        // Our ElementsKind is HOLEY_ELEMENTS.
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS), index, V::from_v(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, V::from_op_index(value))), false);
                                        goto_3!(this, done);
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, UnreachableOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &AccessBuilder::for_fixed_double_array_element(),
                    index,
                    V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_op_index(value),
                    )),
                    false,
                );
                goto_3!(this, done);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    _,
                    TupleBool,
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
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) {
                        // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_ELEMENTS.
                        Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS, fast_map.to_handle_checked());
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::False), &raw mut state) {
                                Self::transition_elements_to::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, array, ElementsKind::HOLEY_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS, fast_map.to_handle_checked());
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                let mut access = AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS);
                if matches!(kind, TransitionAndStoreArrayElementOpKind::OddballElement) {
                    access.type_ = Type::boolean_or_null_or_undefined();
                    access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &raw const access,
                    index,
                    V::from_op_index(value),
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
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::None), &raw mut state) {
                        // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                        let f64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(value));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::from_v(f64_), false);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) {
                        // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                        // In this case, we know our value is a signed small, and we can
                        // optimize the ElementAccess information.
                        let mut access = AccessBuilder::for_fixed_array_element();
                        access.type_ = Type::signed_small();
                        access.machine_type = MachineType::TaggedSigned();
                        access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &raw const access, index, V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(value))), false);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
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
            map = OptionalV::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(heap_object), SharedFlag::new(false)));
        }
        Self::compare_map_against_multiple_maps::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, map.value(), maps)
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
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_deoptimize_reason::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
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
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(heap_object),
                SharedFlag::new(false),
            )
        };
        if bitand_4(flags, CheckMapsFlag::TryMigrateInstance).to_mask_type() != 0 {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        Self::compare_map_against_multiple_maps::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, heap_object_map, maps),
                        BranchHint::True,
                    ),
                    &raw mut state,
                ) {
                    // Reloading the map slightly reduces register pressure, and we are on a
                    // slow path here anyway.
                    Self::migrate_instance_or_deopt::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, heap_object, heap_object_map, frame_state, feedback);
                    heap_object_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(heap_object), SharedFlag::new(false));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::compare_maps(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object, OptionalV::from_v(heap_object_map), *maps), frame_state, DeoptimizeReason::WrongMap, feedback);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        } else if bitand_4(flags, CheckMapsFlag::TryMigrateInstanceAndDeopt).to_mask_type() != 0 {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        Self::compare_map_against_multiple_maps::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, heap_object_map, maps),
                        BranchHint::True,
                    ),
                    &raw mut state,
                ) {
                    Self::try_migrate_instance_and_mark_map_as_migration_target::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, heap_object, heap_object_map, frame_state, feedback);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_deoptimize_reason::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::compare_maps(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    heap_object,
                    OptionalV::from_v(heap_object_map),
                    *maps,
                ),
                frame_state,
                DeoptimizeReason::WrongMap,
                feedback,
            );
        }
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::assume_map::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object, *maps);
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if check_heap_object {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            heap_object,
                        ),
                        BranchHint::None,
                    ),
                    &raw mut state,
                ) {
                    goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object, SharedFlag::new(false)), *const TupleV<V<Map>>, TupleV<V<Map>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                ) {
                    goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)), *const TupleV<V<Map>>, TupleV<V<Map>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        } else {
            // TODO(leszeks): Assert that the object is not a Smi.
            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object, SharedFlag::new(false)), *const TupleV<V<Map>>, TupleV<V<Map>>);
        }
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Map>>,
            List1MachineLoweringReducer,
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
        let map_word = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map));
        let cache_index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(map_word),
                    ConstOrV::new(TAGGED_SIZE_LOG2 as u32),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_constant::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V8_FLAGS.homomorphic_ic_count.to_value().wrapping_sub(1) as usize,
                ),
            ),
        );
        let array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_heap_object::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            ConstantOp,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            HeapObjectRef::object(&raw const homomorphic_array.base),
        );
        let weak_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(map_word),
            ConstOrV::new(WEAK_HEAP_OBJECT_MASK),
        );
        let array_entry = V::<Object>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array.base,
                OptionalOpIndex::from_op_index(cache_index.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                TAGGED_SIZE_LOG2 as u8,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array_entry)), ConstOrV::<Word64, usize>::from_v(weak_map)), BranchHint::None), &raw mut state) {
                // 0. Special receivers must deopt. Access checks and named interceptors
                // imply special receiver.
                let instance_type = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), map);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32)), frame_state, DeoptimizeReason::WrongMap, feedback);
                // 1. Check descriptor count.
                let bitfield3 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Word32, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), &AccessBuilder::for_map_bit_field3());
                let nof_desc = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield3), ConstOrV::new(<BitField<i32, 10, 10>>::MASK_I32));
                let encoded_descriptor_index = <BitField<i32, 10, 10>>::encode::<{ <BitField<i32, 10, 10>>::MAX }, { BIT_FIELD_SHIFT_10 }>(descriptor_index);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(nof_desc), ConstOrV::new(encoded_descriptor_index)), frame_state, DeoptimizeReason::WrongMap, feedback);
                // 2. Load descriptor array.
                let descriptors = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<DescriptorArray, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), &AccessBuilder::for_map_descriptors());
                // 3. Check key.
                let key_offset = DescriptorArray::offset_of_descriptor_at(descriptor_index) + DescriptorArray::ENTRY_KEY_OFFSET;
                let key = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(descriptors), key_offset);
                let name_node = V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_name(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(key), V::from_v(name_node)), frame_state, DeoptimizeReason::WrongMap, feedback);
                // 4. Check details.
                let details_offset = DescriptorArray::offset_of_descriptor_at(descriptor_index).wrapping_add(DescriptorArray::ENTRY_DETAILS_OFFSET);
                let details_smi = V::<Smi>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), descriptors.base, LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), details_offset));
                let details = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), details_smi);
                // 4a. Check kind, location, and in-object.
                let storage_offset = BitField::<u32, 6, 11, u32>::decode::<{ BitField::<u32, 6, 11, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_6 }>(handler as u32) as u16;
                let is_inobject = <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler as u32);
                let is_double = <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler as u32);
                let mut expected_details_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION | <BitField<u16, 19, 11>>::MASK_U16 | <BitField<bool, 30, 1>>::MASK_BOOL;
                let mut expected_details = <BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data) | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field) | <BitField<u16, 19, 11>>::encode_u16(storage_offset) | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(is_inobject);
                if is_double {
                    // 4b. Check Representation is exactly double, if needed.
                    expected_details_mask |= BitField::<u32, 6, 3, u32>::MASK_U32;
                    expected_details |= BitField::<u32, 6, 3, u32>::encode::<{ BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(PropertyDetails::encode_representation(Representation::double()) as u32);
                }
                let masked_details = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(details), ConstOrV::new(expected_details_mask));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(masked_details), ConstOrV::new(expected_details)), frame_state, DeoptimizeReason::WrongMap, feedback);
                if !is_double {
                    // 4b. Check Representation is NOT double. If we wanted a double
                    // representation, we would have checked it already as part of the
                    // expected details check.
                    let repr_mask = BitField::<u32, 6, 3, u32>::MASK_U32;
                    let expected_repr = BitField::<u32, 6, 3, u32>::encode::<{ BitField::<u32, 6, 3, u32>::MAX }, { BIT_FIELD_SHIFT_6 }>(PropertyDetails::encode_representation(Representation::double()) as u32);
                    let masked_repr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(details), ConstOrV::new(repr_mask));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(masked_repr), ConstOrV::new(expected_repr)), frame_state, DeoptimizeReason::WrongMap, feedback);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array.base, OptionalOpIndex::from_op_index(cache_index.base), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word_ptr_to_tagged_object_word64::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(weak_map)).base, LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), WriteBarrierKind::FullWriteBarrier, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0), TAGGED_SIZE_LOG2 as u8, false, TRUSTED_POINTER_NULL_TAG);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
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
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let input_f64 = V::<Float64>::cast(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 4503599627370496.0E0
                        );
                    let minus_two_52 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), -4503599627370496.0E0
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::True), &raw mut state) {
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0))));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(-0.0), ConstOrV::<Float64, f64>::from_v(input_f64));
                                                let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v(result);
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::True), &raw mut state) {
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0))));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                        {
                                            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(-0.0), ConstOrV::<Float64, f64>::from_v(input_f64));
                                                let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-1.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v(result);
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        let value =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_down(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(input_f64),
                            );
                        let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(value));
                        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::new(0.5)), BranchHint::None), done, value);
                        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(0.5), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value), ConstOrV::<Float64, f64>::new(1.0)));
                        let temp2 =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_mod::<(), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value),
                                ConstOrV::new(2.0),
                            );
                        goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::new(0.0)), BranchHint::None), done, value);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value), ConstOrV::<Float64, f64>::new(1.0))));
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v(result);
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
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::None), &raw mut state) {
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), done, input_f64);
                                goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), done, input_f64);
                                let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(-0.0), ConstOrV::<Float64, f64>::from_v(input_f64));
                                let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), &raw mut state) {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v(result);
                    }
                    unreachable!();
                }
                // DCHECK(FloatUnaryOp::is_supported(kind, rep));
                _ => {}
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >,
            input,
            kind,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_checked_closure(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback_cell: Handle<FeedbackCell>,
    ) -> V<Object> {
        // Check that {input} is actually a JSFunction.
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                input,
                SharedFlag::new(false),
            );
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map,
            );
        let is_function_type = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::FIRST_JS_FUNCTION_TYPE as u32))), ConstOrV::new((instance_types::LAST_JS_FUNCTION_TYPE as u32).wrapping_sub(instance_types::FIRST_JS_FUNCTION_TYPE as u32)));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            is_function_type,
            frame_state,
            DeoptimizeReason::WrongCallTarget,
            &FeedbackSource::new(),
        );
        // Check that the {input}s feedback vector cell matches the one
        // we recorded before.
        let cell = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            HeapObject,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            &AccessBuilder::for_js_function_feedback_cell(),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(cell),
                V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    _,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    ConstantOp,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), feedback_cell)),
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if {expected} and {value} are the same, which is the likely case.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(expected), V::<MaybeObject>::from_v(value)), BranchHint::True), done);
        // Now {value} could still be a non-internalized String that matches
        // {expected}.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
            ),
            frame_state,
            DeoptimizeReason::WrongName,
            &FeedbackSource::new(),
        );
        let value_map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
                SharedFlag::new(false),
            );
        let value_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value_map,
            );
        let value_representation = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_instance_type), ConstOrV::new(STRING_REPRESENTATION_MASK));
        // ThinString
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_representation), ConstOrV::<Word32, u32>::new(kThinStringTag)), BranchHint::None), &raw mut state) {
                // The {value} is a ThinString, let's check the actual value.
                let value_actual = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<String, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, &AccessBuilder::for_thin_string_actual());
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(expected), V::from_v(value_actual)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                // Check that the {value} is a non-internalized String, if it's anything
                // else it cannot match the recorded feedback {expected} anyways.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_instance_type), ConstOrV::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK))), ConstOrV::new(STRING_TAG | kNotInternalizedTag)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                // Try to find the {value} in the string table.
                let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                    1,
                    2,
                );
                SignatureBuilder::add_return(&raw mut builder, MachineType::AnyTagged());
                SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
                SignatureBuilder::add_param(&raw mut builder, MachineType::AnyTagged());
                let try_string_to_index_or_lookup_existing =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ExternalReference::try_string_to_index_or_lookup_existing(),
                    );
                let isolate_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    ConstantOp,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ExternalReference::isolate_address(),
                );
                let value_internalized =
                    V::<String>::cast(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call::<
                        AnyOrNone,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_op_index(try_string_to_index_or_lookup_existing),
                        initializer_list::of(&[isolate_ptr, value.base]),
                        TSCallDescriptor::create(
                            Linkage::get_simplified_c_descriptor(
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                                SignatureBuilder::get(&raw const builder),
                                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                    CallDescriptorFlag::NoFlags,
                                ),
                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                            ),
                            CanThrow::new(false),
                            LazyDeoptOnThrow::new(false),
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                            ptr::null(),
                        ),
                        OpEffects::new().can_call_anything(),
                    ));
                // Now see if the results match.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(expected), V::from_v(value_internalized)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        goto_3!(this, done);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts();
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_load_message(this: *mut Self, addr: V<Word64>) -> V<Object> {
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            addr.base,
            MemoryRepresentation::uncompressed_tagged_pointer(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_store_message(this: *mut Self, offset: V<Word64>, object: V<Object>) -> V<None_> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), offset, &AccessBuilder::for_external_int_ptr(), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object)));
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
            SameValueOpMode::SameValue => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    SameValue,
                    *const SameValueArguments,
                    Boolean,
                    _,
                    { SameValue::FUNCTION },
                    { SameValue::CAN_TRIGGER_LAZY_DEOPT },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &SameValueArguments { left, right }
                )
            }
            SameValueOpMode::SameValueNumbersOnly => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
                    SameValueNumbersOnly,
                    *const SameValueNumbersOnlyArguments,
                    Boolean,
                    _,
                    { SameValueNumbersOnly::FUNCTION },
                    { SameValueNumbersOnly::CAN_TRIGGER_LAZY_DEOPT },
                >(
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(dmercadier): Optimize if one of the sides is a constant.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(left), ConstOrV::<Float64, f64>::from_v(right)), BranchHint::None), &raw mut state) {
                // Even if the values are float64-equal, we still need to distinguish
                // zero and minus zero.
                let left_hi = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(left));
                let right_hi = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(right));
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_hi), ConstOrV::<Word32, u32>::from_v(right_hi)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                // Return true iff both {lhs} and {rhs} are NaN.
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(left), ConstOrV::<Float64, f64>::from_v(left)), BranchHint::None), done, 0);
                goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(right), ConstOrV::<Float64, f64>::from_v(right)), BranchHint::None), done, 0);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_runtime_abort(this: *mut Self, reason: AbortReason) -> V<None_> {
        if !FlagValues::TRAP_ON_ABORT.to_value() {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<RuntimeAbort, _, Object, { RuntimeAbort::FUNCTION as i32 }, { RuntimeAbort::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<RuntimeAbort>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &AbortArguments { message_or_message_id: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_enum_abort_reason(reason)) });
        }
        // runtime_abort exits the function and should thus be a block terminator,
        // but we currently don't allow Simplified operations to be block
        // terminators. We thus manually add an Unreachable after it.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            UnreachableOp,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Load the current map of {elements}.
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                elements,
                SharedFlag::new(false),
            );
        // Check if {elements} is not a copy-on-write FixedArray.
        // Nothing to do if the {elements} are not copy-on-write.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::fixed_array_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), done, &TupleV::from_value(elements));
        // We need to take a copy of the {elements} and set them up for {object}.
        let copy = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<
            CopyFastSmiOrObjectElements,
            *const CopyFastSmiOrObjectElementsArguments,
            Object,
            _,
            { CopyFastSmiOrObjectElements::FUNCTION },
            { CopyFastSmiOrObjectElements::CAN_TRIGGER_LAZY_DEOPT },
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &CopyFastSmiOrObjectElementsArguments { object },
        );
        goto_2!(this, done, copy, *const TupleV<V<Object>>, TupleV<V<Object>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if we need to grow the {elements} backing store.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(index), ConstOrV::<Word32, u32>::from_v(elements_length)), BranchHint::True), done, &TupleV::from_value(elements));
        // We need to grow the {elements} for {object}.
        let new_elements: V<Object> = match mode {
            GrowFastElementsMode::DoubleElements => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<GrowFastElements<{ builtin::GrowFastDoubleElements }>, *const GrowFastElementsArguments<{ builtin::GrowFastDoubleElements }>, Object, GrowFastElementsArguments<{ builtin::GrowFastDoubleElements }>, { GrowFastElements::<{ builtin::GrowFastDoubleElements }>::FUNCTION_GROW_FAST_DOUBLE_ELEMENTS }, { GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &GrowFastElementsArguments::<{ builtin::GrowFastDoubleElements }> { object, size: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(index)) }),
            GrowFastElementsMode::SmiOrObjectElements => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin::<GrowFastElements<{ builtin::GrowFastSmiOrObjectElements }>, *const GrowFastElementsArguments<{ builtin::GrowFastSmiOrObjectElements }>, Object, GrowFastElementsArguments<{ builtin::GrowFastSmiOrObjectElements }>, { GrowFastElements::<{ builtin::GrowFastSmiOrObjectElements }>::FUNCTION_GROW_FAST_SMI_OR_OBJECT_ELEMENTS }, { GROW_FAST_ELEMENTS_CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &GrowFastElementsArguments::<{ builtin::GrowFastSmiOrObjectElements }> { object, size: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(index)) }),
        };
        // Ensure that we were able to grow the {elements}.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                new_elements,
            ),
            frame_state,
            DeoptimizeReason::CouldNotGrowElements,
            feedback,
        );
        goto_2!(this, done, new_elements, *const TupleV<V<Object>>, TupleV<V<Object>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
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
        let source_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&ElementsTransition::source(transition)));
        let target_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&ElementsTransition::target(transition)));
        // Load the current map of {object}.
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(object),
                SharedFlag::new(false),
            );
        // Check if {map} is the same as {source_map}.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(source_map)), BranchHint::False), &raw mut state) {
                match ElementsTransition::mode(transition) {
                    ElementsTransitionMode::FastTransition => {
                        // In-place migration of {object}, just store the {target_map}.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(target_map));
                    }
                    ElementsTransitionMode::SlowTransition => {
                        // Instance migration, call out to the runtime for {object}.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<RuntimeTransitionElementsKind>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &TransitionElementsKindArguments { object, target_map });
                    }
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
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
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let target = ElementsTransitionWithMultipleSources::target(transition);
        let target_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&raw const target));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(target_map)), BranchHint::True), &raw mut state) {
                goto_3!(this, done);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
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
                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&raw const transition_source)))), BranchHint::None), &raw mut state) {
                    if is_simple {
                        // In-place migration of {object}, just store the {target_map}.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(target_map));
                    } else {
                        // Instance migration, call out to the runtime for {object}.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<RuntimeTransitionElementsKind>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &TransitionElementsKindArguments { object, target_map });
                    }
                    goto_3!(this, done);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        // Successful transitions jumped to `done`. If we didn't jump, we know the
        // map is not the target map.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_deoptimize_reason::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            frame_state,
            DeoptimizeReason::WrongMap,
            ElementsTransitionWithMultipleSources::feedback(transition),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts();
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        let maps = ZoneCompactSet::<MapRef>::with_handles(
            initializer_list::of(&[target]),
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::assume_map::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, maps);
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
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntry => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<FindOrderedHashEntry<{ builtin::FindOrderedHashMapEntry }>, _, Smi, { FindOrderedHashEntry::<{ builtin::FindOrderedHashMapEntry }>::FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY }, { CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntryForInt32Key => {
                // Compute the integer hash code.
                let mut hash = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Self::compute_unseeded_hash(this, V::from_op_index(key)));
                let number_of_buckets = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Smi, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure, &AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets()))));
                hash = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(number_of_buckets), ConstOrV::new(1))));
                let first_entry = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                rt::object!(Label<LabelBase<false, Word64>>, done = Label::<LabelBase<false, Word64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::object!(LoopLabelWord64, loop_ = LoopLabelWord64::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, SourceLocation::current_if_debug()));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(first_entry));
                let (run_loop_4332, entry) = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, TupleBoolV<V<Word64>>, List1MachineLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()).parts();
                if run_loop_4332 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::new(NOT_FOUND as usize)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(entry));
                    let candidate = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_mul(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::new(OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE as usize))), ConstOrV::<Word64, usize>::from_v(number_of_buckets));
                    let candidate_key = V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), 0, 0));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key), BranchHint::True), &raw mut state) {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(candidate_key))), ConstOrV::<Word32, u32>::from_op_index(key)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(candidate_key), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_hash_table_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hash_table_hole_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) {
                                    // Deleted entry, continue to the next one.
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key, SharedFlag::new(false))), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(candidate_key))), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(key)))), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    let next_entry = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset().wrapping_add(OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET * TAGGED_SIZE) as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(next_entry));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<_, _, _, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result.base
            }
            FindOrderedHashEntryOpKind::FindOrderedHashSetEntry => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<FindOrderedHashEntry<{ builtin::FindOrderedHashSetEntry }>, _, Smi, { FindOrderedHashEntry::<{ builtin::FindOrderedHashSetEntry }>::FUNCTION_FIND_ORDERED_HASH_SET_ENTRY }, { CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashSetEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
        }
    }

    #[inline]
    pub unsafe fn reduce_weak_collection_get(
        this: *mut Self,
        receiver: V<JSWeakCollection>,
        key: V<Object>,
    ) -> V<Object> {
        let table = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            EphemeronHashTable,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(receiver),
            &AccessBuilder::for_js_weak_collection_table(),
        );
        let index =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<
                WeakMapLookupHashIndex,
                _,
                Smi,
                { WeakMapLookupHashIndex::FUNCTION },
                { WeakMapLookupHashIndex::CAN_TRIGGER_LAZY_DEOPT },
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
                &WeakMapLookupHashIndexArguments { table, key },
            );
        rt::object!(ScopedVar<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, V<Object>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, V::<Object>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_undefined(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>)))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(index), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(-1)))), BranchHint::None), &raw mut state) {
                Var::assign::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer, (), (), (), (), ()>(result as *mut Var<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_fixed_array_element_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(table), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), index)))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
            result as *const Var<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
        )
    }

    /// Loads a surrogate pair from {string} starting at {index} and returns the
    /// result encode in {encoding}. Note that UTF32 encoding is identical to the
    /// code point. If the string's {length} is already available, it can be
    /// passed, otherwise it will be loaded when required.
    #[inline]
    pub unsafe fn load_surrogate_pair_at(
        this: *mut Self,
        string: V<String>,
        mut length: OptionalV<Word64>,
        index: V<Word64>,
        encoding: UnicodeEncoding,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let first_code_unit = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::string_char_code_at_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), string, index);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(first_code_unit), ConstOrV::<Word32, u32>::new(0xFC00))), ConstOrV::<Word32, u32>::new(0xD800)), BranchHint::False), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit));
        if !length.base.has_value() {
            length = OptionalV::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(string),
                        &AccessBuilder::for_string_length(),
                    ),
                ),
            );
        }
        let next_index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index),
            ConstOrV::new(1),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
            _,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(next_index),
                    ConstOrV::<Word64, usize>::from_v(length.value()),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit),
        );
        let second_code_unit = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::string_char_code_at_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), string, next_index);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(second_code_unit), ConstOrV::new(0xFC00))), ConstOrV::new(0xDC00)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit));
        match encoding {
            UnicodeEncoding::UTF16 => {
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(second_code_unit),
                            ConstOrV::new(16),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_v(first_code_unit),
                );
                goto_2!(this, done, value);
            }
            UnicodeEncoding::UTF32 => {
                let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(first_code_unit),
                            ConstOrV::new(10),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(second_code_unit),
                            ConstOrV::new(surrogate_offset as u32),
                        ),
                    ),
                );
                goto_2!(this, done, value);
            }
        }
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn string_from_single_char_code(this: *mut Self, code: V<Word32>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the {code} is a one byte character.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(code), ConstOrV::<Word32, u32>::new(String::MAX_ONE_BYTE_CHAR_CODE as u32)), BranchHint::True), &raw mut state) {
                // Load the string for the {code} directly from the roots table.
                let index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), code);
                let entry = V::<String>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_off_heap_optional_op_index(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root_register::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, LoadRootRegisterOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), OptionalOpIndex::from_op_index(index.base), IsolateData::root_slot_offset(RootIndex::FIRST_SINGLE_CHARACTER_STRING), MemoryRepresentation::uncompressed_tagged_pointer()));
                // Use the {entry} from the {table}.
                goto_2!(this, done, entry, *const TupleV<V<String>>, TupleV<V<String>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                let mut string = Self::allocate_seq_two_byte_string::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, 1, AllocationType::Young);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut string,
                    &AccessBuilderTS::for_seq_two_byte_string_character(),
                    ConstOrV::new(0),
                    code,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<String>>::from_value_2::<_, SeqTwoByteString>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_seq_two_byte_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut string)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn string_from_single_code_point(
        this: *mut Self,
        codepoint: V<Word32>,
        encoding: UnicodeEncoding,
    ) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the input is a single code unit.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(codepoint), ConstOrV::<Word32, u32>::new(0x10000)), BranchHint::True), done, &TupleV::from_value(Self::string_from_single_char_code(this, codepoint)));
        let code: V<Word32> = match encoding {
            UnicodeEncoding::UTF16 => codepoint,
            UnicodeEncoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 0xD800 - (0x10000 >> 10));
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(codepoint),
                            ConstOrV::new(10),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_v(lead_offset),
                );
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(codepoint), ConstOrV::new(0x3FF))), ConstOrV::new(0xDC00));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(trail),
                            ConstOrV::new(16),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::from_v(lead),
                )
            }
        };
        let mut string = Self::allocate_seq_two_byte_string::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, 2, AllocationType::Young);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::for_seq_two_byte_string_character();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut string,
            &raw const access,
            ConstOrV::new(0),
            code,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<String>>::from_value_2::<_, SeqTwoByteString>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_seq_two_byte_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut string)));
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_get_continuation_preserved_embedder_data(this: *mut Self) -> V<Object> {
        V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::isolate_field::<(), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                IsolateFieldId::ContinuationPreservedEmbedderData,
            ),
            MemoryRepresentation::uncompressed_tagged_pointer(),
        ))
    }

    #[inline]
    pub unsafe fn reduce_set_continuation_preserved_embedder_data(this: *mut Self, data: V<Object>) -> V<None_> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::isolate_field::<(), (), (), (), ()>(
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

    #[inline]
    pub unsafe fn build_uint32_mod(this: *mut Self, left: V<Word32>, right: V<Word32>) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Compute the mask for the {rhs}.
        let msk = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(right),
            ConstOrV::new(1),
        );
        // Check if the {rhs} is a power of two.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right), ConstOrV::<Word32, u32>::from_v(msk))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) {
                // The {rhs} is a power of two, just do a fast bit masking.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left), ConstOrV::<Word32, u32>::from_v(msk)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                // The {rhs} is not a power of two, do a generic Uint32Mod.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_mod_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left), ConstOrV::<Word32, u32>::from_v(right)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn tag_smi_or_overflow(
        this: *mut Self,
        input: V<Word32>,
        overflow: *mut Label<LabelBase_2<false>>,
        done: *mut Label<LabelBase<false, Number>>,
    ) {
        // DCHECK(smi_values_are31_bits());
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_add_check_overflow_2::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(input),
            ConstOrV::<Word32, u32>::from_v(input),
        );
        let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            add,
        );
        goto_if_2!(this, ConditionWithHint::new(check, BranchHint::False), overflow);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_value_2::<_, Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word32_to_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), add))));
    }

    #[inline]
    pub unsafe fn convert_heap_object_to_float64_or_deopt(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        input_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
        loaded_map: OptionalV<Map>,
    ) -> V<Float64> {
        let mut map = loaded_map.value_or_invalid();
        if !map.base.valid() {
            map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object, SharedFlag::new(false));
        }
        match input_kind {
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi
            | ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString => {
                unreachable!();
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger => {
                let is_number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    is_number,
                    frame_state,
                    DeoptimizeReason::NotAHeapNumber,
                    feedback,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_additive_safe_integer_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(heap_object)), frame_state, CheckForMinusZeroMode::CheckForMinusZero, *feedback);
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number => {
                let is_number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    is_number,
                    frame_state,
                    DeoptimizeReason::NotAHeapNumber,
                    feedback,
                );
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined => {
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) {
                        // TODO(nicohartmann@): Consider a separate DeoptimizeReason.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotANumberOrOddball, feedback);
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean => {
                // TODO(leszeks): Consider checking the boolean oddballs by value,
                // before loading the map.
                let map_int32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map))));
                let is_in_range = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_int32), ConstOrV::new(crate::static_roots::BooleanMap))), ConstOrV::new(crate::static_roots::HeapNumberMap - crate::static_roots::BooleanMap));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    is_in_range,
                    frame_state,
                    DeoptimizeReason::NotANumberOrBoolean,
                    feedback,
                );
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball => {
                let number_or_oddball_range = pair::<u32, u32> { first: 1181, second: 1301 };
                let map_int32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr_assembler(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map))));
                let is_in_range = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(map_int32), ConstOrV::new(number_or_oddball_range.first))), ConstOrV::new(number_or_oddball_range.second.wrapping_sub(number_or_oddball_range.first)));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    is_in_range,
                    frame_state,
                    DeoptimizeReason::NotANumberOrOddball,
                    feedback,
                );
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Float64,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            heap_object,
            &AccessBuilder::for_heap_number_or_oddball_value(),
        )
    }

    #[inline]
    pub unsafe fn load_from_seq_string(
        this: *mut Self,
        receiver: V<Object>,
        position: V<Word64>,
        onebyte: V<Word32>,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(onebyte, BranchHint::None),
                &raw mut state,
            ) {
                goto_2!(
                    this,
                    done,
                    Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, receiver, position)
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), receiver, &AccessBuilder::for_seq_two_byte_string_character(), position));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let result =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn compute_unseeded_hash(this: *mut Self, value: V<Word32>) -> V<Word32> {
        // Must match v8::base::hash32 followed by the SMI_HASH_MASK mask (i.e. the
        // body of smi_hash32 in utils.h). We use rapidhash "mum" on 64-bit
        // targets; on 32-bit targets the Turboshaft ia32 backend has no 64-bit
        // integer instruction selection, so we keep Wang's 32-bit mixer.

        let key = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint64_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value));
        let a = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_bitwise_xor(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(key),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_constant_2::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    ConstantOp,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RAPIDHASH_SECRET1),
            ),
        );
        let b = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_bitwise_xor(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(key),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_constant_2::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    ConstantOp,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), RAPIDHASH_SECRET2),
            ),
        );
        let lo = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_mul(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(a),
            ConstOrV::<Word64, usize>::from_v(b),
        );
        let hi = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_mul_overflown_bits(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(a),
            ConstOrV::<Word64, usize>::from_v(b),
        );
        let hash = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_bitwise_xor(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(lo), ConstOrV::<Word64, usize>::from_v(hi))));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(hash),
            ConstOrV::new(SMI_HASH_MASK),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceNewArrayClosure<Next, T = AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
    pub this_: *mut MachineLoweringReducer<Next>,
    pub index: *mut ScopedVar<Word64, T>,
    pub length: *mut V<Word64>,
}

impl ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::resolve_word32(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), &ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint_ptr_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), Var::to_const_or_v::<usize, WasmLoweringReducer<StringEscapeAnalysisReducer>>((*this).index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(*(*this).length))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceDoubleArrayMinMaxClosure<Next, T = AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
    pub this_: *mut MachineLoweringReducer<Next>,
    pub index: *mut ScopedVar<Word64, T>,
    pub array_length: *mut V<Word64>,
}

impl
    ReduceDoubleArrayMinMaxClosure<
        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::resolve_word32(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), &ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint_ptr_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), Var::to_const_or_v::<usize, WasmLoweringReducer<StringEscapeAnalysisReducer>>((*this).index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(*(*this).array_length))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringReducerCreateSubstringClosure<
    Next,
    T = AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
> {
    /// TODO(marja): Loop 4 bytes at once.
    pub this_: *mut MachineLoweringReducer<Next>,
    pub index: *mut ScopedVar<Word64, T>,
    pub length_ptr: *mut V<Word64>,
}

impl
    MachineLoweringReducerCreateSubstringClosure<
        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
    >
{
    /// TODO(marja): Loop 4 bytes at once.
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        // TODO(marja): Loop 4 bytes at once.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::resolve_word32(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), &ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint_ptr_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), Var::to_const_or_v::<usize, WasmLoweringReducer<StringEscapeAnalysisReducer>>((*this).index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(*(*this).length_ptr))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineLoweringReducerCreateSubstringClosure_2<
    Next,
    T = AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
> {
    pub this_: *mut MachineLoweringReducer<Next>,
    pub index: *mut ScopedVar<Word64, T>,
    pub payload_size: *mut V<Word64>,
}

impl
    MachineLoweringReducerCreateSubstringClosure_2<
        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::resolve_word32(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), &ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint_ptr_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>::asm((*this).this_)), Var::to_const_or_v::<usize, WasmLoweringReducer<StringEscapeAnalysisReducer>>((*this).index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(*(*this).payload_size))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStringLocaleCompareIntlClosure<Next, T = AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
    pub this_: *mut MachineLoweringReducer<Next>,
    pub i: *mut ScopedVar<Word64, T>,
    pub min_length_ptr: *mut V<Word64>,
}

impl
    ReduceStringLocaleCompareIntlClosure<
        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::resolve_word32(
            rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >::asm((*this).this_)),
            &ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(MachineLoweringReducer::<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >::asm((*this).this_)),
                    Var::to_const_or_v::<usize, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                        (*this).i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ),
                    ConstOrV::<Word64, usize>::from_v(*(*this).min_length_ptr),
                ),
            ),
        )
    }
}

pub const ZERO_BITFIELD: u32 = 0;

#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as Asm<AssemblerMachineLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerMachineLoweringReducer = Self::asm);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = Self::asm);
#[cfg(feature = "builtins")]
rt::forward!(MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>> as Asm<AssemblerBytecodeHandlerReducer>: asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer = Self::asm);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceChangeOrDeopt: reduce_change_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, kind: ChangeOrDeoptOpKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = Self::reduce_change_or_deopt);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceChangeOrDeopt: reduce_change_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, kind: ChangeOrDeoptOpKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = Self::reduce_change_or_deopt);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = Self::reduce_deoptimize_if);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceDeoptimizeIf: reduce_deoptimize_if(this: *mut Self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: *const DeoptimizeParameters) -> V<None_> = Self::reduce_deoptimize_if);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceObjectIs<V<Word32>>: reduce_object_is(this: *mut Self, input: V<Object>, kind: ObjectIsOpKind, input_assumptions: ObjectIsOpInputAssumptions) -> V<Word32> = Self::reduce_object_is);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceObjectIs<V<Word32>>: reduce_object_is(this: *mut Self, input: V<Object>, kind: ObjectIsOpKind, input_assumptions: ObjectIsOpInputAssumptions) -> V<Word32> = Self::reduce_object_is);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceFloatIs: reduce_float_is(this: *mut Self, value: V<Float>, kind: NumericKind, rep: FloatRepresentation) -> V<Word32> = Self::reduce_float_is);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceFloatIs: reduce_float_is(this: *mut Self, value: V<Float>, kind: NumericKind, rep: FloatRepresentation) -> V<Word32> = Self::reduce_float_is);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceObjectIsNumericValue: reduce_object_is_numeric_value(this: *mut Self, input: V<Object>, kind: NumericKind, input_rep: FloatRepresentation) -> V<Word32> = Self::reduce_object_is_numeric_value);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceObjectIsNumericValue: reduce_object_is_numeric_value(this: *mut Self, input: V<Object>, kind: NumericKind, input_rep: FloatRepresentation) -> V<Word32> = Self::reduce_object_is_numeric_value);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvert: reduce_convert(this: *mut Self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> = Self::reduce_convert);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvert: reduce_convert(this: *mut Self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> = Self::reduce_convert);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvertUntaggedToJsPrimitive: reduce_convert_untagged_to_js_primitive(this: *mut Self, input: V<Untagged>, kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, input_rep: RegisterRepresentation, input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation, minus_zero_mode: CheckForMinusZeroMode) -> V<JSPrimitive> = Self::reduce_convert_untagged_to_js_primitive);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvertUntaggedToJsPrimitive: reduce_convert_untagged_to_js_primitive(this: *mut Self, input: V<Untagged>, kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, input_rep: RegisterRepresentation, input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation, minus_zero_mode: CheckForMinusZeroMode) -> V<JSPrimitive> = Self::reduce_convert_untagged_to_js_primitive);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvertWordToSmiOrDeopt: reduce_convert_word_to_smi_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, input_rep: RegisterRepresentation, input_interpretation: ConvertWordToSmiOrDeoptOpInputInterpretation, feedback: *const FeedbackSource) -> V<JSPrimitive> = Self::reduce_convert_word_to_smi_or_deopt);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvertWordToSmiOrDeopt: reduce_convert_word_to_smi_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, input_rep: RegisterRepresentation, input_interpretation: ConvertWordToSmiOrDeoptOpInputInterpretation, feedback: *const FeedbackSource) -> V<JSPrimitive> = Self::reduce_convert_word_to_smi_or_deopt);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvertJsPrimitiveToUntagged: reduce_convert_js_primitive_to_untagged(this: *mut Self, object: V<JSPrimitive>, kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> V<Untagged> = Self::reduce_convert_js_primitive_to_untagged);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvertJsPrimitiveToUntagged: reduce_convert_js_primitive_to_untagged(this: *mut Self, object: V<JSPrimitive>, kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions) -> V<Untagged> = Self::reduce_convert_js_primitive_to_untagged);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvertJsPrimitiveToUntaggedOrDeopt: reduce_convert_js_primitive_to_untagged_or_deopt(this: *mut Self, object: V<Object>, frame_state: V<EagerFrameState>, from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = Self::reduce_convert_js_primitive_to_untagged_or_deopt);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvertJsPrimitiveToUntaggedOrDeopt: reduce_convert_js_primitive_to_untagged_or_deopt(this: *mut Self, object: V<Object>, frame_state: V<EagerFrameState>, from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = Self::reduce_convert_js_primitive_to_untagged_or_deopt);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTruncateJsPrimitiveToUntagged<Word32, Word64>: reduce_truncate_js_primitive_to_untagged(this: *mut Self, object: V<JSPrimitive>, kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> V<Word> = Self::reduce_truncate_js_primitive_to_untagged);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTruncateJsPrimitiveToUntagged<Word32, Word64>: reduce_truncate_js_primitive_to_untagged(this: *mut Self, object: V<JSPrimitive>, kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> V<Word> = Self::reduce_truncate_js_primitive_to_untagged);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTruncateJsPrimitiveToWord32OrDeopt<Word>: reduce_truncate_js_primitive_to_word32_or_deopt(this: *mut Self, input: V<JSPrimitive>, frame_state: V<EagerFrameState>, input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, feedback: *const FeedbackSource) -> V<Word> = Self::reduce_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTruncateJsPrimitiveToWord32OrDeopt<Word>: reduce_truncate_js_primitive_to_word32_or_deopt(this: *mut Self, input: V<JSPrimitive>, frame_state: V<EagerFrameState>, input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, feedback: *const FeedbackSource) -> V<Word> = Self::reduce_truncate_js_primitive_to_word32_or_deopt);

pub trait Uint32LessThan: Sized {
    unsafe fn uint32_less_than(this: *mut Self, left: ConstOrV<Word32, u32>, right: ConstOrV<Word32, u32>)
    -> V<Word32>;
}

pub trait TruncateWordPtrToWord32: Sized {
    unsafe fn truncate_word_ptr_to_word32(this: *mut Self, input: ConstOrV<Word64, usize>) -> V<Word32>;
}

pub trait LoadMapField: Sized {
    unsafe fn load_map_field(this: *mut Self, object: V<Object>, shared_base: SharedFlag) -> V<Map>;
}

#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceConvertJsPrimitiveToObject: reduce_convert_js_primitive_to_object(this: *mut Self, value: V<JSPrimitive>, native_context: V<Context>, global_proxy: V<JSGlobalProxy>, mode: ConvertReceiverMode) -> V<Object> = Self::reduce_convert_js_primitive_to_object);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceConvertJsPrimitiveToObject: reduce_convert_js_primitive_to_object(this: *mut Self, value: V<JSPrimitive>, native_context: V<Context>, global_proxy: V<JSGlobalProxy>, mode: ConvertReceiverMode) -> V<Object> = Self::reduce_convert_js_primitive_to_object);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceNewConsString: reduce_new_cons_string(this: *mut Self, length: V<Word32>, first: V<String>, second: V<String>) -> V<ConsString> = Self::reduce_new_cons_string);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceNewConsString: reduce_new_cons_string(this: *mut Self, length: V<Word32>, first: V<String>, second: V<String>) -> V<ConsString> = Self::reduce_new_cons_string);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceNewArray: reduce_new_array(this: *mut Self, length: V<Word64>, kind: NewArrayOpKind, allocation_type: AllocationType) -> V<Union<FixedArray, FixedDoubleArray>> = Self::reduce_new_array);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceNewArray: reduce_new_array(this: *mut Self, length: V<Word64>, kind: NewArrayOpKind, allocation_type: AllocationType) -> V<Union<FixedArray, FixedDoubleArray>> = Self::reduce_new_array);
#[cfg(feature = "unittests")]
rt::forward!(ReduceNewArrayClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
rt::forward!(ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceDoubleArrayMinMax: reduce_double_array_min_max(this: *mut Self, array: V<JSArray>, kind: DoubleArrayMinMaxOpKind) -> V<Number> = Self::reduce_double_array_min_max);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceDoubleArrayMinMax: reduce_double_array_min_max(this: *mut Self, array: V<JSArray>, kind: DoubleArrayMinMaxOpKind) -> V<Number> = Self::reduce_double_array_min_max);
#[cfg(feature = "unittests")]
rt::forward!(ReduceDoubleArrayMinMaxClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
rt::forward!(ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceLoadFieldByIndex: reduce_load_field_by_index(this: *mut Self, object: V<Object>, field_index: V<Word32>) -> V<Object> = Self::reduce_load_field_by_index);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceLoadFieldByIndex: reduce_load_field_by_index(this: *mut Self, object: V<Object>, field_index: V<Word32>) -> V<Object> = Self::reduce_load_field_by_index);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceLoadDictionaryField: reduce_load_dictionary_field(this: *mut Self, object: V<JSReceiver>, receiver: V<Object>, context: V<Context>, frame_state: V<LazyFrameState>, raw_index: usize, name: NameRef, feedback: *const FeedbackSource, is_super: bool, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<Object> = Self::reduce_load_dictionary_field);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceLoadDictionaryField: reduce_load_dictionary_field(this: *mut Self, object: V<JSReceiver>, receiver: V<Object>, context: V<Context>, frame_state: V<LazyFrameState>, raw_index: usize, name: NameRef, feedback: *const FeedbackSource, is_super: bool, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<Object> = Self::reduce_load_dictionary_field);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceWordBinopDeoptOnOverflow: reduce_word_binop_deopt_on_overflow(this: *mut Self, left: V<Word>, right: V<Word>, frame_state: V<EagerFrameState>, kind: WordBinopDeoptOnOverflowOpKind, rep: WordRepresentation, feedback: FeedbackSource, mode: CheckForMinusZeroMode) -> V<Word> = Self::reduce_word_binop_deopt_on_overflow);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceWordBinopDeoptOnOverflow: reduce_word_binop_deopt_on_overflow(this: *mut Self, left: V<Word>, right: V<Word>, frame_state: V<EagerFrameState>, kind: WordBinopDeoptOnOverflowOpKind, rep: WordRepresentation, feedback: FeedbackSource, mode: CheckForMinusZeroMode) -> V<Word> = Self::reduce_word_binop_deopt_on_overflow);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceBigintBinop: reduce_bigint_binop(this: *mut Self, left: V<BigInt>, right: V<BigInt>, frame_state: V<EagerFrameState>, kind: BigIntBinopOpKind) -> V<BigInt> = Self::reduce_bigint_binop);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceBigintBinop: reduce_bigint_binop(this: *mut Self, left: V<BigInt>, right: V<BigInt>, frame_state: V<EagerFrameState>, kind: BigIntBinopOpKind) -> V<BigInt> = Self::reduce_bigint_binop);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceBigintComparison: reduce_bigint_comparison(this: *mut Self, left: V<BigInt>, right: V<BigInt>, kind: BigIntComparisonOpKind) -> V<Boolean> = Self::reduce_bigint_comparison);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceBigintComparison: reduce_bigint_comparison(this: *mut Self, left: V<BigInt>, right: V<BigInt>, kind: BigIntComparisonOpKind) -> V<Boolean> = Self::reduce_bigint_comparison);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceBigintUnary: reduce_bigint_unary(this: *mut Self, input: V<BigInt>, kind: BigIntUnaryOpKind) -> V<BigInt> = Self::reduce_bigint_unary);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceBigintUnary: reduce_bigint_unary(this: *mut Self, input: V<BigInt>, kind: BigIntUnaryOpKind) -> V<BigInt> = Self::reduce_bigint_unary);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringAt: reduce_string_at(this: *mut Self, string: V<String>, pos: V<Word64>, kind: StringAtOpKind) -> V<Word32> = Self::reduce_string_at);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringAt: reduce_string_at(this: *mut Self, string: V<String>, pos: V<Word64>, kind: StringAtOpKind) -> V<Word32> = Self::reduce_string_at);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringLength: reduce_string_length(this: *mut Self, string: V<String>) -> V<Word32> = Self::reduce_string_length);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringLength: reduce_string_length(this: *mut Self, string: V<String>) -> V<Word32> = Self::reduce_string_length);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTypedArrayLength: reduce_typed_array_length(this: *mut Self, typed_array: V<JSTypedArray>, elements_kind: ElementsKind) -> V<Word64> = Self::reduce_typed_array_length);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTypedArrayLength: reduce_typed_array_length(this: *mut Self, typed_array: V<JSTypedArray>, elements_kind: ElementsKind) -> V<Word64> = Self::reduce_typed_array_length);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringIndexOf: reduce_string_index_of(this: *mut Self, string: V<String>, search: V<String>, position: V<Smi>) -> V<Smi> = Self::reduce_string_index_of);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringIndexOf: reduce_string_index_of(this: *mut Self, string: V<String>, search: V<String>, position: V<Smi>) -> V<Smi> = Self::reduce_string_index_of);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringFromCodePointAt: reduce_string_from_code_point_at(this: *mut Self, string: V<String>, index: V<Word64>) -> V<String> = Self::reduce_string_from_code_point_at);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringFromCodePointAt: reduce_string_from_code_point_at(this: *mut Self, string: V<String>, index: V<Word64>) -> V<String> = Self::reduce_string_from_code_point_at);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringToCaseIntl: reduce_string_to_case_intl(this: *mut Self, string: V<String>, frame_state: V<LazyFrameState>, context: V<Context>, kind: StringToCaseIntlOpKind, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<String> = Self::reduce_string_to_case_intl);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringToCaseIntl: reduce_string_to_case_intl(this: *mut Self, string: V<String>, frame_state: V<LazyFrameState>, context: V<Context>, kind: StringToCaseIntlOpKind, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<String> = Self::reduce_string_to_case_intl);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
rt::forward!(MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure_2<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
rt::forward!(MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringSubstring: reduce_string_substring(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> = Self::reduce_string_substring);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringSubstring: reduce_string_substring(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> = Self::reduce_string_substring);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringSlice: reduce_string_slice(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> = Self::reduce_string_slice);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringSlice: reduce_string_slice(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> = Self::reduce_string_slice);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringConcat: reduce_string_concat(this: *mut Self, length: V<Smi>, left: V<String>, right: V<String>) -> V<String> = Self::reduce_string_concat);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringConcat: reduce_string_concat(this: *mut Self, length: V<Smi>, left: V<String>, right: V<String>) -> V<String> = Self::reduce_string_concat);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringComparison: reduce_string_comparison(this: *mut Self, left: V<String>, right: V<String>, kind: StringComparisonOpKind) -> V<Boolean> = Self::reduce_string_comparison);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringComparison: reduce_string_comparison(this: *mut Self, left: V<String>, right: V<String>, kind: StringComparisonOpKind) -> V<Boolean> = Self::reduce_string_comparison);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringOrOddballStrictEqual: reduce_string_or_oddball_strict_equal(this: *mut Self, left: V<HeapObject>, right: V<HeapObject>) -> V<Boolean> = Self::reduce_string_or_oddball_strict_equal);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringOrOddballStrictEqual: reduce_string_or_oddball_strict_equal(this: *mut Self, left: V<HeapObject>, right: V<HeapObject>) -> V<Boolean> = Self::reduce_string_or_oddball_strict_equal);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStringLocaleCompareIntl: reduce_string_locale_compare_intl(this: *mut Self, locale_compare_fn: V<JSFunction>, receiver: V<Object>, compare_str: V<Object>, locales: V<Union<String, Undefined>>, frame_state: V<LazyFrameState>, context: V<Context>, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<Smi> = Self::reduce_string_locale_compare_intl);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStringLocaleCompareIntl: reduce_string_locale_compare_intl(this: *mut Self, locale_compare_fn: V<JSFunction>, receiver: V<Object>, compare_str: V<Object>, locales: V<Union<String, Undefined>>, frame_state: V<LazyFrameState>, context: V<Context>, lazy_deopt_on_throw: LazyDeoptOnThrow) -> V<Smi> = Self::reduce_string_locale_compare_intl);
#[cfg(feature = "unittests")]
rt::forward!(ReduceStringLocaleCompareIntlClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
rt::forward!(ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as type_traits::Call<V<Word32>, 0>: call(this: *const Self) -> V<Word32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceArgumentsLength: reduce_arguments_length(this: *mut Self, kind: ArgumentsLengthOpKind, formal_parameter_count: i32) -> V<Smi> = Self::reduce_arguments_length);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceArgumentsLength: reduce_arguments_length(this: *mut Self, kind: ArgumentsLengthOpKind, formal_parameter_count: i32) -> V<Smi> = Self::reduce_arguments_length);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceNewArgumentsElements: reduce_new_arguments_elements(this: *mut Self, arguments_count: V<Smi>, type_: CreateArgumentsType, formal_parameter_count: i32) -> V<Object> = Self::reduce_new_arguments_elements);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceNewArgumentsElements: reduce_new_arguments_elements(this: *mut Self, arguments_count: V<Smi>, type_: CreateArgumentsType, formal_parameter_count: i32) -> V<Object> = Self::reduce_new_arguments_elements);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceLoadTypedElement: reduce_load_typed_element(this: *mut Self, buffer: OpIndex, base: V<Object>, external: V<Word64>, index: V<Word64>, array_type: ExternalArrayType) -> V<Any> = Self::reduce_load_typed_element);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceLoadTypedElement: reduce_load_typed_element(this: *mut Self, buffer: OpIndex, base: V<Object>, external: V<Word64>, index: V<Word64>, array_type: ExternalArrayType) -> V<Any> = Self::reduce_load_typed_element);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceLoadStackArgument: reduce_load_stack_argument(this: *mut Self, base: V<Word64>, index: V<Word64>) -> V<Object> = Self::reduce_load_stack_argument);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceLoadStackArgument: reduce_load_stack_argument(this: *mut Self, base: V<Word64>, index: V<Word64>) -> V<Object> = Self::reduce_load_stack_argument);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStoreTypedElement: reduce_store_typed_element(this: *mut Self, buffer: OpIndex, base: V<Object>, external: V<Word64>, index: V<Word64>, value: V<Any>, array_type: ExternalArrayType) -> V<None_> = Self::reduce_store_typed_element);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStoreTypedElement: reduce_store_typed_element(this: *mut Self, buffer: OpIndex, base: V<Object>, external: V<Word64>, index: V<Word64>, value: V<Any>, array_type: ExternalArrayType) -> V<None_> = Self::reduce_store_typed_element);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTransitionAndStoreArrayElement: reduce_transition_and_store_array_element(this: *mut Self, array: V<JSArray>, index: V<Word64>, value: OpIndex, kind: TransitionAndStoreArrayElementOpKind, fast_map: MaybeHandle<Map>, double_map: MaybeHandle<Map>) -> V<None_> = Self::reduce_transition_and_store_array_element);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTransitionAndStoreArrayElement: reduce_transition_and_store_array_element(this: *mut Self, array: V<JSArray>, index: V<Word64>, value: OpIndex, kind: TransitionAndStoreArrayElementOpKind, fast_map: MaybeHandle<Map>, double_map: MaybeHandle<Map>) -> V<None_> = Self::reduce_transition_and_store_array_element);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceCompareMaps: reduce_compare_maps(this: *mut Self, heap_object: V<HeapObject>, map: OptionalV<Map>, maps: *const ZoneCompactSet<MapRef>) -> V<Word32> = Self::reduce_compare_maps);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceCompareMaps: reduce_compare_maps(this: *mut Self, heap_object: V<HeapObject>, map: OptionalV<Map>, maps: *const ZoneCompactSet<MapRef>) -> V<Word32> = Self::reduce_compare_maps);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceCheckMaps: reduce_check_maps(this: *mut Self, heap_object: V<HeapObject>, frame_state: V<EagerFrameState>, map: OptionalV<Map>, maps: *const ZoneCompactSet<MapRef>, flags: CheckMapsFlags, feedback: *const FeedbackSource) -> V<None_> = Self::reduce_check_maps);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceCheckMaps: reduce_check_maps(this: *mut Self, heap_object: V<HeapObject>, frame_state: V<EagerFrameState>, map: OptionalV<Map>, maps: *const ZoneCompactSet<MapRef>, flags: CheckMapsFlags, feedback: *const FeedbackSource) -> V<None_> = Self::reduce_check_maps);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceCheckHomomorphic: reduce_check_homomorphic(this: *mut Self, heap_object: V<Object>, frame_state: V<EagerFrameState>, name: NameRef, homomorphic_array: WeakHomomorphicFixedArrayRef, handler_value: i32, check_heap_object: bool, feedback: *const FeedbackSource) -> V<None_> = Self::reduce_check_homomorphic);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceCheckHomomorphic: reduce_check_homomorphic(this: *mut Self, heap_object: V<Object>, frame_state: V<EagerFrameState>, name: NameRef, homomorphic_array: WeakHomomorphicFixedArrayRef, handler_value: i32, check_heap_object: bool, feedback: *const FeedbackSource) -> V<None_> = Self::reduce_check_homomorphic);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceCheckedClosure: reduce_checked_closure(this: *mut Self, input: V<Object>, frame_state: V<EagerFrameState>, feedback_cell: Handle<FeedbackCell>) -> V<Object> = Self::reduce_checked_closure);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceCheckedClosure: reduce_checked_closure(this: *mut Self, input: V<Object>, frame_state: V<EagerFrameState>, feedback_cell: Handle<FeedbackCell>) -> V<Object> = Self::reduce_checked_closure);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceCheckEqualsInternalizedString: reduce_check_equals_internalized_string(this: *mut Self, expected: V<Object>, value: V<Object>, frame_state: V<EagerFrameState>) -> V<None_> = Self::reduce_check_equals_internalized_string);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceCheckEqualsInternalizedString: reduce_check_equals_internalized_string(this: *mut Self, expected: V<Object>, value: V<Object>, frame_state: V<EagerFrameState>) -> V<None_> = Self::reduce_check_equals_internalized_string);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceLoadMessage: reduce_load_message(this: *mut Self, addr: V<Word64>) -> V<Object> = Self::reduce_load_message);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceLoadMessage: reduce_load_message(this: *mut Self, addr: V<Word64>) -> V<Object> = Self::reduce_load_message);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceStoreMessage: reduce_store_message(this: *mut Self, offset: V<Word64>, object: V<Object>) -> V<None_> = Self::reduce_store_message);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceStoreMessage: reduce_store_message(this: *mut Self, offset: V<Word64>, object: V<Object>) -> V<None_> = Self::reduce_store_message);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceSameValue: reduce_same_value(this: *mut Self, left: V<Object>, right: V<Object>, mode: SameValueOpMode) -> V<Boolean> = Self::reduce_same_value);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceSameValue: reduce_same_value(this: *mut Self, left: V<Object>, right: V<Object>, mode: SameValueOpMode) -> V<Boolean> = Self::reduce_same_value);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceFloat64SameValue: reduce_float64_same_value(this: *mut Self, left: V<Float64>, right: V<Float64>) -> V<Word32> = Self::reduce_float64_same_value);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceFloat64SameValue: reduce_float64_same_value(this: *mut Self, left: V<Float64>, right: V<Float64>) -> V<Word32> = Self::reduce_float64_same_value);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceRuntimeAbort: reduce_runtime_abort(this: *mut Self, reason: AbortReason) -> V<None_> = Self::reduce_runtime_abort);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceRuntimeAbort: reduce_runtime_abort(this: *mut Self, reason: AbortReason) -> V<None_> = Self::reduce_runtime_abort);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceEnsureWritableFastElements: reduce_ensure_writable_fast_elements(this: *mut Self, object: V<Object>, elements: V<Object>) -> V<Object> = Self::reduce_ensure_writable_fast_elements);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceEnsureWritableFastElements: reduce_ensure_writable_fast_elements(this: *mut Self, object: V<Object>, elements: V<Object>) -> V<Object> = Self::reduce_ensure_writable_fast_elements);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceMaybeGrowFastElements: reduce_maybe_grow_fast_elements(this: *mut Self, object: V<Object>, elements: V<Object>, index: V<Word32>, elements_length: V<Word32>, frame_state: V<EagerFrameState>, mode: GrowFastElementsMode, feedback: *const FeedbackSource) -> V<Object> = Self::reduce_maybe_grow_fast_elements);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceMaybeGrowFastElements: reduce_maybe_grow_fast_elements(this: *mut Self, object: V<Object>, elements: V<Object>, index: V<Word32>, elements_length: V<Word32>, frame_state: V<EagerFrameState>, mode: GrowFastElementsMode, feedback: *const FeedbackSource) -> V<Object> = Self::reduce_maybe_grow_fast_elements);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTransitionElementsKind: reduce_transition_elements_kind(this: *mut Self, object: V<HeapObject>, transition: *const ElementsTransition) -> V<None_> = Self::reduce_transition_elements_kind);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTransitionElementsKind: reduce_transition_elements_kind(this: *mut Self, object: V<HeapObject>, transition: *const ElementsTransition) -> V<None_> = Self::reduce_transition_elements_kind);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceTransitionElementsKindOrCheckMap: reduce_transition_elements_kind_or_check_map(this: *mut Self, object: V<HeapObject>, map: V<Map>, frame_state: V<EagerFrameState>, transition: *const ElementsTransitionWithMultipleSources) -> V<None_> = Self::reduce_transition_elements_kind_or_check_map);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceTransitionElementsKindOrCheckMap: reduce_transition_elements_kind_or_check_map(this: *mut Self, object: V<HeapObject>, map: V<Map>, frame_state: V<EagerFrameState>, transition: *const ElementsTransitionWithMultipleSources) -> V<None_> = Self::reduce_transition_elements_kind_or_check_map);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceFindOrderedHashEntry: reduce_find_ordered_hash_entry(this: *mut Self, data_structure: V<Object>, key: OpIndex, kind: FindOrderedHashEntryOpKind) -> OpIndex = Self::reduce_find_ordered_hash_entry);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceFindOrderedHashEntry: reduce_find_ordered_hash_entry(this: *mut Self, data_structure: V<Object>, key: OpIndex, kind: FindOrderedHashEntryOpKind) -> OpIndex = Self::reduce_find_ordered_hash_entry);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceWeakCollectionGet: reduce_weak_collection_get(this: *mut Self, receiver: V<JSWeakCollection>, key: V<Object>) -> V<Object> = Self::reduce_weak_collection_get);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceWeakCollectionGet: reduce_weak_collection_get(this: *mut Self, receiver: V<JSWeakCollection>, key: V<Object>) -> V<Object> = Self::reduce_weak_collection_get);

pub trait SeqTwoByteStringMapConstant: Sized {
    unsafe fn seq_two_byte_string_map_constant(this: *mut Self) -> V<Map>;
}

pub trait AllocateSeqTwoByteStringValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceGetContinuationPreservedEmbedderData<V<Object>, (), (), (), (), (), (), (), ()>: reduce_get_continuation_preserved_embedder_data(this: *mut Self) -> V<Object> = Self::reduce_get_continuation_preserved_embedder_data);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceGetContinuationPreservedEmbedderData<V<Object>, (), (), (), (), (), (), (), ()>: reduce_get_continuation_preserved_embedder_data(this: *mut Self) -> V<Object> = Self::reduce_get_continuation_preserved_embedder_data);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReduceSetContinuationPreservedEmbedderData: reduce_set_continuation_preserved_embedder_data(this: *mut Self, data: V<Object>) -> V<None_> = Self::reduce_set_continuation_preserved_embedder_data);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReduceSetContinuationPreservedEmbedderData: reduce_set_continuation_preserved_embedder_data(this: *mut Self, data: V<Object>) -> V<None_> = Self::reduce_set_continuation_preserved_embedder_data);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>> as ReducePrepareForLoop: reduce_prepare_for_loop(this: *mut Self, frame_state: V<EagerFrameState>, feedback: FeedbackSource) -> V<None_> = Self::reduce_prepare_for_loop);
rt::forward!(MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as ReducePrepareForLoop: reduce_prepare_for_loop(this: *mut Self, frame_state: V<EagerFrameState>, feedback: FeedbackSource) -> V<None_> = Self::reduce_prepare_for_loop);

pub trait Uint32LessThanOrEqual: Sized {
    unsafe fn uint32_less_than_or_equal(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>;
}

pub trait LoadNonArrayBufferElement: Sized {
    unsafe fn load_non_array_buffer_element(
        this: *mut Self,
        object: V<Object>,
        access: *const ElementAccess,
        index: V<Word64>,
    ) -> V<Word32>;
}

pub trait ObjectIsSmi: Sized {
    unsafe fn object_is_smi(this: *mut Self, object: V<Object>) -> V<Word32>;
}

pub trait TaggedEqual: Sized {
    unsafe fn tagged_equal(this: *mut Self, left: V<MaybeObject>, right: V<MaybeObject>) -> V<Word32>;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/machine_lowering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
