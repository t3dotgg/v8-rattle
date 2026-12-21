// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-graph-builder.cc, src/compiler/turboshaft/turbolev-graph-builder.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::smi_values_are32_bits;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{eq_wrap_iter, ne, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_ptr};
use crate::lib::ranges::eq_iterator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleSmiUnion, TupleV};
use crate::lib::unordered_map::{
    UnorderedMapBasicBlockBasicBlock, UnorderedMapBlock, UnorderedMapGeneratorSplitEdge, UnorderedMapOpIndexNodeBase,
    UnorderedMapValueNode, eq,
};
use crate::lib::unordered_set::UnorderedSetBasicBlock;
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::{erase, vector};
use crate::src::api::api::ApiFunction;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::container_utils::index_of;
use crate::src::base::flags::{CheckMapsFlags, Flags};
use crate::src::base::hashing::hash;
use crate::src::base::logging::{check, check_eq, fatal, unimplemented, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1RequiredOptimizationReducer;
use crate::src::base::vector::{
    Vector, vector_of, vector_of_2, vector_of_initializer_list, vector_of_vector, vector_of_with_size,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, ArgvMode, BranchHint, ConvertReceiverMode, CreateArgumentsType,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_UINT32_ARRAY, INVALID_DISPATCH_HANDLE_STATIC, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    ScopeType, SpeculationMode, StubCallMode, TAGGED_SIZE, TAGGED_SIZE_LOG2, TypeofMode, js_parameter_count,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::{CheckForMinusZeroMode, external_array_element_size, get_array_type_from_elements_kind};
use crate::src::compiler::heap_refs::{JSTypedArrayRef, MapRef, SharedFunctionInfoRef, any_map_is_heap_number};
use crate::src::compiler::js_call_reducer::can_inline_js_to_wasm_call;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded, make_ref_handle_object};
use crate::src::compiler::js_inlining::JSInliner;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer, AssemblerTurbolevEarlyLoweringReducer,
    CatchScopeImpl, ConditionWithHint, ControlFlowHelperIfStateTurbolevEarlyLoweringReducer, EmitProjectionReducer,
    Label, LabelBase, LabelBaseLikelyness, LabelBaseSmi, LabelBase_2, ScopedVar,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinCreateFunctionContext, BuiltinFloat64ToString, BuiltinInt32ToString, BuiltinNumberToString,
    BuiltinSmiToString, BuiltinToString, CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT,
    CreateFunctionContextArguments, DetachContextCellArguments, FastNewClosure, FastNewClosureArguments,
    Float64ToStringArguments, Int32ToStringArguments, NumberToStringArguments, SmiToStringArguments, ToObjectArguments,
    ToStringArguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{goto, goto_3, goto_if, goto_if_3, goto_if_not};
use crate::src::compiler::turboshaft::deopt_data::{FrameStateData, FrameStateDataBuilder};
use crate::src::compiler::turboshaft::graph::{Block, INVALID_PREDECESSOR_INDEX_STATIC};
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float, Float32, Float64, LazyFrameState,
    OpIndex, OptionalOpIndex, OptionalV, Untagged, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    BigIntBinopOpKind, BigIntComparisonOpKind, ComparisonOpKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, FloatBinopOpKind, FloatUnaryOpKind, GotoOp, LoadOpKind, MakeTupleOp,
    NewArrayOpKind, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OperationT, PendingLoopPhiOp,
    SelectOpImplementation, StringComparisonOpKind, SupportedOperations, SwitchOpCase, TSCallDescriptor,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq_memory_representation,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    NewClosure, NewClosureArguments, SymbolDescriptiveString, SymbolDescriptiveStringArguments,
    ThrowAccessedUninitializedVariable, ThrowAccessedUninitializedVariableArguments, ThrowCalledNonCallable,
    ThrowCalledNonCallableArguments, ThrowInvalidStringLength, ThrowNotSuperConstructor,
    ThrowNotSuperConstructorArguments, ThrowSuperAlreadyCalledError, ThrowSuperNotCalled,
};
use crate::src::compiler::turboshaft::sidetable::GrowingBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot, Variable,
};
use crate::src::compiler::turboshaft::turbolev_early_lowering_reducer::TurbolevEarlyLoweringReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::ostream::{endl_plain, shl_string_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::diagnostics::code_tracer::StreamScope;
use crate::src::execution::frame_constants::{CommonFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::{MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::get_current_graph_labeller;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertCondition,
    AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole,
    BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue,
    BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue,
    BranchIfJSReceiver, BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue,
    BranchIfTypedArrayBounds, BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable,
    BuiltinContinuationDeoptFrame, BuiltinStringFromCharCode, BuiltinStringPrototypeCharCodeOrCodePointAt,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownApiFunctionMode, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallTargetType,
    CallWithArrayLike, CallWithSpread, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared,
    CheckConstructResult, CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi,
    CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined,
    CheckHomomorphicMap, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi,
    CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructInvokeStubDeoptFrame, ConstructWithSpread, ConversionMode,
    ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure, CreateFastArrayElements,
    CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral,
    CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric, DefineNamedOwnGeneric,
    DeleteProperty, Deopt, DeoptFrame, EagerDeoptInfo, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, FeedbackSlotType, Field, FieldType, Float64Abs, Float64Add, Float64Compare, Float64Constant,
    Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary,
    Float64Ieee754BinaryIeee754Function, Float64Ieee754Unary, Float64Ieee754UnaryIeee754Function, Float64Max,
    Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundKind, Float64RoundToFloat32,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForEachSlotIterationMode,
    ForInNext, ForInPrepare, FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister,
    GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor,
    GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual,
    GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate,
    GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    InlinedArgumentsDeoptFrame, Input, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd,
    Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, InterpretedDeoptFrame, Jump, JumpLoop, LazyDeoptInfo,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberConversionMode, NumberToString, ObjectIsArray, ObjectType, Opcode, Phi, ProcessWasmArgument,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return,
    ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal,
    StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement,
    StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier,
    StringAt, StringConcat, StringEqual, StringEqualInputMode, StringIndexOf, StringLength, StringLocaleCompareIntl,
    StringSlice, StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual,
    TestInstanceOf, TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean,
    ToBooleanLogicalNot, ToName, ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, ValueRepresentation, VarargsNodeTMixinCall, VarargsNodeTMixinCallForwardVarargs,
    VarargsNodeTMixinCallKnownBuiltin, VarargsNodeTMixinCallKnownJSFunction, VarargsNodeTMixinCallRuntime,
    VarargsNodeTMixinConstructForwardVarargs, VirtualObject, VirtualObjectList, WeakMapPrototypeGet, is_constant_node,
};
use crate::src::maglev::maglev_node_type::{NodeType, NodeTypeIsVariant, node_type, node_type_is};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, try_cast_tagged_union};
use crate::src::objects::contexts::{Context, ContextCell, ContextCellState, NativeContext};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size, is_double_elements_kind};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_js_function_with_prototype;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSDataView, JSTypedArray};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalProxy, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Brief, CastTraitsWasmExportedFunctionData, Object, ObjectConversion, print_brief};
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::print_with_os;
use crate::src::objects::union::{MaybeObject, Number, Union, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmInternalFunction, WasmTrustedInstanceData};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapBasicBlockBasicBlock, ZoneUnorderedMap, ZoneUnorderedMapBlock, ZoneUnorderedMapOpIndexNodeBase,
    ZoneUnorderedMapValueNode, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetBasicBlockBasicBlockFlatHashMapPolicy;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevGraphBuildingPhase {
    pub _empty: u8,
}

impl TurbolevGraphBuildingPhase {
    #[inline]
    pub unsafe fn phase_name() -> Ptr<i8> { c"V8.TFTurboshaftTurbolevGraphBuilding".p() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> string_view { string_view::of(c"TurboshaftTurbolevGraphBuilding") }
}

pub unsafe fn machine_type_for(repr: ValueRepresentation) -> MachineType {
    match repr {
        ValueRepresentation::Tagged => MachineType::AnyTagged(),
        ValueRepresentation::Int32 => MachineType::Int32(),
        ValueRepresentation::Uint32 => MachineType::Uint32(),
        ValueRepresentation::IntPtr => MachineType::IntPtr(),
        ValueRepresentation::RawPtr => MachineType::IntPtr(),
        ValueRepresentation::Float64 => MachineType::Float64(),
        ValueRepresentation::HoleyFloat64 => MachineType::HoleyFloat64(),
        ValueRepresentation::None => unreachable!(),
    }
}

/// This reducer tracks the Maglev origin of the Turboshaft blocks that we build
/// during the translation. This is then used when reordering Phi inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockOriginTrackingReducer {
    pub base: TurbolevEarlyLoweringReducer,
    pub maglev_input_block: Ptr<BasicBlock>,
    pub turboshaft_block_origins: GrowingBlockSidetable<Ptr<BasicBlock>>,
    /// {exception_phi_input_table} maps each exception phi's owner register to
    /// the Maglev node that flows into it, tracked per predecessor. It is used
    /// when translating exception phis, which might need to be re-tagged depending
    /// on the Maglev ValueRepresentation of their input (e.g. to distinguish Int32
    /// from Uint32, or Float64 from holey_float64). We can't key this on the
    /// Turboshaft OpIndex of the value, because reducers can collapse Maglev nodes
    /// with distinct representations to a single OpIndex; the Maglev node, on the
    /// other hand, uniquely determines the representation. Because the value can
    /// differ per throwing predecessor, we snapshot the table in lockstep with
    /// block binds (like VariableReducer does for Variables).
    pub exception_phi_input_table: SnapshotTable<Ptr<ValueNode>>,
    pub register_to_exception_phi_input_key: ZoneUnorderedMapValueNode,
    pub block_to_exception_phi_input_snapshot: GrowingBlockSidetable<MaybeSnapshot<Ptr<ValueNode>>>,
    pub exception_phi_input_snapshot_block: Ptr<Block>,
    pub exception_phi_input_predecessors: ZoneVector<SnapshotTableSnapshot<Ptr<ValueNode>>>,
}

rt::derives!(BlockOriginTrackingReducer, base: TurbolevEarlyLoweringReducer);

impl BlockOriginTrackingReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        TurbolevEarlyLoweringReducer::construct(self);
        self.m().maglev_input_block = Ptr::null();
        self.m().turboshaft_block_origins = GrowingBlockSidetable::<Ptr<BasicBlock>>::new(self.asm().phase_zone());
        self.exception_phi_input_table.construct(self.asm().phase_zone());
        self.register_to_exception_phi_input_key.construct(self.asm().phase_zone(), 0);
        self.m().block_to_exception_phi_input_snapshot =
            GrowingBlockSidetable::<MaybeSnapshot<Ptr<ValueNode>>>::new(self.asm().phase_zone());
        self.m().exception_phi_input_snapshot_block = Ptr::null();
        self.m().exception_phi_input_predecessors =
            ZoneVector::<SnapshotTableSnapshot<Ptr<ValueNode>>>::new(self.asm().phase_zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.register_to_exception_phi_input_key.destroy();
        self.exception_phi_input_table.destroy::<32, 32>();
        TurbolevEarlyLoweringReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerTurbolevEarlyLoweringReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn set_maglev_input_block(&self, block: Ptr<BasicBlock>) { self.m().maglev_input_block = block; }

    #[inline]
    pub unsafe fn maglev_input_block(&self) -> Ptr<BasicBlock> { self.maglev_input_block }

    #[inline]
    pub unsafe fn bind(&self, block: Ptr<Block>) {
        VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::bind(self, block);
        // DCHECK_NOT_NULL(maglev_input_block);
        *self.turboshaft_block_origins.index(block.index()).m() = self.maglev_input_block;
        self.start_exception_phi_input_snapshot(block);
    }

    /// Seals the previously bound block's Maglev-node snapshot and starts
    /// {block}'s by resetting the table to its predecessors, so that
    /// get_exception_phi_input resolves the exception-phi input as recorded by
    /// its (single) throwing predecessor.
    #[inline]
    pub unsafe fn start_exception_phi_input_snapshot(&self, block: Ptr<Block>) {
        if !self.exception_phi_input_table.is_sealed() {
            // DCHECK_NOT_NULL(exception_phi_input_snapshot_block);
            self.block_to_exception_phi_input_snapshot
                .index(self.exception_phi_input_snapshot_block.index())
                .set(self.exception_phi_input_table.seal());
        }
        self.exception_phi_input_predecessors.clear();
        let range = block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let pred_snapshot = *self.block_to_exception_phi_input_snapshot.index(pred.index());
            // DCHECK(pred_snapshot.has_value());
            self.exception_phi_input_predecessors.push_back(Ptr::to(&mut pred_snapshot.value()));
            begin.inc();
        }
        // We intentionally don't pass a merge function: get_exception_phi_input
        // is only ever read in a block dominated by a single throwing predecessor,
        // so we never depend on a real merge (for a block with several
        // predecessors, values that diverged since the common ancestor are simply
        // dropped).
        // TODO(dmercadier): avoid tracking a snapshot for every block. We could
        // instead always start a fresh snapshot and, right before
        // insert_tagging_for_phis, seed one with the single throwing predecessor's
        // snapshot.
        self.exception_phi_input_table.start_new_snapshot_no_change_callback(
            vector_of(self.exception_phi_input_predecessors.p()).to_vector(),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        self.m().exception_phi_input_snapshot_block = block;
    }

    #[inline]
    // DCHECK_NOT_NULL(turboshaft_block_origins[block->index()]);
    pub unsafe fn get_maglev_origin(&self, block: Ptr<Block>) -> Ptr<BasicBlock> {
        *self.turboshaft_block_origins.index(block.index())
    }

    #[inline]
    pub unsafe fn set_exception_phi_input(&self, reg: Register, node: Ptr<ValueNode>) {
        if self.asm().generating_unreachable_operations() {
            return;
        }
        self.exception_phi_input_table.set(self.exception_phi_input_key_for(reg), node);
    }

    #[inline]
    pub unsafe fn get_exception_phi_input(&self, reg: Register) -> Ptr<ValueNode> {
        *self.exception_phi_input_table.get(self.exception_phi_input_key_for(reg))
    }

    #[inline]
    pub unsafe fn get_source_position_for(&self, index: OpIndex) -> SourcePosition { SourcePosition::unknown() }

    /// Returns the (lazily created) SnapshotTable key tracking the Maglev node of
    /// {reg}'s exception phi.
    #[inline]
    pub unsafe fn exception_phi_input_key_for(&self, reg: Register) -> SnapshotTableKey<Ptr<ValueNode>, NoKeyData> {
        let mut it =
            UnorderedMapValueNode::find_mut_2(&self.register_to_exception_phi_input_key, Ptr::to(&mut reg.index()));
        if eq(it, UnorderedMapValueNode::end_mut(&self.register_to_exception_phi_input_key)) {
            it = UnorderedMapValueNode::insert_2(
                &self.register_to_exception_phi_input_key,
                Ptr::to(&mut pair::with_u1(reg.index(), self.exception_phi_input_table.new_key::<32>(Ptr::null()))),
            )
            .first;
        }
        it.second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorAnalyzer {
    /// Map from blocks inside loops to the header of said loops.
    pub block_to_header: ZoneAbslFlatHashMapBasicBlockBasicBlock,
    /// Map from jump target to the innermost header they bypass.
    pub block_to_innermost_bypassed_header: UnorderedMapBasicBlockBasicBlock,
    /// Set of headers that are bypassed because of generator resumes.
    pub bypassed_headers: UnorderedSetBasicBlock,
    /// {visit_queue} is used in find_loop_body to store nodes that still need to be
    /// visited. It is an instance variable in order to reuse its memory more
    /// efficiently.
    pub visit_queue: ZoneVector<Ptr<BasicBlock>>,
}

impl GeneratorAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.bypassed_headers.destroy();
        self.block_to_innermost_bypassed_header.destroy_2();
        self.block_to_header.destroy();
    }

    // A document explaning how generators are handled by the translation can be
    // found here:
    //
    //     https://docs.google.com/document/d/1-iFoVuvpIEjA9dtSsOjmKL5vAzzvf0cKI6f4zaObiV8/edit?usp=sharing
    //
    //
    // Because of generator resumes, Maglev graphs can have edges that bypass loop
    // headers. This actually happens everytime a loop contains a `yield`.
    // In Turboshaft, however, the loop header must always dominate every block in
    // the loop, and thus does not allow such edges that bypass the loop header.
    // For instance,
    //
    //     function* foo() {
    //       for (let i = 0; i < 10; i++) {
    //         if (i % 2 == 0) {
    //           yield i;
    //         }
    //       }
    //     }
    //
    // The corresponding Maglev graph will look something like (this is a little
    // bit simplified since details don't matter much for this high level
    // explanation; the drawing in find_loop_header_bypasses below gives a more
    // precise view of what the Maglev graph looks like):
    //
    //                       + 1 ------+
    //                       | Switch  |
    //                       +---------+
    //                        /      \
    //                      /          \      |----------------------|
    //                    /              \    |                      |
    //                  /                 v   v                      |
    //                /              + 2 --------+                   |
    //              /                | Loop      |                   |
    //             |                 +-----------+                   |
    //             |                      |                          |
    //             |                      |                          |
    //             v                      v                          |
    //        + 4 ------+             + 3 --------------+            |
    //        | Resume  |             | Branch(i%2==0)  |            |
    //        +---------+             +-----------------+            |
    //            |                     /        \                   |
    //            |                    /          \                  |
    //            |                   /            \                 |
    //            |             + 5 -------+        |                |
    //            |             | yield i  |        |                |
    //            |             +----------+        |                |
    //            |                                 |                |
    //            |----------------------------|    |                |
    //                                         |    |                |
    //                                         v    v                |
    //                                    + 6 ----------+            |
    //                                    | i++         |            |
    //                                    | backedge    |            |
    //                                    +-------------+            |
    //                                           |                   |
    //                                           |-------------------|
    //
    // In this graph, the edge from block 4 to block 6 bypasses the loop header.
    //
    //
    // Note that it's even possible that the graph contains no forward path from
    // the loop header to the backedge. This happens for instance when the loop
    // body always unconditionally yields. In such cases, the backedge is always
    // reached through the main resume switch. For instance:
    //
    //     function* foo() {
    //       for (let i = 0; i < 10; i++) {
    //         yield i;
    //       }
    //     }
    //
    // Will produce the following graph:
    //
    //                       + 1 ------+
    //                       | Switch  |
    //                       +---------+
    //                        /      \
    //                      /          \      |-------------|
    //                    /              \    |             |
    //                  /                 v   v             |
    //                /              + 2 --------+          |
    //              /                | Loop      |          |
    //             |                 +-----------+          |
    //             |                      |                 |
    //             |                      |                 |
    //             v                      v                 |
    //        + 4 ------+             + 3 -------+          |
    //        | Resume  |             | yield i  |          |
    //        +---------+             +----------+          |
    //             |                                        |
    //             |                                        |
    //             |----------------------------------------|
    //
    //
    // GeneratorAnalyzer finds the loop in the Maglev graph, and finds the
    // generator resume edges that bypass loops headers. The GraphBuilder then
    // uses this information to re-route such edges to loop headers and insert
    // secondary switches. For instance, the graph right above will be transformed
    // to something like this:
    //
    //                       + 1 ------+
    //                       | Switch  |
    //                       +---------+
    //                          |  |
    //                          |  |
    //                          v  v
    //                     + 2 --------+
    //                     | p1 = phi  |
    //                     +-----------+
    //                          |
    //                          |    |-----------------------|
    //                          |    |                       |
    //                          v    v                       |
    //                     + 3 -----------------+            |
    //                     | Loop               |            |
    //                     | p2 = phi(p1,...)   |            |
    //                     +--------------------+            |
    //                           |                           |
    //                           |                           |
    //                           v                           |
    //                     + 4 -----------+                  |
    //                     | Switch(p2)   |                  |
    //                     +--------------+                  |
    //                       /       \                       |
    //                     /           \                     |
    //                   /               \                   |
    //                 v                   v                 |
    //           + 5 --------+        + 6 --------+          |
    //           | Resume    |        | yield i   |          |
    //           +-----------+        +-----------+          |
    //                 |                                     |
    //                 |                                     |
    //                 |-------------------------------------|

    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>) {
        self.block_to_header.construct(phase_zone, 0);
        self.m().block_to_innermost_bypassed_header = UnorderedMapBasicBlockBasicBlock::new();
        self.m().bypassed_headers = UnorderedSetBasicBlock::new();
        self.m().visit_queue = ZoneVector::<Ptr<BasicBlock>>::new(phase_zone);
    }

    #[inline]
    pub unsafe fn analyze(&self, graph: Ptr<Graph>) {
        let it = graph.rbegin();
        while ne(it, graph.rend()) {
            if (*it.deref()).is_loop() {
                self.find_loop_body(it);
            }
            it.inc();
        }
        self.find_loop_header_bypasses(graph);
    }

    #[inline]
    pub unsafe fn jump_bypasses_header(&self, target: Ptr<BasicBlock>) -> bool {
        self.block_to_innermost_bypassed_header.contains(target.p())
    }

    #[inline]
    // DCHECK(jump_bypasses_header(target));
    pub unsafe fn get_innermost_bypassed_header(&self, target: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        *self.block_to_innermost_bypassed_header.index_copy_2(target.p())
    }

    #[inline]
    // DCHECK(header->is_loop());
    pub unsafe fn header_is_bypassed(&self, header: Ptr<BasicBlock>) -> bool {
        self.bypassed_headers.contains(header.p())
    }

    #[inline]
    pub unsafe fn get_loop_header(&self, node: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
        let it = RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::find_mut::<
            Ptr<BasicBlock>,
            map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>,
            (),
        >(&self.block_to_header, node.p());
        if raw_hash_set::ne(
            it.p(),
            Ptr::to(&mut RawHashSetBasicBlockBasicBlockFlatHashMapPolicy::end_mut::<
                map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>,
            >(&self.block_to_header)),
        ) {
            return it.arrow().second;
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn has_header_bypasses(&self) -> bool { !self.bypassed_headers.empty() }

    /// We consider that every block in between the loop header and the backedge
    /// belongs to the loop. This is a little bit more conservative than necessary
    /// and might include blocks that in fact cannot reach the backedge, but it
    /// makes dealing with exception blocks easier (because they have no explicit
    /// predecessors in Maglev).
    #[inline]
    pub unsafe fn find_loop_body(&self, it: reverse_iterator<Ptr<Ptr<BasicBlock>>>) {
        let mut header = *it.deref();
        rt::dcheck!(header.is_loop());
        // Skipping the header, since we consider its loop header to be the
        // header of their outer loop (if any).
        it.dec();
        let mut backedge_block = header.backedge_predecessor();
        if backedge_block == header {
            // This is a 1-block loop. Since headers are part of the outer loop, we
            // have nothing to mark.
            return;
        }
        raw_hash_map::<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy>::insert_or_assign_basic_block(
            &self.block_to_header,
            backedge_block.p(),
            header.p(),
        );
        while *it.deref() != backedge_block {
            let mut curr = *it.deref();
            // Update header iff {curr} doesn't exist as a key. If it does,
            // {curr} is part of an inner loop.
            raw_hash_map::<RawHashSetBasicBlockBasicBlockFlatHashMapPolicy>::try_emplace_basic_block(
                &self.block_to_header,
                curr.p(),
                header.p(),
            );
            it.dec();
        }
    }

    #[inline]
    pub unsafe fn find_loop_header_bypasses(&self, graph: Ptr<Graph>) {
        // As mentioned earlier, Maglev graphs for resumable generator functions
        // always start with a main dispatch switch in the 3rd block:
        //
        //
        //                       + 1 -----------------+
        //                       | InitialValues...   |
        //                       | Jump               |
        //                       +--------------------+
        //                                  |
        //                                  |
        //                                  v
        //                       + 2 --------------------+
        //                       | BranchIfRootConstant  |
        //                       +-----------------------+
        //                          /                  \
        //                         /                     \
        //                        /                        \
        //                       /                           \
        //                      v                              v
        //              + 3 ----------+                  + 4 --------------+
        //              | Load state  |                  | Initial setup   |
        //              | Switch      |                  | return          |
        //              +-------------+                  +-----------------+
        //                /    |    \
        //               /     |     \
        //              v      v      v
        //          Resuming in various places
        //
        //
        //
        // In order to find loop header bypasses, we are looking for cases where
        // the destination of the dispatch switch (= the successors of block 3) are
        // inside a loop.

        let generator_switch_b_lock_index: i32 = 2;
        let generator_switch_block = *graph.blocks().index_mut(generator_switch_b_lock_index as usize);
        // DCHECK(generator_switch_block->control_node()->Is<maglev::Switch>());
        rt::object!(SmallVector<Ptr<BasicBlock>, 2>, mut range = generator_switch_block.successors());
        for target in rt::values(range.begin_mut(), range.end_mut()) {
            let innermost_header = self.get_loop_header(target);
            if !innermost_header.is_null() {
                // This case bypasses a loop header.
                self.record_headers_for_bypass(target, innermost_header);
            }
        }
    }

    #[inline]
    pub unsafe fn record_headers_for_bypass(&self, initial_target: Ptr<BasicBlock>, innermost_header: Ptr<BasicBlock>) {
        *self.block_to_innermost_bypassed_header.index_copy_2(initial_target.p()).m() = innermost_header;
        self.bypassed_headers.insert_copy(innermost_header.p());
        let mut outer_header = self.get_loop_header(innermost_header);
        while !outer_header.is_null() {
            self.bypassed_headers.insert_copy(outer_header.p());
            outer_header = self.get_loop_header(outer_header);
        }
    }
}

#[inline]
pub unsafe fn too_many_arguments_for_call(arguments_count: usize) -> bool {
    let callee_count: i32 = 1;
    let frame_state_count: i32 = 1;
    arguments_count.wrapping_add(callee_count as usize).wrapping_add(frame_state_count as usize) > u16::MAX as usize
}

macro_rules! bailout_if_too_many_arguments_for_call {
    ($this:expr, $count:expr) => {
        if crate::src::compiler::turboshaft::turbolev_graph_builder::too_many_arguments_for_call($count) {
            *$this.bailout.m() = crate::lib::optional::optional_2::from_value(
                crate::src::codegen::bailout_reason::BailoutReason::TooManyArguments,
            );
            return crate::src::maglev::maglev_graph_processor::ProcessResult::Abort;
        }
    };
}
pub(crate) use bailout_if_too_many_arguments_for_call;

// TODO(dmercadier): LazyDeoptOnThrow is currently not very cleanly dealt with.
// In Maglev, it is a property of the ExceptionHandlerInfo, which is use by all
// throwing nodes and is created in a single place
// (MaglevGraphBuilder::AttachExceptionHandlerInfo). However, during the
// translation, we create different kind of calls from different places (Call,
// CallBuiltin_XXX, CallRuntime_XXX), and non-call nodes can also
// LazyDeoptOnThrow (such as generic_binop) and we always have to manually
// remember to pass should_lazy_deopt_on_throw, which is easy to forget, which can
// then easily lead to bugs. A few ideas come to mind:
//
//  - Make should_lazy_deopt_on_throw non-optional on all throwing nodes. This is a
//    bit verbose, but at least we won't forget it.
//
//  - Make ThrowingScope automatically annotate all throwing nodes that are
//    emitted while the scope is active. The Assembler would be doing most of
//    the work: it would have a "LazyDeoptOnThrowScope" or something similar,
//    and any throwing node emitted during this scope would have the
//    LazyDeoptOnThrow property added as needed. All throwing nodes have a
//    {lazy_deopt_on_throw} field defined by THROWING_OP_BOILERPLATE (except
//    calls, but we could add it), so it shouldn't be very hard for the
//    Assembler to deal with this in a unified way.
//    The downside of this approach is that the interaction between this and
//    {current_catch_block} (in particular with nested scopes) might introduce
//    even more complexity and magic in the assembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingNodeProcessor {
    pub data: Ptr<PipelineData>,
    pub temp_zone: Ptr<Zone>,
    pub isolate: Ptr<Isolate>,
    pub local_isolate: Ptr<LocalIsolate>,
    pub broker: Ptr<JSHeapBroker>,
    pub local_factory: Ptr<LocalFactory>,
    pub assembler: AssemblerTurbolevEarlyLoweringReducer,
    pub maglev_compilation_unit: Ptr<MaglevCompilationUnit>,
    pub node_mapping: ZoneUnorderedMapOpIndexNodeBase,
    pub block_mapping: ZoneUnorderedMapBlock,
    pub regs_to_vars: ZoneUnorderedMap<i32, Variable, hash<i32>>,
    pub undefined_value: V<HeapObject>,
    /// The {deduplicator} is used when building frame states containing escaped
    /// objects. It could be a local object in `build_frame_state`, but it's instead
    /// defined here to recycle its memory.
    pub deduplicator: GraphBuildingNodeProcessorDeduplicator,
    /// In Turboshaft, exception blocks start with a catch_block_begin. In Maglev,
    /// there is no such operation, and the exception is instead populated into the
    /// accumulator by the throwing code, and is then loaded in Maglev through an
    /// exception phi. When emitting a Turboshaft exception block, we thus store
    /// the catch_block_begin in {catch_block_begin}, which we then use when trying
    /// to map the exception phi corresponding to the accumulator.
    pub catch_block_begin: V<Object>,
    /// Maglev generator loops can be entered through resume jumps that bypass
    /// their header, while a Turboshaft loop should only have a single forward
    /// edge. For those loops we create an additional Turboshaft block before
    /// (which we record in {loop_single_edge_predecessors}), and jumps to the
    /// loop will instead go to this additional block, which will become the only
    /// forward predecessor of the loop.
    pub loop_single_edge_predecessors: ZoneUnorderedMapBlock,
    /// When we create an additional loop predecessor for such loops, we store the
    /// newly created phis in {loop_phis_first_input}, so that we can then use
    /// them as the first input of the original loop phis.
    /// {loop_phis_first_input_index} is used as an index in
    /// {loop_phis_first_input} in visit_phi so that we know where to find the
    /// first input for the current loop phi.
    pub loop_phis_first_input: SmallVector<OpIndex, 16>,
    /// Those that nothing needs as an object.
    pub elided_arguments_elements: vector<Ptr<ArgumentsElements>, allocator<Ptr<ArgumentsElements>>>,
    pub loop_phis_first_input_index: i32,
    /// Magle doesn't have projections. Instead, after nodes that return multiple
    /// values (currently, only maglev::ForInPrepare and maglev::CallBuiltin for
    /// some builtins), Maglev inserts a GetSecondReturnedValue node, which
    /// basically just binds RETURN_REGISTER1 to a ValueNode. In the
    /// Maglev->Turboshaft translation, when we emit a builtin call with multiple
    /// return values, we set {second_return_value} to the 2nd projection, and
    /// then use it when translating GetSecondReturnedValue.
    pub second_return_value: V<Object>,
    pub generator_analyzer: GeneratorAnalyzer,
    /// {is_visiting_generator_main_switch} is true if the function is a resumable
    /// generator, and the current input block is the main dispatch switch for
    /// resuming the generator.
    pub is_visiting_generator_main_switch: bool,
    /// {on_generator_switch_loop} is true if the current input block is a loop
    /// that used to be bypassed by generator resumes, and thus that needs a
    /// secondary generator dispatch switch.
    pub on_generator_switch_loop: bool,
    /// {header_switch_input} is the value on which secondary generator switches
    /// should switch.
    pub header_switch_input: Variable,
    /// When secondary dispatch switches for generators are created,
    /// {loop_default_generator_value} is used as the default inputs for
    /// {header_switch_input} for edges that weren't manually inserted in the
    /// translation for generators.
    pub loop_default_generator_value: V<Word32>,
    /// If the main generator switch bypasses some loop headers, we'll need to
    /// add an additional predecessor to these loop headers to get rid of the
    /// bypass. If we do so, we'll need a dummy input for the loop Phis, which
    /// we create here.
    pub dummy_object_input: V<Object>,
    pub dummy_word32_input: V<Word32>,
    pub dummy_word64_input: V<Word64>,
    pub dummy_float64_input: V<Float64>,
    /// {maglev_generator_context_node} is the 1st Maglev node that load the
    /// context from the generator. Because of the removal of loop header bypasses,
    /// we can end up using this node in place that's not dominated by the block
    /// defining this node. To fix this problem, when loading the context from the
    /// generator for the 1st time, we set {generator_context}, and in `Map`, we
    /// always check whether we're trying to get the generator context (=
    /// {maglev_generator_context_node}): if so, then we get the value from
    /// {generator_context} instead. Note that {generator_context} is initialized
    /// with a dummy value (NoContextConstant) so that valid Phis get inserted
    /// where needed, but by construction, we'll never actually use this dummy
    /// value.
    pub maglev_generator_context_node: Ptr<NodeBase>,
    pub generator_context: Variable,
    pub pre_loop_generator_blocks: UnorderedMapGeneratorSplitEdge,
    pub native_context: V<NativeContext>,
    pub new_target_param: V<Object>,
    pub predecessor_permutation: SmallVector<i32, 16>,
    pub bailout: Ptr<optional_2<BailoutReason>>,
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.predecessor_permutation.destroy();
        self.pre_loop_generator_blocks.destroy();
        self.generator_analyzer.destroy();
        self.elided_arguments_elements.destroy();
        self.loop_phis_first_input.destroy();
        self.loop_single_edge_predecessors.destroy();
        self.deduplicator.destroy();
        self.regs_to_vars.destroy();
        self.block_mapping.destroy();
        self.node_mapping.destroy();
        self.assembler.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingNodeProcessorDeduplicator {
    pub object_ids: vector<Ptr<VirtualObject>, allocator<Ptr<VirtualObject>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingNodeProcessorDeduplicatorDuplicatedId {
    pub id: u32,
    pub duplicated: bool,
}

impl GraphBuildingNodeProcessorDeduplicator {
    #[inline]
    pub unsafe fn get_duplicated_id(
        &self,
        object: Ptr<VirtualObject>,
    ) -> GraphBuildingNodeProcessorDeduplicatorDuplicatedId {
        rt::dcheck!(!object.is_null());
        // TODO(dmercadier): do better than a linear search here.
        let mut idx: u32 = 0;
        while (idx as usize) < self.object_ids.size() {
            if *self.object_ids.index_mut(idx as usize) == object {
                return GraphBuildingNodeProcessorDeduplicatorDuplicatedId { id: idx, duplicated: true };
            }
            idx = idx.wrapping_add(1);
        }
        self.create_fresh_id(object)
    }

    #[inline]
    pub unsafe fn create_unduplicatable_id(&self) -> GraphBuildingNodeProcessorDeduplicatorDuplicatedId {
        self.create_fresh_id(Ptr::null())
    }

    #[inline]
    pub unsafe fn reset(&self) { self.object_ids.clear(); }

    #[inline]
    pub unsafe fn create_fresh_id(
        &self,
        object: Ptr<VirtualObject>,
    ) -> GraphBuildingNodeProcessorDeduplicatorDuplicatedId {
        let next_id = self.object_ids.size() as u32;
        self.object_ids.push_back_copy(object);
        GraphBuildingNodeProcessorDeduplicatorDuplicatedId { id: next_id, duplicated: false }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphBuildingNodeProcessorSign {
    Signed,
    Unsigned,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingNodeProcessorThrowingScope {
    pub builder: Ptr<GraphBuildingNodeProcessor>,
    pub catch_block: Ptr<BasicBlock>,
}

impl GraphBuildingNodeProcessorThrowingScope {
    // In Maglev, exception handlers have no predecessors, and their Phis are a
    // bit special: they all correspond to interpreter registers, and get
    // eventually initialized with the value that their predecessors have for
    // the corresponding interpreter registers.

    // In Turboshaft, exception handlers have predecessors and contain regular
    // phis. Creating a ThrowingScope takes care of recording in Variables
    // the current value of interpreter registers (right before emitting a node
    // that can throw), and sets the current_catch_block of the Assembler.
    // Throwing operations that are emitted while the scope is active will
    // automatically be wired to the catch handler. Then, when calling
    // Process(Phi) on exception phis (= when processing the catch handler),
    // these Phis will be mapped to the Variable corresponding to their owning
    // intepreter register.

    #[inline]
    pub unsafe fn construct(&self, builder: Ptr<GraphBuildingNodeProcessor>, throwing_node: Ptr<NodeBase>) {
        self.m().builder = builder;
        self.m().catch_block = Ptr::null();
        rt::dcheck!(self.asm().current_catch_block().is_null());
        if !throwing_node.properties().can_throw() {
            return;
        }
        let handler_info = throwing_node.exception_handler_info_mut();
        if !handler_info.has_exception_handler() || handler_info.should_lazy_deopt() {
            return;
        }
        self.m().catch_block = handler_info.catch_block();
        self.asm().set_current_catch_block(self.builder.map(self.catch_block));
        // We now need to prepare recording the inputs for the exception phis of
        // the catch handler.

        if !self.catch_block.has_phi() {
            // Catch handler doesn't have any Phis, no need to do anything else.
            return;
        }
        let interpreted_frame = throwing_node.lazy_deopt_info_mut().get_frame_for_exception_handler(handler_info);
        let compact_frame = interpreted_frame.frame_state();
        let maglev_unit = interpreted_frame.unit();
        self.builder.iter_catch_handler_phis(self.catch_block, {
            let maglev_unit = *maglev_unit;
            move |owner: Register, _: Variable| {
                rt::dcheck!(owner.ne(Register::virtual_accumulator()));
                let mut maglev_value = compact_frame.get_value_of(owner, maglev_unit.p());
                rt::dcheck!(!maglev_value.is_null());
                maglev_value = maglev_value.unwrap_identities();
                let vobj = maglev_value.try_cast::<VirtualObject, { NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>();
                if !vobj.is_null() {
                    maglev_value = vobj.allocation().base.base.base.base.p();
                }
                // DCHECK(!maglev_value->Is<maglev::Identity>());
                // DCHECK(!maglev_value->Is<maglev::VirtualObject>());
                // Record the Maglev node (rather than its Turboshaft OpIndex): the
                // OpIndex can be shared by nodes of distinct representations, but
                // the Maglev node uniquely determines the representation used to
                // re-tag the exception phi. The phi's Turboshaft value is set
                // later, when binding the catch handler, in insert_tagging_for_phis.
                rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer)
                    .set_exception_phi_input(owner, maglev_value);
            }
        });
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Resetting the catch handler. It is always set on a case-by-case basis
        // before emitting a throwing node, so there is no need to "reset the
        // previous catch handler" or something like that, since there is no
        // previous handler (there is a DCHECK in the ThrowingScope constructor
        // checking that the current_catch_block is indeed nullptr when the scope
        // is created).
        self.asm().set_current_catch_block(Ptr::null());
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerTurbolevEarlyLoweringReducer> { self.builder.asm() }
}

impl rt::Destroy for GraphBuildingNodeProcessorThrowingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuildingNodeProcessorThrowingScope) {
        GraphBuildingNodeProcessorThrowingScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorSplitEdge {
    pub pre_loop_dst: Ptr<Block>,
    pub inside_loop_target: Ptr<Block>,
    pub switch_value: i32,
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        graph: Ptr<graph::Graph>,
        temp_zone: Ptr<Zone>,
        maglev_compilation_unit: Ptr<MaglevCompilationUnit>,
        bailout: Ptr<optional_2<BailoutReason>>,
    ) {
        self.m().data = data;
        self.m().temp_zone = temp_zone;
        self.m().isolate = self.data.isolate();
        self.m().local_isolate = self.isolate.as_local_isolate();
        self.m().broker = self.data.broker();
        self.m().local_factory = self.local_isolate.factory();
        self.assembler.construct(data, graph, graph, temp_zone);
        self.m().maglev_compilation_unit = maglev_compilation_unit;
        self.node_mapping.construct(temp_zone, 0);
        self.block_mapping.construct(temp_zone, 0);
        self.regs_to_vars.construct(temp_zone, 0);
        self.m().undefined_value = V::<HeapObject>::new();
        self.m().deduplicator = GraphBuildingNodeProcessorDeduplicator::new();
        self.m().catch_block_begin = V::<Object>::invalid();
        self.loop_single_edge_predecessors.construct(temp_zone, 0);
        self.loop_phis_first_input.construct();
        self.m().elided_arguments_elements = vector::<Ptr<ArgumentsElements>, allocator<Ptr<ArgumentsElements>>>::new();
        self.m().loop_phis_first_input_index = -1;
        self.m().second_return_value = V::<Object>::invalid();
        self.generator_analyzer.construct(temp_zone);
        self.m().is_visiting_generator_main_switch = false;
        self.m().on_generator_switch_loop = false;
        self.m().header_switch_input = Variable::new();
        self.m().loop_default_generator_value = V::<Word32>::invalid();
        self.m().dummy_object_input = V::<Object>::invalid();
        self.m().dummy_word32_input = V::<Word32>::invalid();
        self.m().dummy_word64_input = V::<Word64>::invalid();
        self.m().dummy_float64_input = V::<Float64>::invalid();
        self.m().maglev_generator_context_node = Ptr::null();
        self.m().generator_context = Variable::new();
        self.m().pre_loop_generator_blocks = UnorderedMapGeneratorSplitEdge::new();
        self.m().native_context = V::<NativeContext>::invalid();
        self.m().new_target_param = V::<Object>::invalid();
        self.predecessor_permutation.construct();
        self.m().bailout = bailout;
    }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        for block in rt::values(graph.begin(), graph.end()) {
            UnorderedMapBlock::insert_or_assign::<Block>(
                &self.block_mapping,
                block.p(),
                Ptr::to(&mut if block.is_loop() { self.asm().new_loop_header() } else { self.asm().new_block() }),
            );
        }
        if graph.has_arguments_elements() {
            self.find_elidable_arguments_elements(graph);
        }
        // Constants are not in a block in Maglev but are in Turboshaft. We bind the
        // 1st block now, so that Constants can then be emitted.
        let first_maglev_block = *graph.blocks().front_mut();
        rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer)
            .set_maglev_input_block(first_maglev_block);
        self.asm().bind(*UnorderedMapBlock::index_copy(&self.block_mapping, first_maglev_block.p()));
        // Initializing undefined constant so that we don't need to recreate it too
        // often.
        self.m().undefined_value = V::<HeapObject>::from_v_undefined(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.undefined_value()),
        );
        if self.maglev_compilation_unit.bytecode().incoming_new_target_or_generator_register().is_valid() {
            // The Maglev graph might contain a RegisterInput for
            // JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER later in the graph, which in
            // Turboshaft is represented as a Parameter. We create this Parameter
            // here, because the Instruction Selector tends to be unhappy when
            // Parameters are defined late in the graph.
            let new_target_index =
                Linkage::get_js_call_new_target_param_index(self.maglev_compilation_unit.parameter_count() as i32);
            self.m().new_target_param = V::<Object>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .parameter_register_representation(
                        new_target_index,
                        RegisterRepresentation::tagged(),
                        c"%new.target".p(),
                    ),
            );
        }
        if graph.has_resumable_generator() {
            self.generator_analyzer.analyze(graph);
            self.m().dummy_object_input = V::<Object>::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .smi_zero_constant(),
            );
            self.m().dummy_word32_input =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant_i32(0);
            self.m().dummy_float64_input =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_constant_f64(0.0);
            self.m().header_switch_input = rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .new_variable(RegisterRepresentation::word32().base);
            self.m().loop_default_generator_value =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant_i32(Self::DEFAULT_SWITCH_VAR_VALUE);
            self.m().generator_context = rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .new_loop_invariant_variable(RegisterRepresentation::tagged().base);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .set_variable_stack_bottom_required_optimization_reducer(
                self.generator_context,
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .no_context_constant()
                    .base,
            );
        }
        // Maglev nodes often don't have the NativeContext as input, but instead
        // rely on the MaglevAssembler to provide it during code generation, unlike
        // Turboshaft nodes, which need the NativeContext as an explicit input if
        // they use it. We thus emit a single NativeContext constant here, which we
        // reuse later to construct Turboshaft nodes.
        self.m().native_context =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.broker.target_native_context().object());
        if self.maglev_compilation_unit.is_osr() {
            // Turbolev does not decrement the budget anymore. If we happen to have
            // some budget left from an earlier deopt, we want to make sure we do not
            // get stuck in a lower tier for the whole function. Thus entering
            // turbolev code resets it to 0.
            let feedback_cell =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant(self.maglev_compilation_unit.feedback_cell().object());
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store_field(
                feedback_cell,
                Ptr::to(&mut AccessBuilder::for_feedback_cell_interrupt_budget()),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(0),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        // It can happen that some Maglev loops don't actually loop (the backedge
        // isn't actually reachable). We can't know this when emitting the header in
        // Turboshaft, which means that we still emit the header, but then we never
        // come around to calling FixLoopPhis on it. So, once we've generated the
        // whole Turboshaft graph, we go over all loop headers, and if some turn out
        // to not be headers, we turn them into regular merge blocks (and patch
        // their PendingLoopPhis).
        let range = self.asm().output_graph().blocks_mut();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            let block = begin.deref();
            if block.is_loop() && block.predecessor_count() == 1 {
                self.asm().output_graph().turn_loop_into_merge(block);
            }
            begin.inc();
        }
    }

    /// The Maglev graph for resumable generator functions always has the main
    /// dispatch Switch in the same block.
    #[inline]
    pub unsafe fn is_maglev_main_generator_switch_block(&self, maglev_block: Ptr<BasicBlock>) -> bool {
        if !self.generator_analyzer.has_header_bypasses() {
            return false;
        }
        let main_switch_block_id: i32 = 2;
        let is_main_switch_block = maglev_block.id() == main_switch_block_id as u32;
        // DCHECK_IMPLIES(is_main_switch_block, maglev_block->control_node()->Is<maglev::Switch>());
        is_main_switch_block
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, maglev_block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, maglev_block: Ptr<BasicBlock>) -> BlockProcessResult {
        // Note that it's important to call set_maglev_input_block before calling Bind,
        // so that BlockOriginTrackingReducer::Bind records the correct predecessor
        // for the current block.
        rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).set_maglev_input_block(maglev_block);
        self.m().is_visiting_generator_main_switch = self.is_maglev_main_generator_switch_block(maglev_block);
        let turboshaft_block = self.map(maglev_block);
        if !self.asm().current_block().is_null() {
            // We must be in the first block of the graph, inserted by Turboshaft in
            // PreProcessGraph so that constants can be bound in a block. No need to
            // do anything else: we don't emit a Goto so that the actual 1st block of
            // the Maglev graph gets inlined into this first block of the Turboshaft
            // graph, which, in addition to saving a Goto, saves the need to clone the
            // destination into the current block later, and also ensures that
            // Parameters are always in the 1st block.
            rt::dcheck!(self.asm().output_graph().block_count() == 1);
            rt::dcheck!(maglev_block.id() == 0);
            // DCHECK_EQ(__ current_block(), block_mapping[maglev_block]);
            // maglev_input_block should have been set by calling set_maglev_input_block
            // in PreProcessGraph.
            rt::dcheck!(
                rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).maglev_input_block()
                    == maglev_block
            );
            return BlockProcessResult::Continue;
        }
        if maglev_block.is_loop() && self.generator_analyzer.header_is_bypassed(maglev_block) {
            self.emit_loop_single_predecessor_block(maglev_block);
        }
        if maglev_block.is_exception_handler_block() {
            self.start_exception_block(maglev_block);
            return BlockProcessResult::Continue;
        }
        // set_maglev_input_block should have been called before calling Bind, and the
        // current `maglev_input_block` should thus already be `maglev_block`.
        rt::dcheck!(
            rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).maglev_input_block() == maglev_block
        );
        if !self.asm().bind(turboshaft_block) {
            // The current block is not reachable.
            return BlockProcessResult::Continue;
        }
        if maglev_block.is_loop() {
            // The "permutation" stuff that comes afterwards in this function doesn't
            // apply to loops, since loops always have 2 predecessors in Turboshaft,
            // and in both Turboshaft and Maglev, the backedge is always the last
            // predecessors, so we never need to reorder phi inputs.
            return BlockProcessResult::Continue;
        }
        // Because of edge splitting in Maglev (which happens on Bind rather than on
        // Goto), predecessors in the Maglev graph are not always ordered by their
        // position in the graph (ie, block 4 could be the second predecessor and
        // block 5 the first one). However, since we're processing the graph "in
        // order" (because that's how the maglev GraphProcessor works), predecessors
        // in the Turboshaft graph will be ordered by their position in the graph.
        // Additionally, optimizations during the translation (like constant folding
        // by MachineOptimizationReducer) could change control flow and remove
        // predecessors (by changing a Branch into a Goto for instance).
        // We thus compute in {predecessor_permutation} a map from Maglev
        // predecessor index to Turboshaft predecessor index, and we'll use this
        // later when emitting Phis to reorder their inputs.
        self.predecessor_permutation.clear();
        // We ignore this for exception phis since they have no inputs in Maglev
        // anyways, and in Turboshaft we rely on {regs_to_vars} to populate
        // their inputs (and also, Maglev exception blocks have no
        // predecessors).
        if maglev_block.has_phi() && !maglev_block.is_exception_handler_block() {
            self.compute_predecessor_permutations(maglev_block, turboshaft_block);
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn compute_predecessor_permutations(&self, maglev_block: Ptr<BasicBlock>, turboshaft_block: Ptr<Block>) {
        // When {maglev_block} is a loop, it is one whose header is bypassed by
        // generator resumes, and {turboshaft_block} is the single forward
        // predecessor that emit_loop_single_predecessor_block created for it: the
        // backedge is not one of its predecessors, and its last predecessor is the
        // block gathering the resume edges, which has no Maglev origin.
        let is_loop = maglev_block.is_loop();
        rt::dcheck!(!turboshaft_block.is_loop());
        rt::dcheck!(maglev_block.has_phi());
        rt::dcheck!(turboshaft_block.is_bound());
        rt::dcheck!(self.asm().current_block() == turboshaft_block);
        // Collecting the Maglev predecessors, skipping the backedge for a loop.
        rt::object!(
            SmallVector<Ptr<BasicBlock>, 16>,
            maglev_predecessors = <SmallVector<Ptr<BasicBlock>, 16>>::construct()
        );
        maglev_predecessors.resize(maglev_block.predecessor_count() as usize);
        let mut i: i32 = 0;
        while i < maglev_block.predecessor_count().wrapping_sub(is_loop as i32) {
            *maglev_predecessors.index_mut(i as usize).m() = maglev_block.predecessor_at(i);
            i += 1;
        }
        self.predecessor_permutation.clear();
        self.predecessor_permutation
            .resize_with_initial_value(maglev_block.predecessor_count() as usize, INVALID_PREDECESSOR_INDEX_STATIC.p());
        let mut index = turboshaft_block.predecessor_count().wrapping_sub(1);
        // Iterating predecessors from the end (because it's simpler and more
        // efficient in Turboshaft).
        let range = turboshaft_block.predecessors_iterable();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let pred = begin.deref();
                if is_loop && index == turboshaft_block.predecessor_count().wrapping_sub(1) {
                    // When generator resumes bypass loop headers, we add an additional
                    // predecessor to the header's predecessor (called {pred_for_generator}
                    // in emit_loop_single_predecessor_block). This block doesn't have Maglev
                    // origin, we thus have to skip it here. To compensate,
                    // make_phi_maybe_permute_inputs will take an additional input for these
                    // cases.
                    index = index.wrapping_sub(1);
                    break 'next;
                }
                // Finding out to which Maglev predecessor {pred} corresponds.
                let orig =
                    rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).get_maglev_origin(pred);
                let orig_index = *(*Ptr::to(&mut index_of(maglev_predecessors, orig.p()))).deref_move();
                *self.predecessor_permutation.index_mut(orig_index).m() = index;
                index = index.wrapping_sub(1);
            }
            begin.inc();
        }
        rt::dcheck!(index == -1);
    }

    /// Exceptions Phis are a bit special in Maglev: they have no predecessors, and
    /// get populated on Throw based on values in the FrameState, which can be raw
    /// Int32/Float64. However, they are always Tagged, which means that retagging
    /// happens when they are populated. This can lead to exception Phis having a
    /// mix of tagged and untagged predecessors (the latter would be automatically
    /// retagged). When this happens, we need to manually retag all of the
    /// predecessors of the exception Phis. To do so:
    ///
    ///   - If {block} has a single predecessor, it means that it won't have
    ///     exception "phis" per se, but just values that have to retag.
    ///
    ///   - If {block} has multiple predecessors, then we need to do the retagging
    ///     in the predecessors. It's a bit annoying because we've already bound
    ///     and finalized all of the predecessors by now. So, we create new
    ///     predecessor blocks in which we insert the taggings, patch the old
    ///     predecessors to point to the new ones, and update the predecessors of
    ///     {block}.
    #[inline]
    pub unsafe fn start_exception_block(&self, maglev_catch_handler: Ptr<BasicBlock>) {
        let turboshaft_catch_handler = self.map(maglev_catch_handler);
        if turboshaft_catch_handler.predecessor_count() == 0 {
            // Some Assembler optimizations made this catch handler not be actually
            // reachable.
            return;
        }
        if turboshaft_catch_handler.predecessor_count() == 1 {
            self.start_single_predecessor_exception_block(maglev_catch_handler, turboshaft_catch_handler);
        } else {
            self.start_multi_predecessor_exception_block(maglev_catch_handler, turboshaft_catch_handler);
        }
    }

    #[inline]
    pub unsafe fn start_single_predecessor_exception_block(
        &self,
        maglev_catch_handler: Ptr<BasicBlock>,
        turboshaft_catch_handler: Ptr<Block>,
    ) {
        // Binding the catch handler should always succeed since
        // start_exception_block should have already bailed out if the current block
        // isn't reachable (which is the only reason for which a Bind could fail).
        self.asm().bind_reachable(turboshaft_catch_handler);
        self.m().catch_block_begin =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .catch_block_begin();
        if !maglev_catch_handler.has_phi() {
            return;
        }
        self.insert_tagging_for_phis(maglev_catch_handler);
    }

    /// insert_tagging_for_phis makes sure that all of the inputs of the exception
    /// phis of {maglev_catch_handler} are tagged. If some aren't tagged, it
    /// inserts a tagging node in the current block and updates the corresponding
    /// Variable.
    #[inline]
    pub unsafe fn insert_tagging_for_phis(&self, maglev_catch_handler: Ptr<BasicBlock>) {
        rt::dcheck!(maglev_catch_handler.has_phi());
        self.iter_catch_handler_phis(maglev_catch_handler, move |owner: Register, var: Variable| {
            rt::dcheck!(owner.ne(Register::virtual_accumulator()));
            let maglev_value =
                rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).get_exception_phi_input(owner);
            rt::dcheck!(!maglev_value.is_null());
            let ts_idx = V::<Any>::from_op_index(self.map_node_base(maglev_value.base.base.p(), true));
            match maglev_value.value_representation() {
                ValueRepresentation::Tagged => {
                    // Already tagged, we just forward the value into the phi's Variable.
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(var, ts_idx.base);
                }
                ValueRepresentation::Int32 => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(
                        var,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .convert_int32_to_number(V::cast(ts_idx))
                            .base,
                    );
                }
                ValueRepresentation::Uint32 => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(
                        var,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .convert_uint32_to_number(V::cast(ts_idx))
                            .base,
                    );
                }
                ValueRepresentation::Float64 => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(
                        var,
                        self.float64_to_tagged(V::cast(ts_idx), NumberConversionMode::CanonicalizeSmi).base,
                    );
                }
                ValueRepresentation::HoleyFloat64 => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(
                        var,
                        self.holey_float64_to_tagged(V::cast(ts_idx), NumberConversionMode::CanonicalizeSmi).base,
                    );
                }
                ValueRepresentation::IntPtr => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .set_variable_stack_bottom_required_optimization_reducer(
                        var,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .convert_int_ptr_to_number(V::cast(ts_idx))
                            .base,
                    );
                }
                ValueRepresentation::RawPtr | ValueRepresentation::None => {
                    unreachable!();
                }
            }
        });
    }

    #[inline]
    pub unsafe fn start_multi_predecessor_exception_block(
        &self,
        maglev_catch_handler: Ptr<BasicBlock>,
        turboshaft_catch_handler: Ptr<Block>,
    ) {
        if !maglev_catch_handler.has_phi() {
            // The very simple case: the catch handler didn't have any Phis, we don't
            // have to do anything complex.

            // Binding the catch handler should always succeed since
            // start_exception_block should have already bailed out if the current block
            // isn't reachable (which is the only reason for which a Bind could fail).
            self.asm().bind_reachable(turboshaft_catch_handler);
            self.m().catch_block_begin =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .catch_block_begin();
            return;
        }
        // Inserting the tagging in all of the predecessors.
        rt::object!(SmallVector<Ptr<Block>, 8>, mut predecessors = turboshaft_catch_handler.predecessors());
        turboshaft_catch_handler.reset_all_predecessors();
        rt::object!(SmallVector<V<Object>, 16>, catch_block_begins = <SmallVector<V<Object>, 16>>::construct());
        for predecessor in rt::values(predecessors.begin_mut(), predecessors.end_mut()) {
            // Recording the catch_block_begin of this predecessor.
            let catch_begin = V::<Object>::from_op_index(predecessor.begin());
            // DCHECK(Asm().Get(catch_begin).template Is<CatchBlockBeginOp>());
            catch_block_begins.push_back(catch_begin);
            self.tag_exception_phi_inputs_for_block(predecessor, maglev_catch_handler, turboshaft_catch_handler);
        }
        // Finally binding the catch handler (should always succeeds since
        // start_exception_block bails out if the catch handler isn't reachable).
        self.asm().bind_reachable(turboshaft_catch_handler);
        // We now need to insert a Phi for the CatchBlockBegins of the
        // predecessors (usually, we would just call `__ CatchBlockbegin`, which
        // takes care of creating a Phi node if necessary, but this won't work here,
        // because this mechanisms expects the catch_block_begin to be the 1st
        // instruction of the predecessors, and it isn't the case since the
        // predecessors are now the blocks with the tagging).
        self.m().catch_block_begin =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .phi(Ptr::to(&mut vector_of::<_, V<Object>, SmallVector<V<Object>, 16>>(catch_block_begins)));
    }

    #[inline]
    pub unsafe fn tag_exception_phi_inputs_for_block(
        &self,
        old_block: Ptr<Block>,
        maglev_catch_handler: Ptr<BasicBlock>,
        turboshaft_catch_handler: Ptr<Block>,
    ) {
        rt::dcheck!(maglev_catch_handler.has_phi());
        // We start by patching in-place the predecessors final Goto of {old_block}
        // to jump to a new block (in which we'll insert the tagging).
        let new_block = self.asm().new_block();
        let old_goto = (*old_block.last_operation_mut(self.asm().output_graph())).cast_mut::<GotoOp>();
        rt::dcheck!(old_goto.destination == turboshaft_catch_handler);
        self.asm().output_graph().replace_goto_op(
            self.asm().output_graph().index(old_goto.base.base.base.p()),
            new_block,
            /* is_backedge */ false,
        );
        self.asm().add_predecessor(old_block, new_block, false);
        // Now, we bind the new block and insert the taggings
        self.asm().bind_reachable(new_block);
        self.insert_tagging_for_phis(maglev_catch_handler);
        // Finally, we just go from this block to the catch handler.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .goto(turboshaft_catch_handler);
    }

    #[inline]
    pub unsafe fn emit_loop_single_predecessor_block(&self, maglev_loop_header: Ptr<BasicBlock>) {
        rt::dcheck!(maglev_loop_header.is_loop());
        // DCHECK(pre_loop_generator_blocks.contains(maglev_loop_header));
        // This loop header used to be bypassed by generator resume edges. It will
        // now act as a secondary switch for the generator resumes.
        let generator_preds = self.pre_loop_generator_blocks.index_copy(maglev_loop_header.p());
        // {generator_preds} contains all of the edges that were bypassing this
        // loop header. Rather than adding that many predecessors to the loop
        // header, will create a single predecessor, {pred_for_generator}, to
        // which all of the edges of {generator_preds} will go.
        let pred_for_generator = self.asm().new_block();
        for pred in rt::values(generator_preds.begin_mut().__i, generator_preds.end_mut().__i) {
            self.asm().bind(pred.pre_loop_dst);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .set_variable_stack_bottom_required_optimization_reducer(
                self.header_switch_input,
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant_i32(pred.switch_value)
                    .base,
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .goto(pred_for_generator);
        }
        self.asm().bind(pred_for_generator);
        let switch_var_first_input = V::<Word32>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .get_variable(self.header_switch_input),
        );
        rt::dcheck!(switch_var_first_input.base.valid());
        self.build_jump(maglev_loop_header);
        self.m().on_generator_switch_loop = true;
        // DCHECK(loop_single_edge_predecessors.contains(maglev_loop_header));
        let loop_pred = *UnorderedMapBlock::index_copy(&self.loop_single_edge_predecessors, maglev_loop_header.p());
        self.asm().bind(loop_pred);
        if maglev_loop_header.has_phi() {
            self.compute_predecessor_permutations(maglev_loop_header, loop_pred);
            // Now we need to emit Phis (one per loop phi in {block}, which should
            // contain the same input except for the backedge).
            self.loop_phis_first_input.clear();
            self.m().loop_phis_first_input_index = 0;
            let range = maglev_loop_header.phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                let skip_backedge: i32 = 1;
                let input_count = phi.input_count().wrapping_sub(skip_backedge);
                // Adding an input to the Phis to account for the additional
                // generator-related predecessor.
                let additional_input: V<Any> = match phi.cast::<ValueNode>().value_representation() {
                    ValueRepresentation::Tagged => V::<Any>::from_v_object(self.dummy_object_input),
                    ValueRepresentation::Int32 | ValueRepresentation::Uint32 => {
                        V::<Any>::from_v_word32_word_with_bits(self.dummy_word32_input)
                    }
                    ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => {
                        V::<Any>::from_v_float64(self.dummy_float64_input)
                    }
                    ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                        // Maglev doesn't have int_ptr / RawPtr Phis.
                        unreachable!()
                    }
                };
                self.loop_phis_first_input.push_back(
                    self.make_phi_maybe_permute_inputs(phi.cast(), input_count, OptionalV::from_v(additional_input))
                        .base,
                );
                begin.inc();
            }
        }
        // We now emit the Phi that will be used in the loop's main switch.
        rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct());
        let skip_generator_predecessor: i32 = 1;
        // We insert a default input for all of the non-generator predecessor.
        let input_count_without_generator = loop_pred.predecessor_count().wrapping_sub(skip_generator_predecessor);
        rt::dcheck!(self.loop_default_generator_value.base.valid());
        inputs.insert_usize(
            inputs.begin_mut(),
            input_count_without_generator as usize,
            self.loop_default_generator_value.base.p(),
        );
        // And we insert the "true" input for the generator predecessor (which is
        // {pred_for_generator} above).
        rt::dcheck!(switch_var_first_input.base.valid());
        inputs.push_back(switch_var_first_input.base);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >
        )
        .set_variable_stack_bottom_required_optimization_reducer(
            self.header_switch_input,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).phi_op_index(
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(inputs).to_vector(),
                RegisterRepresentation::word32(),
            ),
        );
        // Actually jumping to the loop.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .goto(self.map(maglev_loop_header));
    }

    #[inline]
    pub unsafe fn post_phi_processing(&self) {
        // Loop headers that are bypassed because of generators need to be turned
        // into secondary generator switches (so as to not be bypassed anymore).
        // Concretely, we split the loop headers in half by inserting a Switch right
        // after the loop phis have been emitted. Here is a visual representation of
        // what's happening:
        //
        // Before:
        //
        //              |         ----------------------------
        //              |         |                          |
        //              |         |                          |
        //              v         v                          |
        //      +------------------------+                   |
        //      | phi_1(...)             |                   |
        //      | ...                    |                   |
        //      | phi_k(...)             |                   |
        //      | <some op 1>            |                   |
        //      | ...                    |                   |
        //      | <some op n>            |                   |
        //      | Branch                 |                   |
        //      +------------------------+                   |
        //                 |                                 |
        //                 |                                 |
        //                 v                                 |
        //
        //
        // After:
        //
        //
        //              |         -----------------------------------
        //              |         |                                 |
        //              |         |                                 |
        //              v         v                                 |
        //      +------------------------+                          |
        //      | phi_1(...)             |                          |
        //      | ...                    |                          |
        //      | phi_k(...)             |                          |
        //      | Switch                 |                          |
        //      +------------------------+                          |
        //        /   |     |      \                                |
        //       /    |     |       \                               |
        //      /     |     |        \                              |
        //     v      v     v         v                             |
        //                        +------------------+              |
        //                        | <some op 1>      |              |
        //                        | ...              |              |
        //                        | <some op n>      |              |
        //                        | Branch           |              |
        //                        +------------------+              |
        //                                 |                        |
        //                                 |                        |
        //                                 v                        |
        //
        //
        // Since `post_phi_processing` is called right after all phis have been
        // emitted, now is thus the time to split the loop header.

        if self.on_generator_switch_loop {
            let maglev_loop_header =
                rt::base_after!(self.asm(), AssemblerData, BlockOriginTrackingReducer).maglev_input_block();
            rt::dcheck!(maglev_loop_header.is_loop());
            let generator_preds = self.pre_loop_generator_blocks.index_copy(maglev_loop_header.p());
            let cases = self.asm().output_graph().graph_zone().allocate_array::<SwitchOpCase>(generator_preds.size());
            let mut i: i32 = 0;
            while (i as u32 as usize) < generator_preds.size() {
                let pred = *generator_preds.index_mut(i as usize);
                *cases.offset(i as isize).m() =
                    SwitchOpCase::new(pred.switch_value, pred.inside_loop_target, BranchHint::None);
                i = i.wrapping_add(1);
            }
            let default_block = self.asm().new_block();
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).switch(
                V::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .get_variable(self.header_switch_input),
                ),
                vector_of_with_size(cases, generator_preds.size()),
                default_block,
                BranchHint::None,
            );
            // We now bind {default_block}. It will contain the rest of the loop
            // header. The MaglevGraphProcessor will continue to visit the header's
            // body as if nothing happened.
            self.asm().bind(default_block);
        }
        self.m().on_generator_switch_loop = false;
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_heap_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant_heap_object(node.object().object()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_root_constant(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_heap_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant_heap_object(
                        make_ref_handle_object(self.broker, node.do_reify(self.local_isolate))
                            .as_heap_object()
                            .object(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_constant(
        &self,
        node: Ptr<Int32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant_i32(node.value()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_constant(
        &self,
        node: Ptr<Uint32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant(node.value()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_constant(
        &self,
        node: Ptr<IntPtrConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word64_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word_ptr_constant(node.value() as usize),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_constant(
        &self,
        node: Ptr<Float64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_constant(node.value()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_constant(
        &self,
        node: Ptr<HoleyFloat64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_constant(node.value()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_constant(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .smi_constant(node.value()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_index_constant(
        &self,
        node: Ptr<TaggedIndexConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tagged_index_constant(node.value().value() as i32),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trusted_constant(
        &self,
        node: Ptr<TrustedConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .trusted_heap_constant(node.object().object()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_initial_value(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let debug_name: Ptr<i8> = Ptr::null();
        let source = node.source();
        let value: V<Object> = if source.is_function_closure() {
            // The function closure is a Parameter rather than an osr_value even when
            // OSR-compiling.
            V::<Object>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .parameter_register_representation(
                        Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                        RegisterRepresentation::tagged(),
                        debug_name,
                    ),
            )
        } else if self.maglev_compilation_unit.is_osr() {
            let index: i32 = if source.is_current_context() {
                Linkage::OSR_CONTEXT_SPILL_SLOT_INDEX
            } else if source.eq(Register::virtual_accumulator()) {
                Linkage::OSR_ACCUMULATOR_REGISTER_INDEX
            } else if source.is_parameter() {
                source.to_parameter_index()
            } else {
                // For registers, recreate the index computed by fill_with_osr_values in
                // BytecodeGraphBuilder.
                source
                    .index()
                    .wrapping_add(UnoptimizedFrameConstants::EXTRA_SLOT_COUNT)
                    .wrapping_add(self.maglev_compilation_unit.parameter_count() as i32)
            };
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .osr_value(index)
        } else {
            let index: i32 = if source.is_current_context() {
                Linkage::get_js_call_context_param_index(self.maglev_compilation_unit.parameter_count() as i32)
            } else {
                source.to_parameter_index()
            };
            V::<Object>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .parameter_register_representation(index, RegisterRepresentation::tagged(), debug_name),
            )
        };
        self.set_map(node.base.base.p(), V::from_v_object(value));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_register_input(
        &self,
        node: Ptr<RegisterInput>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(self.maglev_compilation_unit.bytecode().incoming_new_target_or_generator_register().is_valid());
        // DCHECK_EQ(node->value_input(), JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
        rt::dcheck!(self.new_target_param.base.valid());
        self.set_map(node.base.base.p(), V::from_v_object(self.new_target_param));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        &self,
        node: Ptr<FunctionEntryStackCheck>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .js_function_entry_stack_check(V::from_v_native_context(self.native_context()), frame_state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let input_count = node.input_count();
        let rep = self.register_representation_for(node.cast::<ValueNode>().value_representation());
        if node.is_exception_phi() {
            if node.owner().eq(Register::virtual_accumulator()) {
                rt::dcheck!(self.catch_block_begin.base.valid());
                self.set_map(node.base.base.p(), V::from_v_object(self.catch_block_begin));
            } else {
                let var = *self.regs_to_vars.index(Ptr::to(&mut node.owner().index()));
                self.set_map(
                    node.base.base.p(),
                    V::from_op_index(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            VariableReducer<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >
                        )
                        .get_variable(var),
                    ),
                );
                // {var} won't be used anymore once we've created the mapping from
                // {node} to its value. We thus reset it, in order to avoid Phis being
                // created for {var} at later merge points.
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >
                )
                .set_variable_stack_bottom_required_optimization_reducer(var, V::<Object>::invalid().base);
            }
            return ProcessResult::Continue;
        }
        if self.asm().current_block().is_loop() {
            rt::dcheck!(state.block().is_loop());
            let first_phi_input: OpIndex;
            if self.generator_analyzer.header_is_bypassed(state.block()) {
                // Resume jumps enter this loop without going through its header, so we
                // should have created an intermediate block in Turboshaft, which will
                // be the only predecessor of the Turboshaft loop, and from which we'll
                // find the first input for this loop phi.
                // DCHECK_EQ(loop_phis_first_input.size(), static_cast<size_t>(state.block()->phis()->length_for_test()));
                rt::dcheck!(self.loop_phis_first_input_index >= 0);
                // DCHECK_LT(loop_phis_first_input_index, loop_phis_first_input.size());
                // DCHECK(loop_single_edge_predecessors.contains(state.block()));
                // DCHECK_EQ(loop_single_edge_predecessors[state.block()], __ current_block()->last_predecessor());
                first_phi_input = *self.loop_phis_first_input.index_mut(self.loop_phis_first_input_index as usize);
                self.m().loop_phis_first_input_index = self.loop_phis_first_input_index.wrapping_add(1);
            } else {
                rt::dcheck!(input_count == 2);
                rt::dcheck!(state.block().predecessor_count() == 2);
                // DCHECK(loop_phis_first_input.empty());
                first_phi_input = self.map_input(node.input_mut(0), true);
            }
            self.set_map(
                node.base.base.p(),
                V::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .pending_loop_phi_op_index(first_phi_input, rep),
                ),
            );
        } else {
            self.set_map(
                node.base.base.p(),
                self.make_phi_maybe_permute_inputs(node.cast(), input_count, OptionalV::nullopt()),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn make_phi_maybe_permute_inputs(
        &self,
        maglev_node: Ptr<ValueNode>,
        maglev_input_count: i32,
        additional_input: OptionalV<Any>,
    ) -> V<Any> {
        // DCHECK(!predecessor_permutation.empty());
        rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct());
        // Note that it's important to use `current_block()->predecessor_count()` as
        // the size of {inputs}, because some Maglev predecessors could have been
        // dropped by Turboshaft during the translation (and thus, `input_count`
        // might be too much).
        inputs.resize_with_initial_value(
            self.asm().current_block().predecessor_count() as usize,
            Ptr::to(&mut OpIndex::new()),
        );
        for i in 0..maglev_input_count {
            if *self.predecessor_permutation.index_mut(i as usize) != Block::INVALID_PREDECESSOR_INDEX {
                *inputs.index_mut(*self.predecessor_permutation.index_mut(i as usize) as usize).m() =
                    self.map_phi_input(maglev_node.input_mut(i), *self.predecessor_permutation.index_mut(i as usize));
            }
        }
        if additional_input.has_value() {
            // When a loop header was bypassed by a generator resume, we insert an
            // additional predecessor to the loop, and thus need an additional input
            // for the Phis.
            *inputs.index_mut(inputs.size().wrapping_sub(1)).m() = additional_input.value().base;
        }
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).phi_op_index(
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(inputs).to_vector(),
                self.register_representation_for(maglev_node.value_representation()),
            ),
        )
    }

    #[inline]
    pub unsafe fn process_call(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let function = V::<Object>::from_op_index(self.map_input(node.target_input(), true));
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let builtin: Builtin = match node.target_type() {
            CallTargetType::Any => match node.receiver_mode() {
                ConvertReceiverMode::NullOrUndefined => builtin::Call_ReceiverIsNullOrUndefined,
                ConvertReceiverMode::NotNullOrUndefined => builtin::Call_ReceiverIsNotNullOrUndefined,
                ConvertReceiverMode::Any => builtin::Call_ReceiverIsAny,
            },
            CallTargetType::JSFunction => match node.receiver_mode() {
                ConvertReceiverMode::NullOrUndefined => builtin::CallFunction_ReceiverIsNullOrUndefined,
                ConvertReceiverMode::NotNullOrUndefined => builtin::CallFunction_ReceiverIsNotNullOrUndefined,
                ConvertReceiverMode::Any => builtin::CallFunction_ReceiverIsAny,
            },
        };
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(function.base);
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(node.cast::<VarargsNodeTMixinCall>().num_args())
                .base,
        );
        let range = node.cast::<VarargsNodeTMixinCall>().args();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref_2();
            arguments.push_back(self.map_input(arg, true));
            begin.inc();
        }
        arguments.push_back(context.base);
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.p(),
            self.generate_builtin_call(
                node.base.base.p(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value(node.cast::<VarargsNodeTMixinCall>().num_args()),
            ),
        );
        ProcessResult::Continue
    }

    /// Returns nullptr if not inlining the wrapper. Also outputs trace
    /// information.
    #[inline]
    pub unsafe fn try_inline_wasm_wrapper(
        &self,
        node: Ptr<CallKnownJSFunction>,
        function_data: Tagged<WasmExportedFunctionData>,
        instance_handle: Handle_2<WasmTrustedInstanceData>,
        native_module: Ptr<NativeModule>,
    ) -> Ptr<JSWasmCallParameters> {
        let wasm_function_index = function_data.function_index();
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            let a = shl::<_, 3>(
                shl_2(
                    shl::<_, 51>(t, Ptr::new(rt::literal(b"Considering JS-to-Wasm wrapper for Wasm function [\0"))),
                    wasm_function_index,
                ),
                Ptr::new(rt::literal(b"] \0")),
            );
            rt::temp!(t_2, string);
            JSInliner::wasm_function_name_for_trace(t_2.p(), native_module, wasm_function_index);
            shl::<_, 14>(
                shl_ptr(
                    shl::<_, 12>(shl_string_2(a, t_2.live()), Ptr::new(rt::literal(b" of module \0"))),
                    native_module.module(),
                ),
                Ptr::new(rt::literal(b" for inlining\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        let feedback = *node.feedback_source();
        let speculation_mode = MaglevGraphBuilder::get_speculation_mode(self.broker, feedback);
        if !matches!(speculation_mode, SpeculationMode::AllowSpeculation) {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 56>(t, Ptr::new(rt::literal(b"- not inlining: feedback says we should be conservative\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return Ptr::null();
        }
        let wasm_signature = function_data.internal().sig();
        if !can_inline_js_to_wasm_call(wasm_signature) {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 52>(t, Ptr::new(rt::literal(b"- not inlining: unsupported types in Wasm signature\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            return Ptr::null();
        }
        let wasm_arity = wasm_signature.parameter_count() as i32;
        let js_arity = node.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args();
        // TODO(353475584): The old Turbofan-based inlining also handled
        // mismatched arity by creating the appropriate undefined values.
        // For now, we conservatively inline only if the arguments match.
        if js_arity != wasm_arity {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 64>(
                    t,
                    Ptr::new(rt::literal(b"- not inlining: mismatched JS argument vs. Wasm parameter arity\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Ptr::null();
        }
        sbxcheck_eq!(
            node.expected_parameter_count(),
            js_parameter_count(wasm_arity),
            c"node->expected_parameter_count() == JSParameterCount(wasm_arity)"
        );
        // WasmInJSInliningReducer requires every argument to be wrapped in a
        // ProcessWasmArgument node to provide the caller's eager deopt FrameState.
        for i in 0..wasm_arity {
            sbxcheck!(
                node.cast::<VarargsNodeTMixinCallKnownJSFunction>()
                    .arg(i)
                    .node()
                    .is::<{ NodeBase::OPCODE_OF_PROCESS_WASM_ARGUMENT as u16 }>(),
                c"node->arg(i).node()->Is<maglev::ProcessWasmArgument>()"
            );
        }
        if !self.asm().data().try_set_wasm_instance_for_inlining(native_module.module(), instance_handle) {
            if V8_FLAGS.trace_turbo_inlining.to_value() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 60>(
                    t,
                    Ptr::new(rt::literal(b"- not inlining: already inlining from another Wasm instance\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Ptr::null();
        }
        let shared = node.shared_function_info();
        let wasm_call_params = self.graph_zone().make_js_wasm_call_parameters(
            native_module,
            wasm_function_index,
            shared,
            feedback.p(),
            self.broker.canonical_persistent_handle::<WasmInternalFunction, _, Handle_2<WasmInternalFunction>>(
                function_data.internal(),
            ),
        );
        self.asm().data().set_turbolev_graph_has_inlineable_wasm_calls();
        if V8_FLAGS.trace_turbo_inlining.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 19>(t, Ptr::new(rt::literal(b"- inlining wrapper\0"))).cast::<ostream>().shl(Some(endl_plain));
        }
        wasm_call_params
    }

    #[inline]
    pub unsafe fn process_js_builtin_call_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        builtin: Builtin,
        callee: V<Object>,
        frame_state: V<LazyFrameState>,
    ) -> ProcessResult {
        let actual_parameter_count = js_parameter_count(node.cast::<VarargsNodeTMixinCallKnownBuiltin>().num_args());
        // DCHECK(Builtins::has_js_linkage(builtin));
        sbxcheck!(
            Builtins::IsCompatibleJSBuiltin(builtin, node.expected_parameter_count() as u16),
            c"Builtins::IsCompatibleJSBuiltin(builtin, node->expected_parameter_count())"
        );
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(callee.base);
        arguments.push_back(self.map_input(node.new_target_input(), true));
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(actual_parameter_count)
                .base,
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value())
                .base,
        );
        arguments.push_back(self.map_input(node.receiver_input(), true));
        let mut i: i32 = 0;
        while i < node.cast::<VarargsNodeTMixinCallKnownBuiltin>().num_args() {
            arguments.push_back(self.map_input(node.cast::<VarargsNodeTMixinCallKnownBuiltin>().arg(i), true));
            i += 1;
        }
        // Setting missing arguments to Undefined.
        let mut i = actual_parameter_count;
        while i < node.expected_parameter_count() {
            arguments.push_back(self.undefined_value.base);
            i += 1;
        }
        arguments.push_back(self.map_input(node.context_input(), true));
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.cast(),
            self.generate_builtin_call(
                node.cast(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value_2(actual_parameter_count.max(node.expected_parameter_count())),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_js_builtin_call_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        builtin: Builtin,
        callee: V<Object>,
        frame_state: V<LazyFrameState>,
    ) -> ProcessResult {
        let actual_parameter_count = js_parameter_count(node.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args());
        // DCHECK(Builtins::has_js_linkage(builtin));
        sbxcheck!(
            Builtins::IsCompatibleJSBuiltin(builtin, node.expected_parameter_count() as u16),
            c"Builtins::IsCompatibleJSBuiltin(builtin, node->expected_parameter_count())"
        );
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(callee.base);
        arguments.push_back(self.map_input(node.new_target_input(), true));
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(actual_parameter_count)
                .base,
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value())
                .base,
        );
        arguments.push_back(self.map_input(node.receiver_input(), true));
        let mut i: i32 = 0;
        while i < node.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args() {
            arguments.push_back(self.map_input(node.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(i), true));
            i += 1;
        }
        // Setting missing arguments to Undefined.
        let mut i = actual_parameter_count;
        while i < node.expected_parameter_count() {
            arguments.push_back(self.undefined_value.base);
            i += 1;
        }
        arguments.push_back(self.map_input(node.context_input(), true));
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.cast(),
            self.generate_builtin_call(
                node.cast(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value_2(actual_parameter_count.max(node.expected_parameter_count())),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut wasm_call_params: Ptr<JSWasmCallParameters> = Ptr::null();
        // Reuse can_inline_js_to_wasm_wrapper recorded on the CallKnownJSFunction node,
        // avoiding a TOCTOU race if the JSDispatchTable entry for the target
        // function changes between Maglev graph building and Turbolev graph
        // building.
        if node.can_inline_js_to_wasm_wrapper() {
            // DCHECK(v8_flags.wasm_in_js_inlining_wrapper);
            let shared = node.shared_function_info();
            let mut function_data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged_union::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                shared.object().get_trusted_data(IsolateForSandbox::from_isolate(self.isolate)),
                function_data.p(),
            ) {
                let instance_data = function_data.instance_data();
                let native_module = instance_data.native_module();
                // Keep the instance data (and thus the NativeModule) alive via a GC
                // root.
                let instance_handle = self
                    .broker
                    .canonical_persistent_handle::<WasmTrustedInstanceData, _, Handle_2<WasmTrustedInstanceData>>(
                        instance_data,
                    );
                wasm_call_params = self.try_inline_wasm_wrapper(node, function_data, instance_handle, native_module);
            }
        }
        let callee = V::<Object>::from_op_index(self.map_input(node.target_input(), true));
        let actual_parameter_count = js_parameter_count(node.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args());
        if node.shared_function_info().has_builtin_id() {
            let builtin = node.shared_function_info().builtin_id();
            return self.process_js_builtin_call_call_known_js_function(node, builtin, callee, frame_state);
        } else {
            rt::object!(
                throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p())
            );
            rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
            arguments.push_back(self.map_input(node.receiver_input(), true));
            let mut i: i32 = 0;
            while i < node.cast::<VarargsNodeTMixinCallKnownJSFunction>().num_args() {
                arguments.push_back(self.map_input(node.cast::<VarargsNodeTMixinCallKnownJSFunction>().arg(i), true));
                i += 1;
            }
            // Setting missing arguments to Undefined.
            let mut i = actual_parameter_count;
            while i < node.expected_parameter_count() {
                arguments.push_back(self.undefined_value.base);
                i += 1;
            }
            arguments.push_back(self.map_input(node.new_target_input(), true));
            arguments.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant_i32(actual_parameter_count)
                    .base,
            );
            arguments.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_constant(*PLACEHOLDER_DISPATCH_HANDLE_STATIC.p().value())
                    .base,
            );
            // Load the context from {callee}.
            let context = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_field::<Any>(callee, Ptr::to(&mut AccessBuilder::for_js_function_context()))
                .base;
            arguments.push_back(context);
            let descriptor = Linkage::get_js_call_descriptor_u16(
                self.graph_zone(),
                false,
                actual_parameter_count.max(node.expected_parameter_count()),
                node.expected_parameter_count() as u16,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
            let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node.base.base.p());
            bailout_if_too_many_arguments_for_call!(self, arguments.size());
            self.set_map(
                node.base.base.p(),
                V::<Any>::from_v_any_or_none(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .call_lazy_frame_state::<AnyOrNone>(
                        V::cast(callee),
                        OptionalV::from_v(frame_state),
                        vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                        TSCallDescriptor::create(
                            descriptor,
                            CanThrow::new(true),
                            lazy_deopt_on_throw,
                            self.graph_zone(),
                            wasm_call_params,
                        ),
                        OpEffects::new().can_call_anything(),
                    ),
                ),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let callee = V::<Object>::from_op_index(self.map_input(node.target_input(), true));
        let builtin = node.builtin_id();
        self.process_js_builtin_call_call_known_builtin(node, builtin, callee, frame_state)
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        &self,
        node: Ptr<CallKnownApiFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        if node.inline_builtin() {
            // DCHECK(v8_flags.maglev_inline_api_calls);
            // TODO(dmercadier, 40912714, 42203760): The flag maglev_inline_api_calls
            // is currently experimental, and it's not clear at this point if it will
            // even become non-experimental, so we currently don't support it in the
            // Maglev->Turboshaft translation. Note that a quick-fix would be to treat
            // NoProfilingInlined like NoProfiling, although this would be slower
            // than desired.
            unimplemented!();
        }
        let target = V::<Object>::from_v_heap_object(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant_heap_object(node.function_template_info().as_heap_object().object()),
        );
        let mut function = ApiFunction::new(node.function_template_info().callback(self.broker));
        let function_ref = ExternalReference::create_api_function(function.p(), ExternalReferenceType::DIRECT_API_CALL);
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .external_constant(function_ref),
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(node.num_args())
                .base,
        );
        arguments.push_back(target.base);
        arguments.push_back(self.map_input(node.receiver_input(), true));
        let range = node.args();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref_2();
            arguments.push_back(self.map_input(arg, true));
            begin.inc();
        }
        arguments.push_back(self.native_context().base);
        let builtin: Builtin = match node.mode() {
            CallKnownApiFunctionMode::NoProfiling => builtin::CallApiCallbackOptimizedNoProfiling,
            CallKnownApiFunctionMode::NoProfilingInlined => {
                // Handled earlier when checking `node->inline_builtin()`.
                unreachable!()
            }
            CallKnownApiFunctionMode::Generic => builtin::CallApiCallbackOptimized,
        };
        // implicit receiver
        let stack_arg_count = node.num_args().wrapping_add(1);
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value_2(stack_arg_count),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn generate_builtin_call(
        &self,
        node: Ptr<NodeBase>,
        builtin: Builtin,
        frame_state: OptionalV<LazyFrameState>,
        arguments: Vector<OpIndex>,
        stack_arg_count: optional_2<i32>,
    ) -> V<Any> {
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node));
        // DCHECK(!too_many_arguments_for_call(arguments.size()));
        let callable = Builtins::CallableFor(self.isolate, builtin);
        let descriptor = callable.descriptor();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph_zone(),
            descriptor.p(),
            if stack_arg_count.has_value() {
                *stack_arg_count.value_mut()
            } else {
                descriptor.get_stack_parameter_count()
            },
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.valid() {
                CallDescriptorFlag::NeedsFrameState
            } else {
                CallDescriptorFlag::NoFlags
            }),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let stub_code = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .heap_constant(callable.code());
        let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .call_lazy_frame_state::<Any>(
                V::<CallTarget>::from_v_code(stub_code),
                frame_state,
                vector_of_vector(arguments),
                TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    lazy_deopt_on_throw,
                    self.graph_zone(),
                    Ptr::null(),
                ),
                OpEffects::new().can_call_anything(),
            )
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node.builtin() == builtin::ResumeGeneratorTrampoline_WithCatch {
            return self.resume_generator_with_catch(node);
        }
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        let mut i: i32 = 0;
        while i < node.input_count_without_context() {
            arguments.push_back(self.map_input(node.input_mut(i), true));
            i += 1;
        }
        if node.has_feedback() {
            let feedback_slot: V<Any> = match node.slot_type() {
                FeedbackSlotType::TaggedIndex => V::<Any>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tagged_index_constant(node.feedback().index()),
                ),
                FeedbackSlotType::Smi => V::<Any>::from_v_word64_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word_ptr_constant(node.feedback().index() as usize),
                ),
            };
            arguments.push_back(feedback_slot.base);
            arguments.push_back(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant(node.feedback().vector)
                    .base,
            );
        }
        let descriptor = Builtins::CallInterfaceDescriptorFor(node.builtin());
        if descriptor.has_context_parameter() {
            arguments.push_back(self.map_input(node.context_input(), true));
        }
        let mut stack_arg_count = node.input_count_without_context().wrapping_sub(node.inputs_in_register_count());
        if node.has_feedback() {
            // We might need to take the feedback slot and vector into account for
            // {stack_arg_count}. There are three possibilities:
            // 1. Feedback slot and vector are in register.
            // 2. Feedback slot is in register and vector is on stack.
            // 3. Feedback slot and vector are on stack.
            let slot_index = node.input_count_without_context();
            let vector_index = slot_index.wrapping_add(1);
            if vector_index < descriptor.get_register_parameter_count() {
                // stack_arg_count is already correct.
            } else if vector_index == descriptor.get_register_parameter_count() {
                // feedback vector is on the stack
                stack_arg_count = stack_arg_count.wrapping_add(1);
            } else {
                // feedback slot and vector on the stack
                stack_arg_count = stack_arg_count.wrapping_add(2);
            }
        }
        bailout_if_too_many_arguments_for_call!(self, arguments.size());
        let call_idx = self.generate_builtin_call(
            node.base.base.p(),
            node.builtin(),
            OptionalV::from_v(frame_state),
            vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
            optional_2::from_value_2(stack_arg_count),
        );
        self.set_map_maybe_multi_return(node.base.base.p(), call_idx);
        ProcessResult::Continue
    }

    /// ResumeGeneratorTrampoline_WithCatch closes the generator if it throws.
    /// Maglev needs a builtin for that, since the exception handlers in its graph
    /// are those of the bytecode. Here, the catch is a block of the function, so
    /// that there is no other frame between the generator and the function that
    /// resumes it.
    #[inline]
    pub unsafe fn resume_generator_with_catch(&self, node: Ptr<CallBuiltin>) -> ProcessResult {
        // If the function is deoptimized while the generator runs, then the
        // continuation in this frame state is the catch.
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::dcheck!(node.input_count_without_context() == 2);
        let value = self.map_input_as::<Object>(node.input_mut(0), true);
        let generator = self.map_input_as::<JSGeneratorObject>(node.input_mut(1), true);
        let context = self.map_input_as::<Context>(node.context_input(), true);
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p()));
        let if_exception = self.asm().new_block();
        let done = self.asm().new_block();
        let result: V<Any> = {
            let _catch_scope =
                rt::scoped(CatchScopeImpl::<AssemblerTurbolevEarlyLoweringReducer>::new(self.asm(), if_exception));
            let callable = Builtins::CallableFor(self.isolate, builtin::ResumeGeneratorTrampoline);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph_zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            V::<Any>::from_v_any_or_none(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .call_lazy_frame_state::<AnyOrNone>(
                        V::<CallTarget>::from_v_code(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .heap_constant(callable.code()),
                        ),
                        OptionalV::from_v(frame_state),
                        vector_of_initializer_list(initializer_list::of(&[value.base, generator.base, context.base])),
                        TSCallDescriptor::create(
                            call_descriptor,
                            CanThrow::new(true),
                            LazyDeoptOnThrow::new(false),
                            self.graph_zone(),
                            Ptr::null(),
                        ),
                        OpEffects::new().can_call_anything(),
                    ),
            )
        };
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).goto(done);
        if self.asm().bind(if_exception) {
            let exception =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .catch_block_begin();
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
                generator.base,
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .smi_constant(Smi::from_int(JSGeneratorObject::GENERATOR_CLOSED))
                    .base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_signed(),
                WriteBarrierKind::NoWriteBarrier,
                offset_of!(JSGeneratorObject, continuation) as i32,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
            // This goes to the exception handler of {node}, if there is one.
            let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node.base.base.p());
            let call_descriptor = Linkage::get_runtime_call_descriptor(
                self.graph_zone(),
                FunctionId::ReThrow,
                1,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                lazy_deopt_on_throw,
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .call_lazy_frame_state::<AnyOrNone>(
                    V::<CallTarget>::from_v_code(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .c_entry_stub_constant(self.isolate, 1, ArgvMode::Stack, false),
                    ),
                    OptionalV::from_v(frame_state),
                    vector_of_initializer_list(initializer_list::of(&[
                        exception.base,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .external_constant(ExternalReference::create_function_id(FunctionId::ReThrow)),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_constant_i32(1)
                            .base,
                        context.base,
                    ])),
                    TSCallDescriptor::create(
                        call_descriptor,
                        CanThrow::new(true),
                        lazy_deopt_on_throw,
                        self.graph_zone(),
                        Ptr::null(),
                    ),
                    OpEffects::new().can_call_anything(),
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        }
        if self.asm().bind(done) {
            self.set_map(node.base.base.p(), result);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_runtime(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p()));
        let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node.base.base.p());
        let c_entry_stub = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .c_entry_stub_constant(self.isolate, node.return_count(), ArgvMode::Stack, false);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.graph_zone(),
            node.function_id(),
            node.cast::<VarargsNodeTMixinCallRuntime>().num_args(),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            lazy_deopt_on_throw,
        );
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        let mut i: i32 = 0;
        while i < node.cast::<VarargsNodeTMixinCallRuntime>().num_args() {
            arguments.push_back(self.map_input(node.cast::<VarargsNodeTMixinCallRuntime>().arg(i), true));
            i += 1;
        }
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .external_constant(ExternalReference::create_function_id(node.function_id())),
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(node.cast::<VarargsNodeTMixinCallRuntime>().num_args())
                .base,
        );
        arguments.push_back(self.map_input(node.context_input(), true));
        let mut frame_state = OptionalV::<LazyFrameState>::nullopt();
        if call_descriptor.needs_frame_state() {
            let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
            if !_maybe_frame_state.has_value() {
                // DCHECK(bailout->has_value());
                return ProcessResult::Abort;
            }
            let frame_state_value = _maybe_frame_state.value();
            frame_state = OptionalV::from_v(frame_state_value);
        }
        // DCHECK_IMPLIES(lazy_deopt_on_throw, frame_state.has_value());
        bailout_if_too_many_arguments_for_call!(self, arguments.size());
        let call_idx = V::<Any>::from_v_any_or_none(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .call_lazy_frame_state::<AnyOrNone>(
                    V::<CallTarget>::from_v_code(c_entry_stub),
                    frame_state,
                    vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                    TSCallDescriptor::create(
                        call_descriptor,
                        CanThrow::new(true),
                        lazy_deopt_on_throw,
                        self.graph_zone(),
                        Ptr::null(),
                    ),
                    OpEffects::new().can_call_anything(),
                ),
        );
        self.set_map_maybe_multi_return(node.base.base.p(), call_idx);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p());
        let c_entry_stub = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .c_entry_stub_constant(self.isolate, 1, ArgvMode::Stack, false);
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.graph_zone(),
            node.runtime_function(),
            if node.has_input() { 1 } else { 0 },
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            lazy_deopt_on_throw,
        );
        let mut frame_state = OptionalV::<LazyFrameState>::nullopt();
        if call_descriptor.needs_frame_state() {
            let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
            if !_maybe_frame_state.has_value() {
                // DCHECK(bailout->has_value());
                return ProcessResult::Abort;
            }
            let frame_state_value = _maybe_frame_state.value();
            frame_state = OptionalV::from_v(frame_state_value);
        }
        // DCHECK_IMPLIES(lazy_deopt_on_throw, frame_state.has_value());
        rt::object!(SmallVector<OpIndex, 4>, arguments = <SmallVector<OpIndex, 4>>::construct());
        if node.has_input() {
            arguments.push_back(self.map_input(node.value_input(), true));
        }
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .external_constant(ExternalReference::create_function_id(node.runtime_function())),
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(if node.has_input() { 1 } else { 0 })
                .base,
        );
        arguments.push_back(self.native_context().base);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .call_lazy_frame_state::<AnyOrNone>(
                V::<CallTarget>::from_v_code(c_entry_stub),
                frame_state,
                vector_of::<_, OpIndex, SmallVector<OpIndex, 4>>(arguments).to_vector(),
                TSCallDescriptor::create(
                    call_descriptor,
                    CanThrow::new(true),
                    lazy_deopt_on_throw,
                    self.graph_zone(),
                    Ptr::null(),
                ),
                OpEffects::new().can_call_anything(),
            );
        // Throw is a block terminator in Maglev but not in Turboshaft (because it's
        // hard to make it one in Turboshaft because it's not a Machine-level
        // operation), so we insert an Unreachable to end the current block here.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.p())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        self.root_equal(node.value_input(), RootIndex::TdzHoleValue),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                if !_maybe_frame_state.has_value() {
                    // DCHECK(bailout->has_value());
                    return ProcessResult::Abort;
                }
                let frame_state = _maybe_frame_state.value();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<ThrowAccessedUninitializedVariable, ThrowAccessedUninitializedVariableArguments, Any, { ThrowAccessedUninitializedVariable::FUNCTION as i32 }, { ThrowAccessedUninitializedVariable::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut ThrowAccessedUninitializedVariableArguments { object: V::from_v_name(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).heap_constant(node.name().object())) }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.p()));
                // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                // However, before doing so, runtime_abort should be changed so that 1)
                // it's a block terminator and 2) it doesn't call the runtime when
                // v8_flags.trap_on_abort is true.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .unreachable();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        &self,
        node: Ptr<ThrowIfNotSuperConstructor>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.p())
        );
        let constructor = V::<HeapObject>::from_op_index(self.map_input(node.constructor_input(), true));
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_map_field(V::from_v_heap_object(constructor), SharedFlag::new(false));
        let bitfield = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_bitwise_and(
                                <ConstOrV<Word32, u32>>::from_v(bitfield),
                                <ConstOrV<Word32, u32>>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                            ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                if !_maybe_frame_state.has_value() {
                    // DCHECK(bailout->has_value());
                    return ProcessResult::Abort;
                }
                let frame_state = _maybe_frame_state.value();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<ThrowNotSuperConstructor, _, Any, { ThrowNotSuperConstructor::FUNCTION as i32 }, { ThrowNotSuperConstructor::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut ThrowNotSuperConstructorArguments { constructor: V::from_v_heap_object(constructor), function: V::from_op_index(self.map_input(node.function_input(), true)) }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.p()));
                // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                // However, before doing so, runtime_abort should be changed so that 1)
                // it's a block terminator and 2) it doesn't call the runtime when
                // v8_flags.trap_on_abort is true.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .unreachable();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        &self,
        node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.p())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .root_equal(
                                V::<Object>::from_op_index(self.map_input(node.value_input(), true)),
                                RootIndex::TdzHoleValue,
                                self.isolate,
                            ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                if !_maybe_frame_state.has_value() {
                    // DCHECK(bailout->has_value());
                    return ProcessResult::Abort;
                }
                let frame_state = _maybe_frame_state.value();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state_no_arguments::<ThrowSuperAlreadyCalledError, { ThrowSuperAlreadyCalledError::FUNCTION as i32 }, { ThrowSuperAlreadyCalledError::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut NoArguments { _empty: 0 }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.p()));
                // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                // However, before doing so, runtime_abort should be changed so that 1)
                // it's a block terminator and 2) it doesn't call the runtime when
                // v8_flags.trap_on_abort is true.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .unreachable();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        &self,
        node: Ptr<ThrowSuperNotCalledIfTdzHole>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.p())
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .root_equal(
                                V::<Object>::from_op_index(self.map_input(node.value_input(), true)),
                                RootIndex::TdzHoleValue,
                                self.isolate,
                            ),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                if !_maybe_frame_state.has_value() {
                    // DCHECK(bailout->has_value());
                    return ProcessResult::Abort;
                }
                let frame_state = _maybe_frame_state.value();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state_no_arguments::<ThrowSuperNotCalled, { ThrowSuperNotCalled::FUNCTION as i32 }, { ThrowSuperNotCalled::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut NoArguments { _empty: 0 }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.p()));
                // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                // However, before doing so, runtime_abort should be changed so that 1)
                // it's a block terminator and 2) it doesn't call the runtime when
                // v8_flags.trap_on_abort is true.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .unreachable();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        &self,
        node: Ptr<ThrowIfNotCallable>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.p())
        );
        let value = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .object_is_callable(value),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                if !_maybe_frame_state.has_value() {
                    // DCHECK(bailout->has_value());
                    return ProcessResult::Abort;
                }
                let frame_state = _maybe_frame_state.value();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<ThrowCalledNonCallable, _, Any, { ThrowCalledNonCallable::FUNCTION as i32 }, { ThrowCalledNonCallable::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut ThrowCalledNonCallableArguments { value }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.p()));
                // TODO(dmercadier): use runtime_abort here instead of Unreachable.
                // However, before doing so, runtime_abort should be changed so that 1)
                // it's a block terminator and 2) it doesn't call the runtime when
                // v8_flags.trap_on_abort is true.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .unreachable();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        &self,
        node: Ptr<CreateFunctionContext>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let scope_info = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .heap_constant(node.scope_info().object());
        if matches!(node.scope_type(), ScopeType::FUNCTION_SCOPE) {
            self.set_map(node.base.base.base.base.base.base.p(), V::from_v_context(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin_lazy_frame_state_context::<BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextFunction }>, _, Context, { BuiltinCreateFunctionContext::<{ builtin::FastNewFunctionContextFunction }>::FUNCTION_FAST_NEW_FUNCTION_CONTEXT_FUNCTION }, { CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut CreateFunctionContextArguments::<{ builtin::FastNewFunctionContextFunction }> { scope_info, slots: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).word32_constant(node.slot_count()) }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()))));
        } else {
            rt::dcheck!(matches!(node.scope_type(), ScopeType::EVAL_SCOPE));
            self.set_map(node.base.base.base.base.base.base.p(), V::from_v_context(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin_lazy_frame_state_context::<BuiltinCreateFunctionContext<{ builtin::FastNewFunctionContextEval }>, _, Context, { BuiltinCreateFunctionContext::<{ builtin::FastNewFunctionContextEval }>::FUNCTION_FAST_NEW_FUNCTION_CONTEXT_EVAL }, { CREATE_FUNCTION_CONTEXT_CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut CreateFunctionContextArguments::<{ builtin::FastNewFunctionContextEval }> { scope_info, slots: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).word32_constant(node.slot_count()) }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()))));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        &self,
        node: Ptr<FastCreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let closure = self.try_inline_create_closure(node);
        if closure.has_value() {
            self.set_map(node.base.base.base.base.base.base.p(), V::from_v_js_function(closure.value()));
            return ProcessResult::Continue;
        }
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let shared_function_info =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.shared_function_info().object());
        let feedback_cell =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback_cell().object());
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_js_function(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin_lazy_frame_state_context::<FastNewClosure, _, JSFunction, { FastNewClosure::FUNCTION }, { FastNewClosure::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut FastNewClosureArguments { shared_function_info, feedback_cell }), LazyDeoptOnThrow::new(false))));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_closure(
        &self,
        node: Ptr<CreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let shared_function_info =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.shared_function_info().object());
        let feedback_cell =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback_cell().object());
        let closure = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime::<NewClosure, _, JSFunction, { NewClosure::FUNCTION as i32 }, { NewClosure::CAN_TRIGGER_LAZY_DEOPT }, ()>(context, Ptr::to(&mut NewClosureArguments { shared_function_info, feedback_cell }));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_js_function(closure));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let function = V::<Object>::from_op_index(self.map_input(node.target_input(), true));
        let receiver = V::<Object>::from_op_index(self.map_input(node.receiver_input(), true));
        let arguments_list = V::<Object>::from_op_index(self.map_input(node.arguments_list_input(), true));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .call_builtin_call_with_array_like(
                        self.isolate,
                        self.graph_zone(),
                        frame_state,
                        context,
                        receiver,
                        function,
                        arguments_list,
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        &self,
        node: Ptr<CallWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let function = V::<Object>::from_op_index(self.map_input(node.target_input(), true));
        let spread = V::<Object>::from_op_index(self.map_input(node.spread(), true));
        rt::object!(SmallVector<V<Object>, 16>, arguments_no_spread = <SmallVector<V<Object>, 16>>::construct());
        let range = node.args_no_spread();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref();
            arguments_no_spread.push_back(V::<Object>::from_op_index(self.map_input(arg, true)));
            begin.inc();
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .call_builtin_call_with_spread(
                        self.isolate,
                        self.graph_zone(),
                        frame_state,
                        context,
                        function,
                        node.num_args_no_spread(),
                        spread,
                        vector_of::<_, _, SmallVector<V<Object>, 16>>(arguments_no_spread),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        &self,
        node: Ptr<CallForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p()));
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let function = V::<JSFunction>::from_op_index(self.map_input(node.target_input(), true));
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        rt::object!(SmallVector<V<Object>, 16>, arguments = <SmallVector<V<Object>, 16>>::construct());
        let range = node.cast::<VarargsNodeTMixinCallForwardVarargs>().args();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref_2();
            arguments.push_back(V::<Object>::from_op_index(self.map_input(arg, true)));
            begin.inc();
        }
        // DCHECK_EQ(node->num_args(), arguments.size());
        let builtin: Builtin = match node.target_type() {
            CallTargetType::JSFunction => builtin::CallFunctionForwardVarargs,
            CallTargetType::Any => builtin::CallForwardVarargs,
        };
        let call = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .call_builtin_call_forward_varargs(
                self.isolate,
                self.graph_zone(),
                builtin,
                frame_state,
                context,
                function,
                node.cast::<VarargsNodeTMixinCallForwardVarargs>().num_args(),
                node.start_index(),
                vector_of::<_, _, SmallVector<V<Object>, 16>>(arguments),
                self.should_lazy_deopt_on_throw(node.base.base.p()),
            );
        self.set_map(node.base.base.p(), V::from_v_object(call));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(self.map_input(node.target_input(), true));
        arguments.push_back(self.map_input(node.new_target_input(), true));
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(node.num_args())
                .base,
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word_ptr_constant(node.feedback().index() as usize)
                .base,
        );
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
        );
        let range = node.args();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref_2();
            arguments.push_back(self.map_input(arg, true));
            begin.inc();
        }
        arguments.push_back(self.map_input(node.context_input(), true));
        // Construct_WithFeedback can't be called from Turboshaft when stack
        // alignment is enforced, because of the stack alignment requirements:
        // the feedback vector is dropped by Construct_WithFeedback while the other
        // arguments are passed through to Construct. As a result, when the feedback
        // vector is pushed on the stack, it should be padded to 16-bytes, but there
        // is no way to express this in Turboshaft.
        // Anyways, long-term we'll want to feedback-specialize Construct in the
        // frontend (ie, probably in Maglev), so we don't really need to adapt
        // Turboshaft to be able to call Construct_WithFeedback when stack alignment
        // is enforced.
        let stack_arg_count = node.num_args().wrapping_add(FEEDBACK_VECTOR);
        let builtin = builtin::Construct_WithFeedback;
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value_2(stack_arg_count),
            ),
        );
        ProcessResult::Continue
    }
}

/// Construct_WithFeedback can't be called from Turboshaft when stack
/// alignment is enforced, because of the stack alignment requirements:
/// the feedback vector is dropped by Construct_WithFeedback while the other
/// arguments are passed through to Construct. As a result, when the feedback
/// vector is pushed on the stack, it should be padded to 16-bytes, but there
/// is no way to express this in Turboshaft.
/// Anyways, long-term we'll want to feedback-specialize Construct in the
/// frontend (ie, probably in Maglev), so we don't really need to adapt
/// Turboshaft to be able to call Construct_WithFeedback when stack alignment
/// is enforced.
pub const FEEDBACK_VECTOR: i32 = 1;

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn process_construct_with_spread(
        &self,
        node: Ptr<ConstructWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
        arguments.push_back(self.map_input(node.target_input(), true));
        arguments.push_back(self.map_input(node.new_target_input(), true));
        arguments.push_back(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_constant_i32(node.num_args_no_spread())
                .base,
        );
        arguments.push_back(self.map_input(node.spread(), true));
        let range = node.args_no_spread();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref();
            arguments.push_back(self.map_input(arg, true));
            begin.inc();
        }
        arguments.push_back(self.map_input(node.context_input(), true));
        if too_many_arguments_for_call(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::ConstructWithSpread,
                OptionalV::from_v(frame_state),
                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                optional_2::from_value(node.num_args_no_spread()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        &self,
        node: Ptr<ConstructForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p()));
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let target = V::<JSFunction>::from_op_index(self.map_input(node.target_input(), true));
        let new_target = V::<JSFunction>::from_op_index(self.map_input(node.new_target_input(), true));
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        rt::object!(SmallVector<V<Object>, 16>, arguments = <SmallVector<V<Object>, 16>>::construct());
        let range = node.cast::<VarargsNodeTMixinConstructForwardVarargs>().args();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let arg = begin.deref_2();
            arguments.push_back(V::<Object>::from_op_index(self.map_input(arg, true)));
            begin.inc();
        }
        // DCHECK_EQ(node->num_args(), arguments.size());
        let builtin: Builtin = match node.target_type() {
            CallTargetType::JSFunction => builtin::ConstructFunctionForwardVarargs,
            CallTargetType::Any => builtin::ConstructForwardVarargs,
        };
        let call = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .call_builtin_construct_forward_varargs(
                self.isolate,
                self.graph_zone(),
                builtin,
                frame_state,
                context,
                target,
                new_target,
                node.cast::<VarargsNodeTMixinConstructForwardVarargs>().num_args(),
                node.start_index(),
                vector_of::<_, _, SmallVector<V<Object>, 16>>(arguments),
                self.should_lazy_deopt_on_throw(node.base.base.p()),
            );
        self.set_map(node.base.base.p(), V::from_v_object(call));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_construct_result(
        &self,
        node: Ptr<CheckConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).check_construct_result(
                    V::from_op_index(self.map_input(node.construct_result_input(), true)),
                    V::from_op_index(self.map_input(node.implicit_receiver_input(), true)),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        &self,
        node: Ptr<CheckDerivedConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let construct_result = V::<Object>::from_op_index(self.map_input(node.construct_result_input(), true));
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).check_derived_construct_result(
            construct_result,
            frame_state,
            self.native_context(),
            self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
        );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(construct_result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        &self,
        node: Ptr<SetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 6] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.key_input(), true),
            self.map_input(node.value_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::KeyedStoreIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        &self,
        node: Ptr<GetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.key_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::KeyedLoadIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        &self,
        node: Ptr<SetNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 6] = [
            self.map_input(node.object_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            self.map_input(node.value_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::StoreIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        &self,
        node: Ptr<LoadNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            self.map_input(node.object_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::LoadIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        &self,
        node: Ptr<LoadDictionaryField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let object = V::<JSReceiver>::from_op_index(self.map_input(node.object_input(), true));
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let dictionary_index = InternalIndex::new(node.dictionary_index() as usize);
        let feedback = node.feedback();
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_dictionary_field(
                object,
                V::from_op_index(self.map_input(node.receiver_input(), true)),
                context,
                frame_state,
                dictionary_index.raw_value(),
                node.name(),
                feedback,
                node.is_super(),
                self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
            );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        &self,
        node: Ptr<LoadNamedFromSuperGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 6] = [
            self.map_input(node.receiver_input(), true),
            self.map_input(node.lookup_start_object_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::LoadSuperIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_global(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 4] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        let builtin: Builtin = match node.typeof_mode() {
            TypeofMode::Inside => builtin::LoadGlobalICInsideTypeof,
            TypeofMode::NotInside => builtin::LoadGlobalIC,
        };
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_global(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            self.map_input(node.value_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::StoreGlobalIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        &self,
        node: Ptr<DefineKeyedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 7] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.key_input(), true),
            self.map_input(node.value_input(), true),
            self.map_input(node.flags_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::DefineKeyedOwnIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        &self,
        node: Ptr<DefineNamedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 6] = [
            self.map_input(node.object_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.name().object())
                .base,
            self.map_input(node.value_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                if node.in_literal() { builtin::DefineNamedOwnInLiteralIC } else { builtin::DefineNamedOwnIC },
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_iterator(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            self.map_input(node.receiver_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.load_slot()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.call_slot()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback())
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.p(),
            self.generate_builtin_call(
                node.base.base.p(),
                builtin::GetIteratorWithFeedback,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        &self,
        node: Ptr<CreateShallowObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.boilerplate_descriptor().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.flags()))
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::CreateShallowObjectLiteral,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        &self,
        node: Ptr<CreateShallowArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant_heap_object(node.constant_elements().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.flags()))
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::CreateShallowArrayLiteral,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        &self,
        node: Ptr<StoreInArrayLiteralGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 6] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.name_input(), true),
            self.map_input(node.value_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::StoreInArrayLiteralIC,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        &self,
        node: Ptr<MapPrototypeGet>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let table = V::<Object>::from_op_index(self.map_input(node.table_input(), true));
        let key = V::<Smi>::from_op_index(self.map_input(node.key_input(), true));
        let entry = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .find_ordered_hash_map_entry(table, key);
        rt::object!(ScopedVar<Object, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Object, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Object>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), V::<Object>::from_v_heap_object(self.undefined_value)));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .tagged_equal(
                                V::<MaybeObject>::from_v_smi(entry),
                                V::<MaybeObject>::from_v_smi(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .smi_constant(Smi::from_int(-1)),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<V<Object>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .load_element(
                            table,
                            Ptr::to(&mut AccessBuilderTS::for_ordered_hash_map_entry_value()),
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_int32_to_int_ptr(ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .untag_smi(entry),
                            )),
                        ),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get_int32_key(
        &self,
        node: Ptr<MapPrototypeGetInt32Key>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let table = V::<Object>::from_op_index(self.map_input(node.table_input(), true));
        let key = V::<Word32>::from_op_index(self.map_input(node.key_input(), true));
        let entry = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .find_ordered_hash_map_entry_for_int32_key(table, key);
        rt::object!(ScopedVar<Object, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Object, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Object>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), V::<Object>::from_v_heap_object(self.undefined_value)));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .truncate_word_ptr_to_word32(ConstOrV::<
                                        Word64,
                                        usize,
                                        optional_2<usize>,
                                    >::from_v(
                                        entry
                                    )),
                                ),
                                <ConstOrV<Word32, u32>>::new(u32::MAX),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<V<Object>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .load_element(table, Ptr::to(&mut AccessBuilderTS::for_ordered_hash_map_entry_value()), entry),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        &self,
        node: Ptr<SetPrototypeHas>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let table = V::<Object>::from_op_index(self.map_input(node.table_input(), true));
        let key = V::<Smi>::from_op_index(self.map_input(node.key_input(), true));
        let entry = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .find_ordered_hash_set_entry(table, key);
        rt::object!(ScopedVar<Object, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Object, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Object>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), V::<Object>::from_v_true(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).heap_constant(self.local_factory.true_value()))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .tagged_equal(
                                V::<MaybeObject>::from_v_smi(entry),
                                V::<MaybeObject>::from_v_smi(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .smi_constant(Smi::from_int(-1)),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<V<Object>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(V::<Object>::from_v_false(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(self.local_factory.false_value()),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        &self,
        node: Ptr<WeakMapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let receiver = V::<JSWeakCollection>::from_op_index(self.map_input(node.receiver_input(), true));
        let key = V::<Object>::from_op_index(self.map_input(node.key_input(), true));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .weak_collection_get(receiver, key),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_slice(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult {
        let string = V::<String>::from_op_index(self.map_input(node.string_input(), true));
        let start = V::<Word32>::from_op_index(self.map_input(node.start_index_input(), true));
        let end = V::<Word32>::from_op_index(self.map_input(node.end_index_input(), true));
        let slice = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .string_slice(string, start, end);
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(slice));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_substring(
        &self,
        node: Ptr<StringSubstring>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let string = V::<String>::from_op_index(self.map_input(node.string_input(), true));
        let from = V::<Word32>::from_op_index(self.map_input(node.from_input(), true));
        let to = V::<Word32>::from_op_index(self.map_input(node.to_input(), true));
        let substring = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .string_substring(string, from, to);
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(substring));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        &self,
        node: Ptr<ObjectIsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let lazy_deopt_on_throw = self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p());
        let is_array = rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).object_is_array(
            V::from_op_index(self.map_input(node.value_input(), true)),
            frame_state,
            self.native_context(),
            lazy_deopt_on_throw,
        );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_boolean(is_array));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_process_wasm_argument(
        &self,
        node: Ptr<ProcessWasmArgument>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // ProcessWasmArgument is an identity node emitted by the Maglev graph
        // builder for arguments to JS-to-Wasm wrapper calls. It carries an eager
        // deopt frame state (pre-call checkpoint) that the
        // wasm-in-js-inlining reducer uses for conversion builtins.
        let value = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        // DCHECK(v8_flags.wasm_in_js_inlining_wrapper);
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .process_wasm_argument(value, frame_state),
            ),
        );
        // Ensure WasmInJSInliningPhase runs to strip ProcessWasmArgumentOp
        // even when the corresponding Call lacks js_wasm_call_parameters
        // (e.g. because speculation was disallowed for that call site).
        self.asm().data().set_turbolev_graph_has_inlineable_wasm_calls();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        &self,
        node: Ptr<TestInstanceOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 3] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.callable_input(), true),
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::InstanceOf,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_delete_property(
        &self,
        node: Ptr<DeleteProperty>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 4] = [
            self.map_input(node.object_input(), true),
            self.map_input(node.key_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.mode() as i32))
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.p(),
            self.generate_builtin_call(
                node.base.base.p(),
                builtin::DeleteProperty,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_name(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 2] =
            [self.map_input(node.value_input(), true), self.map_input(node.context_input(), true)];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::ToName,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        &self,
        node: Ptr<CreateRegExpLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.pattern().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.flags()))
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::CreateRegExpLiteral,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        &self,
        node: Ptr<GetTemplateObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.shared_function_info().object())
                .base,
            self.map_input(node.description_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word_ptr_constant(node.feedback().index() as usize)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::GetTemplateObject,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        &self,
        node: Ptr<CreateObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.boilerplate_descriptor().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.flags()))
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::CreateObjectFromSlowBoilerplate,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_fast_array_elements(
        &self,
        node: Ptr<CreateFastArrayElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let length = V::<Word32>::from_op_index(self.map_input(node.length_input(), true));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::<Any>::from_v_fixed_array_union(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).new_array(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_int32_to_int_ptr(ConstOrV::from_v(length)),
                    NewArrayOpKind::Object,
                    node.allocation_type(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_new_cons_string(
        &self,
        node: Ptr<NewConsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_cons_string(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .new_cons_string(
                        V::from_op_index(self.map_input(node.length_input(), true)),
                        V::from_op_index(self.map_input(node.first_input(), true)),
                        V::from_op_index(self.map_input(node.second_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        &self,
        node: Ptr<CreateArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 5] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant_heap_object(node.constant_elements().object())
                .base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(node.flags()))
                .base,
            self.native_context().base,
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::CreateArrayFromSlowBoilerplate,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut arguments: [OpIndex; 4] = [
            self.map_input(node.enumerator_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .tagged_index_constant(node.feedback().index()),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        let call = self.generate_builtin_call(
            node.base.base.base.base.base.base.p(),
            builtin::ForInPrepare,
            OptionalV::nullopt(),
            vector_of_2(arguments.p()).to_vector(),
            optional_2::from_nullopt_t(NULLOPT),
        );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .projection_any(call, 0, RegisterRepresentation::tagged()),
        );
        self.m().second_return_value = V::<Object>::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .projection_any(call, 1, RegisterRepresentation::tagged()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_next(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 7] = [
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word_ptr_constant(node.feedback().index() as usize)
                .base,
            self.map_input(node.receiver_input(), true),
            self.map_input(node.cache_array_input(), true),
            self.map_input(node.cache_type_input(), true),
            self.map_input(node.cache_index_input(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.feedback().vector)
                .base,
            self.map_input(node.context_input(), true),
        ];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::ForInNext,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(&self, node: Ptr<FulfillPromise>, p2: Ptr<ProcessingState>) -> ProcessResult {
        let mut arguments: [OpIndex; 3] = [
            self.map_input(node.promise_input(), true),
            self.map_input(node.value_input(), true),
            self.native_context().base,
        ];
        let no_frame_state = OptionalV::<LazyFrameState> {
            base: OptionalOpIndex { base: OpIndex { offset: u32::MAX } },
            _of: PhantomData,
        };
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.p(),
                builtin::FulfillPromise,
                no_frame_state,
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_smi(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .object_is_smi(V::from_op_index(self.map_input(node.value_input(), true))),
                frame_state,
                DeoptimizeReason::NotASmi,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        &self,
        node: Ptr<CheckInt32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.deopt_if_int32_is_not_smi(
            node.value_input(),
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_uint32_is_smi(
        &self,
        node: Ptr<CheckUint32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint32_less_than_or_equal(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(Smi::MAX_VALUE as u32),
                    ),
                frame_state,
                DeoptimizeReason::NotASmi,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int_ptr_is_smi(
        &self,
        node: Ptr<CheckIntPtrIsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint_ptr_less_than_or_equal(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(Smi::MAX_VALUE as usize),
                    ),
                frame_state,
                DeoptimizeReason::NotASmi,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        // TODO(388844115): Rename the int_ptr in Maglev to make it clear it's
        // non-negative.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_check_float64_is_smi(
        &self,
        node: Ptr<CheckFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let w32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        if !smi_values_are32_bits() {
            self.deopt_if_int32_is_not_smi_word32(
                w32,
                frame_state,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_check_holey_float64_is_smi(
        &self,
        node: Ptr<CheckHoleyFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let w32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        if !smi_values_are32_bits() {
            self.deopt_if_int32_is_not_smi_word32(
                w32,
                frame_state,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_number(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        let check: V<Word32> = if matches!(node.mode(), ObjectConversion::ToNumeric) {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .object_is_number_or_bigint(input)
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .object_is_number(input)
        };
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                check,
                frame_state,
                DeoptimizeReason::NotANumber,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_heap_object(
        &self,
        node: Ptr<CheckHeapObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .object_is_smi(V::from_op_index(self.map_input(node.value_input(), true))),
                frame_state,
                DeoptimizeReason::Smi,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_int32(
        &self,
        node: Ptr<CheckedNumberToInt32>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, value = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(input),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                value.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .untag_smi(V::cast(input)),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_heap_number_map_2(V::from_v_map(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .load_map_field(input, SharedFlag::new(false)),
                            )),
                        frame_state,
                        DeoptimizeReason::NotInt32,
                        NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    );
                value.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_float64_to_int32_or_deopt(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .load_heap_number_value(V::cast(input)),
                            frame_state,
                            CheckForMinusZeroMode::CheckForMinusZero,
                            *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        ),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            value.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn check_maps(
        &self,
        receiver_input: V<Object>,
        frame_state: V<EagerFrameState>,
        object_map: OptionalV<Map>,
        feedback: Ptr<FeedbackSource>,
        maps: Ptr<ZoneCompactSet<MapRef>>,
        check_heap_object: bool,
        flags: CheckMapsFlags,
    ) {
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if check_heap_object {
            let is_smi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .is_smi(receiver_input)
                .base;
            if any_map_is_heap_number(maps) {
                // Smis count as matching the HeapNumber map, so we're done.
                goto_if!(
                    self,
                    ConditionWithHint::new_op_index(is_smi, BranchHint::None),
                    done,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                );
            } else {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        V::from_op_index(is_smi),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).check_maps(
            V::cast(receiver_input),
            frame_state,
            object_map,
            *maps,
            flags,
            *feedback,
        );
        if done.has_incoming_jump() {
            goto_3!(self, done, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
                .parts();
        }
    }

    #[inline]
    pub unsafe fn process_check_maps(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.check_maps(
            V::from_op_index(self.map_input(node.receiver_input(), true)),
            frame_state,
            OptionalV::new(),
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            Ptr::to(&mut (*node.maps()).clone(self.graph_zone())),
            matches!(node.check_type(), CheckType::CheckHeapObject),
            CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        &self,
        node: Ptr<CheckHomomorphicMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let object = V::<HeapObject>::from_op_index(self.map_input(node.object_input(), true));
        let length = *Ptr::to(&mut node.homomorphic_array().length()).value_move();
        check_eq!(
            length,
            V8_FLAGS.homomorphic_ic_count.to_value(),
            c"length == static_cast<uint32_t>(v8_flags.homomorphic_ic_count)"
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).check_homomorphic(
            object,
            frame_state,
            node.name(),
            node.homomorphic_array(),
            node.handler_value(),
            matches!(node.check_type(), CheckType::CheckHeapObject),
            *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_already_loaded_map(
        &self,
        node: Ptr<CheckMapsWithAlreadyLoadedMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.check_maps(
            V::from_op_index(self.map_input(node.receiver_input(), true)),
            frame_state,
            OptionalV::from_index_op_index(self.map_input(node.map_input(), true)),
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            Ptr::to(&mut (*node.maps()).clone(self.graph_zone())),
            /* check_heap_object */ false,
            CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.check_maps(
            V::from_op_index(self.map_input(node.receiver_input(), true)),
            frame_state,
            OptionalV::new(),
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            Ptr::to(&mut (*node.maps()).clone(self.graph_zone())),
            matches!(node.check_type(), CheckType::CheckHeapObject),
            CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstance),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.check_maps(
            V::from_op_index(self.map_input(node.receiver_input(), true)),
            frame_state,
            OptionalV::new(),
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            Ptr::to(&mut (*node.maps()).clone(self.graph_zone())),
            matches!(node.check_type(), CheckType::CheckHeapObject),
            CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstanceAndDeopt),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_map(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).migrate_map_if_needed(
                    V::from_op_index(self.map_input(node.receiver_input(), true)),
                    V::from_op_index(self.map_input(node.map_input(), true)),
                    frame_state,
                    NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tagged_equal(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        V::from_v_heap_object(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .heap_constant_heap_object(node.value().object()),
                        ),
                    ),
                frame_state,
                node.deoptimize_reason(),
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_int32(
        &self,
        node: Ptr<CheckValueEqualsInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_equal(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(node.value() as u32),
                    ),
                frame_state,
                node.deoptimize_reason(),
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_float64_same_value(
        &self,
        node: Ptr<CheckFloat64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_same_value(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Float64, f64>>::new(node.value().get_scalar()),
                    ),
                frame_state,
                node.deoptimize_reason(),
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input_assumptions: ObjectIsOpInputAssumptions = if matches!(node.check_type(), CheckType::CheckHeapObject) {
            ObjectIsOpInputAssumptions::None
        } else {
            ObjectIsOpInputAssumptions::HeapObject
        };
        let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .object_is(
                V::from_op_index(self.map_input(node.receiver_input(), true)),
                ObjectIsOpKind::String,
                input_assumptions,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                check,
                frame_state,
                DeoptimizeReason::NotAString,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input_assumptions: ObjectIsOpInputAssumptions = if matches!(node.check_type(), CheckType::CheckHeapObject) {
            ObjectIsOpInputAssumptions::None
        } else {
            ObjectIsOpInputAssumptions::HeapObject
        };
        let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .object_is(
                V::from_op_index(self.map_input(node.receiver_input(), true)),
                ObjectIsOpKind::StringOrStringWrapper,
                input_assumptions,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                check,
                frame_state,
                DeoptimizeReason::NotAStringOrStringWrapper,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_oddball(
        &self,
        node: Ptr<CheckStringOrOddball>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input_assumptions: ObjectIsOpInputAssumptions = if matches!(node.check_type(), CheckType::CheckHeapObject) {
            ObjectIsOpInputAssumptions::None
        } else {
            ObjectIsOpInputAssumptions::HeapObject
        };
        let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .object_is(
                V::from_op_index(self.map_input(node.receiver_input(), true)),
                ObjectIsOpKind::StringOrOddball,
                input_assumptions,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                check,
                frame_state,
                DeoptimizeReason::NotAStringOrOddball,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_symbol(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let input_assumptions: ObjectIsOpInputAssumptions = if matches!(node.check_type(), CheckType::CheckHeapObject) {
            ObjectIsOpInputAssumptions::None
        } else {
            ObjectIsOpInputAssumptions::HeapObject
        };
        let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .object_is(
                V::from_op_index(self.map_input(node.receiver_input(), true)),
                ObjectIsOpKind::Symbol,
                input_assumptions,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                check,
                frame_state,
                DeoptimizeReason::NotASymbol,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        &self,
        node: Ptr<CheckInstanceType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).check_instance_type(
            V::from_op_index(self.map_input(node.value_input(), true)),
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            node.first_instance_type(),
            node.last_instance_type(),
            !matches!(node.check_type(), CheckType::OmitHeapObjectCheck),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_dynamic_value(
        &self,
        node: Ptr<CheckDynamicValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tagged_equal(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                    ),
                frame_state,
                node.deoptimize_reason(),
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.deopt_if_int32_is_not_smi(
            node.value_input(),
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(node.value_input(), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_hole(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                self.root_equal(node.object_input(), RootIndex::TheHoleValue),
                frame_state,
                DeoptimizeReason::Hole,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_undefined(
        &self,
        node: Ptr<CheckNotUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                self.root_equal(node.object_input(), RootIndex::UndefinedValue),
                frame_state,
                DeoptimizeReason::HoleOrUndefined,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_not_hole_or_undefined(
        &self,
        node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_is_undefined_or_hole(V::from_op_index(self.map_input(node.float64_input(), true))),
                frame_state,
                DeoptimizeReason::HoleOrUndefined,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        &self,
        node: Ptr<CheckInt32Condition>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut negate_result = false;
        let cmp =
            self.convert_int32_compare(node.left_input(), node.right_input(), node.condition(), negate_result.p());
        if negate_result {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_deoptimize_reason(
                    cmp,
                    frame_state,
                    node.deoptimize_reason(),
                    NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                );
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_not_deoptimize_reason(
                    cmp,
                    frame_state,
                    node.deoptimize_reason(),
                    NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        &self,
        node: Ptr<CheckMaglevType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).check_maglev_type(
            V::from_op_index(self.map_input(NodeBase::input_mut(&*node, 0), true)),
            node.expected_type(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        &self,
        node: Ptr<AllocationBlock>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(node.cast::<ValueNode>().is_used()); // Should have been dead-code eliminated otherwise.
        let mut size: i32 = 0;
        let range = node.allocation_list();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let alloc_ = *begin.deref();
            if !alloc_.has_been_analysed() || alloc_.has_escaped() {
                alloc_.set_offset(size);
                size = size.wrapping_add(alloc_.size() as i32);
            }
            begin.inc();
        }
        rt::dcheck!(size != 0);
        node.set_size(size);
        self.set_map(
            node.base.base.p(),
            V::from_v_heap_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .finish_initialization(Ptr::to(
                        &mut rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .allocate::<HeapObject>(
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(size as usize),
                            node.allocation_type(),
                            AllocationAlignment::TaggedAligned,
                        ),
                    )),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        &self,
        node: Ptr<InlinedAllocation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(!node.has_been_analysed() || !node.has_been_elided()); // Would have been removed otherwise.
        let alloc_ =
            V::<HeapObject>::from_op_index(self.map_node_base(node.allocation_block_mut().base.base.p(), true));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_heap_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .bitcast_word_ptr_to_heap_object(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word_ptr_add(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .bitcast_heap_object_to_word_ptr(alloc_),
                                ),
                                ConstOrV::<Word64, usize, optional_2<usize>>::new((*node).offset() as usize),
                            ),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .ensure_writable_fast_elements(
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        V::from_op_index(self.map_input(node.elements_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mode: GrowFastElementsMode = if is_double_elements_kind(node.elements_kind()) {
            GrowFastElementsMode::DoubleElements
        } else {
            GrowFastElementsMode::SmiOrObjectElements
        };
        self.set_map(
            node.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .maybe_grow_fast_elements(
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        V::from_op_index(self.map_input(node.elements_input(), true)),
                        V::from_op_index(self.map_input(node.index_input(), true)),
                        V::from_op_index(self.map_input(node.elements_length_input(), true)),
                        frame_state,
                        mode,
                        *node.eager_deopt_info_mut().feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        &self,
        node: Ptr<ExtendPropertiesBackingStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_property_array(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer)
                    .extend_properties_backing_store(
                        V::from_op_index(self.map_input(node.property_array_input(), true)),
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        node.old_map(),
                        node.old_length(),
                        frame_state,
                        NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        &self,
        node: Ptr<TransitionAndStoreArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .transition_and_store_array_element(
                V::from_op_index(self.map_input(node.array_input(), true)),
                self.element_index_input(node.index_input()),
                V::from_op_index(self.map_input(node.value_input(), true)),
                TransitionAndStoreArrayElementOpKind::Element,
                MaybeHandle::from_handle(node.fast_map().object()),
                MaybeHandle::from_handle(node.double_map().object()),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let sources = ZoneCompactSet::with_first(
            node.transition_sources().begin(),
            node.transition_sources().end(),
            self.graph_zone(),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .transition_elements_kind_or_check_map(
                V::from_op_index(self.map_input(node.object_input(), true)),
                V::from_op_index(self.map_input(node.map_input(), true)),
                frame_state,
                Ptr::to(&mut ElementsTransitionWithMultipleSources::new(
                    sources,
                    node.transition_target(),
                    *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                )),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_map(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer)
                    .transition_multiple_elements_kind(
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        V::from_op_index(self.map_input(node.map_input(), true)),
                        node.transition_sources(),
                        node.transition_target(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        &self,
        node: Ptr<HasInPrototypeChain>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).has_in_prototype_chain(
                    V::from_op_index(self.map_input(node.object_input(), true)),
                    V::from_op_index(self.map_input(node.prototype_input(), true)),
                    frame_state,
                    self.native_context(),
                    self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(
        &self,
        node: Ptr<UpdateJSArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).update_js_array_length(
                    V::from_op_index(self.map_input(node.length_input(), true)),
                    V::from_op_index(self.map_input(node.object_input(), true)),
                    V::from_op_index(self.map_input(node.index_input(), true)),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        &self,
        node: Ptr<AllocateElementsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let length = V::<Word32>::from_op_index(self.map_input(node.length_input(), true));
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Note that {length} cannot be negative (Maglev inserts a check before
        // AllocateElementsArray to ensure this).
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint32_less_than(
                        ConstOrV::from_v(length),
                        <ConstOrV<Word32, u32>>::new(JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY as u32),
                    ),
                frame_state,
                DeoptimizeReason::GreaterThanMaxFastElementArray,
                node.eager_deopt_info_mut().feedback_to_update(),
            );
        if self.asm().generating_unreachable_operations() {
            return ProcessResult::Continue;
        }
        let kind: NewArrayOpKind =
            if is_double_elements_kind(node.elements_kind()) { NewArrayOpKind::Double } else { NewArrayOpKind::Object };
        self.set_map(
            node.base.base.p(),
            V::<Any>::from_v_fixed_array_union(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).new_array(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_uint32_to_uint_ptr(length),
                    kind,
                    node.allocation_type(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn string_concat_helper(
        &self,
        node: Ptr<StringConcat>,
        left: V<String>,
        right: V<String>,
    ) -> ProcessResult {
        // When coming from Turbofan, StringConcat is always guarded by a check that
        // the length is less than String::MAX_LENGTH, which prevents StringConcat
        // from ever throwing (and as a consequence of this, it does not need a
        // Context input). This is not the case for Maglev. To mimic Turbofan's
        // behavior, we thus insert here a length check.
        // TODO(dmercadier): I'm not convinced that these checks make a lot of
        // sense, since they make the graph bigger, and throwing before the builtin
        // call to StringConcat isn't super important since throwing is not supposed
        // to be fast. We should consider just calling the builtin and letting it
        // throw. With LazyDeopOnThrow, this is currently a bit verbose to
        // implement, so we should first find a way to have this LazyDeoptOnThrow
        // without adding a member to all throwing operations (like adding
        // LazyDeoptOnThrow in FrameStateOp).
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.cast()));
        let left_len = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .string_length(left);
        let right_len = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .string_length(right);
        let len_and_ovf = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .int32_add_check_overflow(ConstOrV::from_v(left_len), ConstOrV::from_v(right_len));
        let len = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .projection::<0, _, 32>(len_and_ovf);
        let ovf = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .projection::<1, _, 32>(len_and_ovf);
        rt::object!(
            throw_invalid_length = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        goto_if!(
            self,
            ConditionWithHint::new(ovf, BranchHint::False),
            throw_invalid_length,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint32_less_than_or_equal(
                        <ConstOrV<Word32, u32>>::from_v(len),
                        <ConstOrV<Word32, u32>>::new(String::MAX_LENGTH)
                    ),
                BranchHint::True
            ),
            done,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_3!(self, throw_invalid_length, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(throw_invalid_length, SourceLocation::current_if_debug())
            .parts();
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state_no_arguments::<ThrowInvalidStringLength, { ThrowInvalidStringLength::FUNCTION as i32 }, { ThrowInvalidStringLength::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), V::from_v_native_context(self.native_context()), Ptr::to(&mut NoArguments { _empty: 0 }), self.should_lazy_deopt_on_throw(node.cast()));
        // We should not return from Throw.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
            .parts();
        self.set_map(
            node.cast(),
            V::from_v_string(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .string_concat(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .tag_smi(ConstOrV::from_v(len)),
                        left,
                        right,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_concat(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult {
        let left = V::<String>::from_op_index(self.map_input(node.left_input(), true));
        let right = V::<String>::from_op_index(self.map_input(node.right_input(), true));
        self.string_concat_helper(node, left, right)
    }

    #[inline]
    pub unsafe fn process_unwrap_string_wrapper(
        &self,
        node: Ptr<UnwrapStringWrapper>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let string_or_wrapper = V::<HeapObject>::from_op_index(self.map_input(node.value_input(), true));
        rt::scoped!(ScopedVar<String, AssemblerTurbolevEarlyLoweringReducer>, string = ScopedVar::<String, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .object_is_string(V::<Object>::from_v_heap_object(string_or_wrapper)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                string.assign::<V<String>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(V::<String>::cast(string_or_wrapper));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                string.assign::<V<String>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(V::<String>::cast(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .load_tagged_field::<Object>(
                            V::<Object>::from_v_js_primitive_wrapper(V::cast(string_or_wrapper)),
                            offset_of!(JSPrimitiveWrapper, value) as i32,
                        ),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            string.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_cons_string_map(
        &self,
        node: Ptr<ConsStringMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_string_equal(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        if matches!(node.input_mode(), StringEqualInputMode::StringsOrOddballs) {
            // TODO(marja): Can we get rid of the string_or_oddball_strict_equal operator,
            // by handling the oddballs somewhere and delegating strings to
            // StringEqual?
            self.set_map(
                node.base.base.p(),
                V::from_v_boolean(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .string_or_oddball_strict_equal(
                            V::from_op_index(self.map_input(node.left_input(), true)),
                            V::from_op_index(self.map_input(node.right_input(), true)),
                        ),
                ),
            );
        } else {
            self.set_map(
                node.base.base.p(),
                V::from_v_boolean(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .string_equal(
                            V::from_op_index(self.map_input(node.left_input(), true)),
                            V::from_op_index(self.map_input(node.right_input(), true)),
                            StringComparisonOpKind::Equal,
                        ),
                ),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_length(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .string_length(V::from_op_index(self.map_input(node.string_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        &self,
        node: Ptr<StringIndexOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .string_index_of(
                        V::from_op_index(self.map_input(node.string_input(), true)),
                        V::from_op_index(self.map_input(node.search_string_input(), true)),
                        V::from_op_index(self.map_input(node.position_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        &self,
        node: Ptr<StringLocaleCompareIntl>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .string_locale_compare_intl(
                        self.map_input_as::<JSFunction>(node.locale_compare_fn_input(), true),
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        self.map_input_as::<Union<String, Undefined>>(node.locales_input(), true),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_at(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let char_code = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .string_char_code_at(
                V::from_op_index(self.map_input(node.string_input(), true)),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_uint32_to_uint_ptr(V::from_op_index(self.map_input(node.index_input(), true))),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_string(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_char_code_to_string(char_code),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_internalized_string(
        &self,
        node: Ptr<CheckedInternalizedString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_internalized_string(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).checked_internalized_string(
                    V::from_op_index(self.map_input(node.value_input(), true)),
                    frame_state,
                    matches!(node.check_type(), CheckType::CheckHeapObject),
                    NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        &self,
        node: Ptr<CheckValueEqualsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).check_value_equals_string(
            V::from_op_index(self.map_input(node.value_input(), true)),
            node.value(),
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        &self,
        node: Ptr<BuiltinStringFromCharCode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_string(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_char_code_to_string(V::from_op_index(self.map_input(node.char_code_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if matches!(node.mode(), BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt) {
            self.set_map(
                node.base.base.base.base.base.base.p(),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .string_char_code_at(
                            V::from_op_index(self.map_input(node.string_input(), true)),
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_uint32_to_uint_ptr(V::from_op_index(self.map_input(node.index_input(), true))),
                        ),
                ),
            );
        } else {
            rt::dcheck!(matches!(node.mode(), BuiltinStringPrototypeCharCodeOrCodePointAtMode::CodePointAt));
            self.set_map(
                node.base.base.base.base.base.base.p(),
                V::from_v_word32_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .string_code_point_at(
                            V::from_op_index(self.map_input(node.string_input(), true)),
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_uint32_to_uint_ptr(V::from_op_index(self.map_input(node.index_input(), true))),
                        ),
                ),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_string(&self, node: Ptr<ToString>, mut state: Ptr<ProcessingState>) -> ProcessResult {
        rt::object!(
            throwing_scope =
                GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.base.base.base.base.p())
        );
        rt::object!(
            done = Label::<LabelBase<false, String>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .object_is_string(value),
                BranchHint::None
            ),
            done,
            V::<String>::cast(value),
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                if matches!(node.mode(), ConversionMode::ConvertSymbol) {
                    let map =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .load_map_field(value, SharedFlag::new(false));
                    let instance_type =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .load_instance_type_field(map);
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_equal(
                                    <ConstOrV<Word32, u32>>::from_v(instance_type),
                                    <ConstOrV<Word32, u32>>::new(instance_types::SYMBOL_TYPE as u32),
                                ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<SymbolDescriptiveString, SymbolDescriptiveStringArguments, String, { SymbolDescriptiveString::FUNCTION as i32 }, { SymbolDescriptiveString::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::<Context>::from_op_index(self.map_input(node.context_input(), true)), Ptr::to(&mut SymbolDescriptiveStringArguments { symbol: V::cast(value) }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p())), AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin_lazy_frame_state_context::<BuiltinToString, ToStringArguments, String, { BuiltinToString::FUNCTION }, { BuiltinToString::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), V::<Context>::from_op_index(self.map_input(node.context_input(), true)), Ptr::to(&mut ToStringArguments { o: value }), self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.p())), AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        &self,
        node: Ptr<Int32ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin::<BuiltinInt32ToString, _, { BuiltinInt32ToString::FUNCTION }, { BuiltinInt32ToString::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut Int32ToStringArguments { input: V::from_op_index(self.map_input(node.value_input(), true)) }))));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        &self,
        node: Ptr<Float64ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin::<BuiltinFloat64ToString, _, { BuiltinFloat64ToString::FUNCTION }, { BuiltinFloat64ToString::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut Float64ToStringArguments { input: V::from_op_index(self.map_input(node.value_input(), true)) }))));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_to_string(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin::<BuiltinSmiToString, _, { BuiltinSmiToString::FUNCTION }, { BuiltinSmiToString::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut SmiToStringArguments { input: V::from_op_index(self.map_input(node.value_input(), true)) }))));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        &self,
        node: Ptr<NumberToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_string(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_builtin::<BuiltinNumberToString, _, { BuiltinNumberToString::FUNCTION }, { BuiltinNumberToString::CAN_TRIGGER_LAZY_DEOPT }>(Ptr::to(&mut NumberToStringArguments { input: V::from_op_index(self.map_input(node.value_input(), true)) }))));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_length(
        &self,
        node: Ptr<ArgumentsLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(dmercadier): ArgumentsLength in Maglev returns a raw Word32, while
        // in Turboshaft, it returns a Smi. We thus untag this Smi here to match
        // Maglev's behavior, but it would be more efficient to change Turboshaft's
        // ArgumentsLength operation to return a raw Word32 as well.
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).untag_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .arguments_length(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        &self,
        node: Ptr<ArgumentsElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.is_elided(node) {
            return ProcessResult::Remove;
        }
        self.set_map(
            node.base.base.p(),
            V::from_v_fixed_array(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .new_arguments_elements(
                        V::from_op_index(self.map_input(node.arguments_count_input(), true)),
                        node.create_arguments_type(),
                        node.formal_parameter_count(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_rest_length(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .rest_length(node.formal_parameter_count()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abstract_load_tagged_field_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
        mem_repr: MemoryRepresentation,
    ) -> ProcessResult {
        let kind = LoadOpKind::tagged_base();
        let value = V::<Object>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load(
                self.map_input(node.value_input(), true),
                kind,
                mem_repr,
                (*node).offset(),
            ),
        );
        self.set_map(node.cast(), V::from_v_object(value));
        if self.generator_analyzer.has_header_bypasses()
            && self.maglev_generator_context_node.is_null()
            && node.value_input().node().is::<{ NodeBase::OPCODE_OF_REGISTER_INPUT as u16 }>()
            && (*node).offset() as usize == offset_of!(JSGeneratorObject, context)
        {
            // This is loading the context of a generator for the 1st time. We save it
            // in {generator_context} for later use.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .set_variable_stack_bottom_required_optimization_reducer(self.generator_context, value.base);
            self.m().maglev_generator_context_node = node.cast();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abstract_load_tagged_field_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        mem_repr: MemoryRepresentation,
    ) -> ProcessResult {
        let mut kind = LoadOpKind::tagged_base();
        if node.is_const() {
            kind = kind.immutable();
        }
        let value = V::<Object>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load(
                self.map_input(node.value_input(), true),
                kind,
                mem_repr,
                (*node).offset(),
            ),
        );
        self.set_map(node.cast(), V::from_v_object(value));
        if self.generator_analyzer.has_header_bypasses()
            && self.maglev_generator_context_node.is_null()
            && node.value_input().node().is::<{ NodeBase::OPCODE_OF_REGISTER_INPUT as u16 }>()
            && (*node).offset() as usize == offset_of!(JSGeneratorObject, context)
        {
            // This is loading the context of a generator for the 1st time. We save it
            // in {generator_context} for later use.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .set_variable_stack_bottom_required_optimization_reducer(self.generator_context, value.base);
            self.m().maglev_generator_context_node = node.cast();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let elements = self.try_get_elided_arguments_elements(node.value_input());
        if !elements.is_null() {
            self.set_map(
                node.base.base.p(),
                V::from_v_object(
                    self.load_argument(
                        elements,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .int_ptr_constant(self.argument_index(node) as isize),
                    ),
                ),
            );
            return ProcessResult::Continue;
        }
        let result = self.process_abstract_load_tagged_field_load_tagged_field(
            node,
            self.tagged_memory_representation(node.type_()),
        );
        if node.stable_field_map().has_value() {
            // Propagate the field's stable map so that LateLoadElimination knows
            // the map of the loaded value.
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).assume_map(
                V::from_op_index(self.map_node_base(node.base.base.p(), true)),
                ZoneCompactSet::<MapRef>::with_handle(node.stable_field_map().value()),
            );
        }
        result
    }

    #[inline]
    pub unsafe fn process_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_abstract_load_tagged_field_load_context_slot_no_cells(node, MemoryRepresentation::any_tagged())
    }

    #[inline]
    pub unsafe fn process_load_context_slot(
        &self,
        node: Ptr<LoadContextSlot>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let script_context = V::<Context>::cast_op_index(self.map_input(node.context_input(), true));
        let value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_tagged_field::<Object>(V::from_v_context(script_context), (*node).offset());
        rt::object!(ScopedVar<Object, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Object, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Object>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), value));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                {
                    let value_map =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .load_map_field(value, SharedFlag::new(false));
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .tagged_equal(
                                    V::<MaybeObject>::from_v_map(value_map),
                                    V::<MaybeObject>::from_v_map(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .heap_constant::<Map, Handle_2<Map>>(self.local_factory.context_cell_map()),
                                    ),
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        {
                            let slot = V::<ContextCell>::cast(value);
                            let slot_state = rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .load_field::<Word32>(
                                V::<Object>::from_v_context_cell(slot),
                                Ptr::to(&mut AccessBuilder::for_context_cell_state()),
                            );
                            const { assert!(ContextCellState::Const as i32 == 0) };
                            const { assert!(ContextCellState::Smi as i32 == 1) };
                            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                            if rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .control_flow_helper_bind_if(
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .int32_less_than_or_equal(
                                        <ConstOrV<Word32, u32>>::from_v(slot_state),
                                        <ConstOrV<Word32, u32>>::new(ContextCellState::Smi as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                state.p(),
                            ) {
                                result.assign::<V<Object>, RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >, List1RequiredOptimizationReducer>(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .load_field::<Object>(
                                        V::<Object>::from_v_context_cell(slot),
                                        Ptr::to(&mut AccessBuilder::for_context_cell_tagged_value()),
                                    ),
                                );
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .control_flow_helper_finish_if_block(state.p());
                            }
                            if rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .control_flow_helper_bind_else(state.p())
                            {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .control_flow_helper_bind_if(
                                        ConditionWithHint::new(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                            )
                                            .word32_equal(
                                                <ConstOrV<Word32, u32>>::from_v(slot_state),
                                                <ConstOrV<Word32, u32>>::new(ContextCellState::Int32 as u32),
                                            ),
                                            BranchHint::None,
                                        ),
                                        state.p(),
                                    ) {
                                        result.assign::<V<Object>, RequiredOptimizationReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            >,
                                        >, List1RequiredOptimizationReducer>(
                                            V::<Object>::from_v_number(V::cast(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                                )
                                                .convert_untagged_to_js_primitive(
                                                    V::from_v_word32_word_with_bits(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                                        )
                                                        .load_field::<Word32>(
                                                            V::<Object>::from_v_context_cell(slot),
                                                            Ptr::to(&mut AccessBuilder::for_context_cell_int32_value()),
                                                        ),
                                                    ),
                                                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                                    RegisterRepresentation::word32(),
                                                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                                                    CheckForMinusZeroMode::DontCheckForMinusZero,
                                                ),
                                            )),
                                        );
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    if rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .control_flow_helper_bind_else(state.p())
                                    {
                                        result.assign::<V<Object>, RequiredOptimizationReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            >,
                                        >, List1RequiredOptimizationReducer>(
                                            V::<Object>::from_v_heap_number(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                                )
                                                .allocate_heap_number_with_value(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                                    )
                                                    .load_field::<Float64>(
                                                        V::<Object>::from_v_context_cell(slot),
                                                        Ptr::to(&mut AccessBuilder::for_context_cell_float64_value()),
                                                    ),
                                                    self.isolate.factory(),
                                                ),
                                            ),
                                        );
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .control_flow_helper_finish_if_block(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .control_flow_helper_end_if(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load(
                    self.map_input(node.value_input(), true),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::float64(),
                    (*node).offset(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        let elements = self.try_get_elided_arguments_elements(node.value_input());
        if !elements.is_null() {
            self.set_map(node.base.base.p(), V::from_v_word32_word_with_bits(self.arguments_elements_length(elements)));
            return ProcessResult::Continue;
        }
        self.set_map(
            node.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load(
                    self.map_input(node.value_input(), true),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::int32(),
                    (*node).offset(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let elements = self.try_get_elided_arguments_elements(node.elements_input());
        if !elements.is_null() {
            self.set_map(
                node.base.base.base.base.base.base.p(),
                V::from_v_object(self.load_argument(elements, self.element_index_input(node.index_input()))),
            );
            return ProcessResult::Continue;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_fixed_array_element_word64(
                        V::from_op_index(self.map_input(node.elements_input(), true)),
                        self.element_index_input(node.index_input()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_fixed_double_array_element(
                        V::from_op_index(self.map_input(node.elements_input(), true)),
                        self.element_index_input(node.index_input()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_holey_fixed_double_array_element(
        &self,
        node: Ptr<LoadHoleyFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_fixed_double_array_element(
                        V::from_op_index(self.map_input(node.elements_input(), true)),
                        self.element_index_input(node.index_input()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    /// Maps a maglev static type to the memory representation of a tagged
    /// field access.
    #[inline]
    pub unsafe fn tagged_memory_representation(&self, type_: NodeType) -> MemoryRepresentation {
        if node_type_is(type_, node_type::SMI, NodeTypeIsVariant::AllowNone) {
            return MemoryRepresentation::tagged_signed();
        }
        if node_type_is(type_, node_type::ANY_HEAP_OBJECT, NodeTypeIsVariant::AllowNone) {
            return MemoryRepresentation::tagged_pointer();
        }
        MemoryRepresentation::any_tagged()
    }

    #[inline]
    pub unsafe fn tagged_memory_representation_input(&self, input: Input) -> MemoryRepresentation {
        self.tagged_memory_representation(input.node().get_static_type(self.broker))
    }

    /// Write barrier kind for tagged stores for which we already established
    /// that no write barrier is needed. With write barrier verification enabled,
    /// such stores are marked as "skipped" rather than as "no barrier", which
    /// makes the backend emit a runtime check.
    #[inline]
    pub unsafe fn elided_write_barrier_kind(&self, value_input: Input) -> WriteBarrierKind {
        if !FlagValues::VERIFY_WRITE_BARRIERS.to_value()
            || value_input.node().is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>()
        {
            return WriteBarrierKind::NoWriteBarrier;
        }
        WriteBarrierKind::SkippedWriteBarrier
    }

    #[inline]
    pub unsafe fn write_barrier_kind_for(
        &self,
        value_input: Input,
        mem_repr: MemoryRepresentation,
    ) -> WriteBarrierKind {
        if eq_memory_representation(mem_repr, MemoryRepresentation::tagged_signed()) {
            return self.elided_write_barrier_kind(value_input);
        }
        if eq_memory_representation(mem_repr, MemoryRepresentation::tagged_pointer()) {
            return WriteBarrierKind::PointerWriteBarrier;
        }
        rt::dcheck!(eq_memory_representation(mem_repr, MemoryRepresentation::any_tagged()));
        WriteBarrierKind::FullWriteBarrier
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mem_repr = self.tagged_memory_representation_input(node.value_input());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.object_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            mem_repr,
            self.elided_write_barrier_kind(node.value_input()),
            (*node).offset(),
            node.initializing_or_transitioning(),
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mem_repr = self.tagged_memory_representation_input(node.value_input());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.object_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            mem_repr,
            self.write_barrier_kind_for(node.value_input(), mem_repr),
            (*node).offset(),
            node.initializing_or_transitioning(),
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let context = V::<Context>::cast_op_index(self.map_input(node.context_input(), true));
        let new_value = V::<Object>::from_op_index(self.map_input(node.new_value_input(), true));
        let old_value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_tagged_field::<Object>(V::from_v_context(context), (*node).offset());
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(old_value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
                    context.base,
                    new_value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    (*node).offset(),
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                {
                    let value_map =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .load_map_field(old_value, SharedFlag::new(false));
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .tagged_equal(
                                    V::<MaybeObject>::from_v_map(value_map),
                                    V::<MaybeObject>::from_v_map(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .heap_constant::<Map, Handle_2<Map>>(self.local_factory.context_cell_map()),
                                    ),
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        let _maybe_frame_state =
                            self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
                        if !_maybe_frame_state.has_value() {
                            // DCHECK(bailout->has_value());
                            return ProcessResult::Abort;
                        }
                        let frame_state = _maybe_frame_state.value();
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .call_builtin_lazy_frame_state(
                                OptionalV::from_v(frame_state),
                                Ptr::to(&mut DetachContextCellArguments {
                                    the_context: context,
                                    new_value,
                                    i: rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_ptr_constant(node.index() as usize),
                                }),
                                LazyDeoptOnThrow::new(false),
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .store(
                                context.base,
                                new_value.base,
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::any_tagged(),
                                WriteBarrierKind::FullWriteBarrier,
                                (*node).offset(),
                                false,
                                TRUSTED_POINTER_NULL_TAG,
                            );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.cell_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            self.elided_write_barrier_kind(node.value_input()),
            (*node).offset(),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        &self,
        node: Ptr<StoreInt32ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.cell_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            (*node).offset(),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        &self,
        node: Ptr<StoreFloat64ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.cell_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::float64(),
            WriteBarrierKind::NoWriteBarrier,
            (*node).offset(),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.object_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::trusted_pointer(),
            WriteBarrierKind::TrustedPointerWriteBarrier,
            (*node).offset(),
            node.initializing_or_transitioning(),
            node.tag(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mem_repr = self.tagged_memory_representation_input(node.value_input());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_optional_op_index(
                self.map_input(node.elements_input(), true),
                OptionalOpIndex::from_op_index(self.element_index_input(node.index_input()).base),
                self.map_input(node.value_input(), true),
                LoadOpKind::tagged_base(),
                mem_repr,
                self.elided_write_barrier_kind(node.value_input()),
                FixedArray::offset_of_data_start_fixed_array(),
                TAGGED_SIZE_LOG2 as u8,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_fixed_array_element(
                V::from_op_index(self.map_input(node.elements_input(), true)),
                self.element_index_input(node.index_input()),
                V::from_op_index(self.map_input(node.value_input(), true)),
                WriteBarrierKind::FullWriteBarrier,
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_fixed_double_array_element(
                V::from_op_index(self.map_input(node.elements_input_mut(), true)),
                self.element_index_input(node.index_input_mut()),
                V::from_op_index(self.map_input(node.value_input_mut(), true)),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_hole(
        &self,
        node: Ptr<StoreFixedDoubleArrayHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_fixed_double_array_element(
                V::from_op_index(self.map_input(node.elements_input(), true)),
                self.element_index_input(node.index_input()),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_constant(boxed_float::Float64::hole_nan()),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_holey_double_array_element(
        &self,
        node: Ptr<StoreFixedHoleyDoubleArrayElement>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(ScopedVar<Float64, AssemblerTurbolevEarlyLoweringReducer>, value = ScopedVar::<Float64, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, ConstOrV<Float64, f64>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), <ConstOrV<Float64, f64>>::from_op_index(self.map_input(node.value_input_mut(), true))));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_is_hole(value.to_v::<RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >>()),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                value.assign::<ConstOrV<Float64, f64>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Float64, f64>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_constant(boxed_float::Float64::undefined_nan()),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_fixed_double_array_element(
                V::from_op_index(self.map_input(node.elements_input_mut(), true)),
                self.element_index_input(node.index_input_mut()),
                value.to_v::<RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >>(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.value_input_mut(), true),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(node.map().object())
                .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::MapWriteBarrier,
            offset_of!(HeapObject, map) as i32,
            /* maybe_initializing_or_transitioning */ true,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.object_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::float64(),
            WriteBarrierKind::NoWriteBarrier,
            (*node).offset(),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            self.map_input(node.object_input(), true),
            self.map_input(node.value_input(), true),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            (*node).offset(),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        ProcessResult::Continue
    }

    /// For-in specific operations.
    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        &self,
        node: Ptr<LoadEnumCacheLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let bitfield3 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Word32>(
            V::from_v_map(V::cast_op_index(self.map_input(node.map_input(), true))),
            Ptr::to(&mut AccessBuilder::for_map_bit_field3()),
        );
        let length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .word32_shift_right_logical(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_bitwise_and(
                            ConstOrV::from_v(bitfield3),
                            <ConstOrV<Word32, u32>>::new(<BitField<i32, 0, 10>>::MASK_I32),
                        ),
                ),
                <ConstOrV<Word32, u32>>::new(BIT_FIELD_SHIFT_0 as u32),
            );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_word32_word_with_bits(length));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        &self,
        node: Ptr<CheckCacheIndicesNotCleared>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // If the cache length is zero, we don't have any indices, so we know this
        // is ok even though the indices are the empty array.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_equal(
                                <ConstOrV<Word32, u32>>::from_op_index(self.map_input(node.cache_length_input(), true)),
                                <ConstOrV<Word32, u32>>::new(0),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                // Otherwise, an empty array with non-zero required length is not valid.
                let condition = self.root_equal(node.enum_indices_input(), RootIndex::EmptyFixedArray);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        condition,
                        frame_state,
                        DeoptimizeReason::WrongEnumIndices,
                        NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_field_by_index(
                    V::from_op_index(self.map_input(node.object_input(), true)),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .untag_smi(self.map_input_as::<Smi>(node.index_input(), true)),
                ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        &self,
        node: Ptr<LoadTypedArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Word64>(
            V::<Object>::from_v_js_typed_array(self.map_input_as::<JSTypedArray>(node.value_input(), true)),
            Ptr::to(&mut AccessBuilder::for_js_typed_array_byte_length()),
        );
        let shift_size = elements_kind_to_shift_size(node.elements_kind());
        if shift_size > 0 {
            rt::dcheck!(shift_size == 1 || shift_size == 2 || shift_size == 3);
            length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word_ptr_shift_right_logical(
                    ConstOrV::from_v(length),
                    <ConstOrV<Word32, u32>>::new(shift_size as u32),
                );
        }
        self.set_map(node.base.base.p(), V::from_v_word64_word_with_bits(length));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_byte_length(
        &self,
        node: Ptr<LoadDataViewByteLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word64_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_field::<Word64>(
                        V::<Object>::from_v_js_data_view(self.map_input_as::<JSDataView>(node.value_input(), true)),
                        Ptr::to(&mut AccessBuilder::for_js_data_view_byte_length()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_data_pointer(
        &self,
        node: Ptr<LoadDataViewDataPointer>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let data_view = self.map_input_as::<JSDataView>(node.value_input(), true);
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word64_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_field::<Word64>(
                        V::<Object>::from_v_js_data_view(data_view),
                        Ptr::to(&mut AccessBuilder::for_js_data_view_data_pointer()),
                    ),
            ),
        );
        // We need to keep the {object} (either the JSArrayBuffer or the JSDataView)
        // alive so that the GC will not release the JSArrayBuffer (if there's any)
        // as long as we are still operating on it.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .retain(V::<Object>::from_v_js_data_view(data_view));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_bounds(
        &self,
        node: Ptr<CheckTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint_ptr_less_than(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_int32_to_int_ptr(ConstOrV::from_op_index(self.map_input(node.index_input(), true))),
                        ),
                        ConstOrV::from_op_index(self.map_input(node.length_input(), true)),
                    ),
                frame_state,
                DeoptimizeReason::OutOfBounds,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(self.build_typed_array_load(
                self.map_input_as::<JSTypedArray>(node.object_input(), true),
                self.map_input_as::<Word32>(node.index_input(), true),
                node.elements_kind(),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(self.build_typed_array_load(
                self.map_input_as::<JSTypedArray>(node.object_input(), true),
                self.map_input_as::<Word32>(node.index_input(), true),
                node.elements_kind(),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_typed_array_element(
        &self,
        node: Ptr<LoadDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // DCHECK_EQ(node->elements_kind(), any_of(FLOAT32_ELEMENTS, FLOAT64_ELEMENTS));
        let mut value = V::<Float>::cast(self.build_typed_array_load(
            self.map_input_as::<JSTypedArray>(node.object_input(), true),
            self.map_input_as::<Word32>(node.index_input(), true),
            node.elements_kind(),
        ));
        if matches!(node.elements_kind(), ElementsKind::FLOAT32_ELEMENTS) {
            value = V::<Float>::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float32_to_float64(ConstOrV::from_v(V::<Float32>::cast(value))),
            );
        }
        self.set_map(node.base.base.p(), V::from_v_float(value));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_untagged(self.build_constant_typed_array_load(
                node.typed_array(),
                self.map_input_as::<Word32>(node.index_input(), true),
                node.elements_kind(),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_untagged(self.build_constant_typed_array_load(
                node.typed_array(),
                self.map_input_as::<Word32>(node.index_input(), true),
                node.elements_kind(),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_constant_typed_array_element(
        &self,
        node: Ptr<LoadDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // DCHECK_EQ(node->elements_kind(), any_of(FLOAT32_ELEMENTS, FLOAT64_ELEMENTS));
        let mut value = V::<Float>::cast(self.build_constant_typed_array_load(
            node.typed_array(),
            self.map_input_as::<Word32>(node.index_input(), true),
            node.elements_kind(),
        ));
        if matches!(node.elements_kind(), ElementsKind::FLOAT32_ELEMENTS) {
            value = V::<Float>::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float32_to_float64(ConstOrV::from_v(V::<Float32>::cast(value))),
            );
        }
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_float(value));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_typed_array_element(
        &self,
        node: Ptr<StoreIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.build_typed_array_store(
            self.map_input_as::<JSTypedArray>(node.object_input(), true),
            self.map_input_as::<Word32>(node.index_input(), true),
            self.map_input_as::<Untagged>(node.value_input(), true),
            node.elements_kind(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_typed_array_element(
        &self,
        node: Ptr<StoreDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // DCHECK_EQ(node->elements_kind(), any_of(FLOAT32_ELEMENTS, FLOAT64_ELEMENTS));
        let mut value = self.map_input_as::<Float>(node.value_input(), true);
        if matches!(node.elements_kind(), ElementsKind::FLOAT32_ELEMENTS) {
            value = V::<Float>::from_v_float32(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_float64_to_float32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            );
        }
        self.build_typed_array_store(
            self.map_input_as::<JSTypedArray>(node.object_input(), true),
            self.map_input_as::<Word32>(node.index_input(), true),
            V::from_v_float(value),
            node.elements_kind(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_constant_typed_array_element(
        &self,
        node: Ptr<StoreIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.build_constant_typed_array_store(
            node.typed_array(),
            self.map_input_as::<Word32>(node.index_input(), true),
            self.map_input_as::<Untagged>(node.value_input(), true),
            node.elements_kind(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_constant_typed_array_element(
        &self,
        node: Ptr<StoreDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // DCHECK_EQ(node->elements_kind(), any_of(FLOAT32_ELEMENTS, FLOAT64_ELEMENTS));
        let mut value = self.map_input_as::<Float>(node.value_input(), true);
        if matches!(node.elements_kind(), ElementsKind::FLOAT32_ELEMENTS) {
            value = V::<Float>::from_v_float32(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_float64_to_float32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            );
        }
        self.build_constant_typed_array_store(
            node.typed_array(),
            self.map_input_as::<Word32>(node.index_input(), true),
            V::from_v_float(value),
            node.elements_kind(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_data_view_bounds(
        &self,
        node: Ptr<CheckJSDataViewBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut byte_length = self.map_input_as::<Word64>(node.byte_length_input(), true);
        let element_size = external_array_element_size(node.element_type());
        if element_size > 1 {
            // For element_size larger than 1, we need to make sure that {index} is
            // less than {byte_length}, but also that {index+element_size} is less
            // than {byte_length}. We do this by subtracting {element_size-1} from
            // {byte_length}: if the resulting length is greater than 0, then we can
            // just treat {element_size} as 1 and check if {index} is less than this
            // new {byte_length}.
            rt::dcheck!(element_size == 2 || element_size == 4 || element_size == 8);
            byte_length = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word_ptr_sub(
                    ConstOrV::from_v(byte_length),
                    ConstOrV::<Word64, usize, optional_2<usize>>::new((element_size - 1) as usize),
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .int_ptr_less_than(
                            ConstOrV::from_v(byte_length),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(0),
                        ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                );
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint_ptr_less_than(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_int32_to_int_ptr(ConstOrV::from_v(
                                self.map_input_as::<Word32>(node.index_input(), true),
                            )),
                        ),
                        ConstOrV::from_v(byte_length),
                    ),
                frame_state,
                DeoptimizeReason::OutOfBounds,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32_data_view_element(
        &self,
        node: Ptr<LoadInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let storage = self.map_input_as::<Word64>(node.data_pointer_input(), true);
        // TODO(dmercadier): Peephole optimize truncate_js_primitive_to_untagged(Boolean
        // -> Bit) in SimplifiedOptimizationReducer, since the
        // is_little_endian_input will often be a constant True/False boolean in
        // practice.
        let is_little_endian =
            self.to_bit(node.is_little_endian_input(), TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object);
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_data_view_element(
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        storage,
                        self.element_index_input(node.index_input()),
                        is_little_endian,
                        node.external_array_type(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_uint32_data_view_element(
        &self,
        node: Ptr<LoadUint32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let storage = self.map_input_as::<Word64>(node.data_pointer_input(), true);
        // TODO(dmercadier): Peephole optimize truncate_js_primitive_to_untagged(Boolean
        // -> Bit) in SimplifiedOptimizationReducer, since the
        // is_little_endian_input will often be a constant True/False boolean in
        // practice.
        let is_little_endian =
            self.to_bit(node.is_little_endian_input(), TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object);
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_data_view_element(
                        V::from_op_index(self.map_input(node.object_input(), true)),
                        storage,
                        self.element_index_input(node.index_input()),
                        is_little_endian,
                        EXTERNAL_UINT32_ARRAY,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_data_view_element(
        &self,
        node: Ptr<LoadDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let storage = self.map_input_as::<Word64>(node.data_pointer_input(), true);
        // TODO(dmercadier): Peephole optimize truncate_js_primitive_to_untagged(Boolean
        // -> Bit) in SimplifiedOptimizationReducer, since the
        // is_little_endian_input will often be a constant True/False boolean in
        // practice.
        let is_little_endian =
            self.to_bit(node.is_little_endian_input(), TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object);
        let mut value = V::<Float>::cast_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_data_view_element(
                    V::from_op_index(self.map_input(node.object_input(), true)),
                    storage,
                    self.element_index_input(node.index_input()),
                    is_little_endian,
                    node.external_array_type(),
                ),
        );
        if node.external_array_type() == EXTERNAL_FLOAT32_ARRAY {
            value = V::<Float>::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float32_to_float64(ConstOrV::from_v(V::<Float32>::cast(value))),
            );
        }
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_float(value));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_data_view_element(
        &self,
        node: Ptr<StoreInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let storage = self.map_input_as::<Word64>(node.data_pointer_input(), true);
        // TODO(dmercadier): Peephole optimize truncate_js_primitive_to_untagged(Boolean
        // -> Bit) in SimplifiedOptimizationReducer, since the
        // is_little_endian_input will often be a constant True/False boolean in
        // practice.
        let is_little_endian =
            self.to_bit(node.is_little_endian_input(), TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_data_view_element(
                V::from_op_index(self.map_input(node.object_input(), true)),
                storage,
                self.element_index_input(node.index_input()),
                self.map_input_as::<Word32>(node.value_input(), true).base,
                ConstOrV::from_v(is_little_endian),
                node.external_array_type(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_data_view_element(
        &self,
        node: Ptr<StoreDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let storage = self.map_input_as::<Word64>(node.data_pointer_input(), true);
        // TODO(dmercadier): Peephole optimize truncate_js_primitive_to_untagged(Boolean
        // -> Bit) in SimplifiedOptimizationReducer, since the
        // is_little_endian_input will often be a constant True/False boolean in
        // practice.
        let is_little_endian =
            self.to_bit(node.is_little_endian_input(), TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object);
        let mut value = self.map_input_as::<Float64>(node.value_input(), true).base;
        if node.external_array_type() == EXTERNAL_FLOAT32_ARRAY {
            value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .truncate_float64_to_float32(ConstOrV::from_op_index(value))
                .base;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_data_view_element(
                V::from_op_index(self.map_input(node.object_input(), true)),
                storage,
                self.element_index_input(node.index_input()),
                value,
                ConstOrV::from_v(is_little_endian),
                node.external_array_type(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_valid(
        &self,
        node: Ptr<CheckTypedArrayValid>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .array_buffer_not_valid(
                        self.map_input_as::<JSArrayBufferView>(node.value_input(), true),
                        node.access_mode(),
                    ),
                frame_state,
                DeoptimizeReason::ArrayBufferWasDetached,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn build_jump(&self, target: Ptr<BasicBlock>) {
        let mut destination = self.map(target);
        rt::dcheck!(!target.is_loop() || target.predecessor_count() <= 2);
        if target.is_loop() && self.generator_analyzer.header_is_bypassed(target) {
            // Resume jumps enter this loop without going through its header, so
            // we'll create an extra block in Turboshaft that will be the only
            // predecessor.
            let it = UnorderedMapBlock::find_mut_2(&self.loop_single_edge_predecessors, target.p());
            if !eq(it, UnorderedMapBlock::end_mut(&self.loop_single_edge_predecessors)) {
                destination = it.second;
            } else {
                let loop_only_pred = self.asm().new_block();
                *UnorderedMapBlock::index_copy(&self.loop_single_edge_predecessors, target.p()).m() = loop_only_pred;
                destination = loop_only_pred;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).goto(destination);
    }

    #[inline]
    pub unsafe fn process_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.build_jump(node.target());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        &self,
        node: Ptr<CheckpointedJump>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.build_jump(node.target());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        if self.header_switch_input.valid() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .set_variable_stack_bottom_required_optimization_reducer(
                self.header_switch_input,
                self.loop_default_generator_value.base,
            );
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .goto(self.map(node.target()));
        self.fix_loop_phis(node.target());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_compare(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let bool_res = self.convert_compare_word32(
            node.left_input(),
            node.right_input(),
            node.operation(),
            GraphBuildingNodeProcessorSign::Signed,
        );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(bool_res, false)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_compare(
        &self,
        node: Ptr<Float64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let bool_res = self.convert_compare_float64(
            node.left_input(),
            node.right_input(),
            node.operation(),
            GraphBuildingNodeProcessorSign::Signed,
        );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(bool_res, false)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_same_value(
        &self,
        node: Ptr<Float64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let bool_res = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .float64_same_value(
                ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(bool_res, false)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        &self,
        node: Ptr<BigIntBinaryOperation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut kind = BigIntBinopOpKind::Add;
        match node.operation() {
            Operation::Add => {
                kind = BigIntBinopOpKind::Add;
            }
            Operation::Subtract => {
                kind = BigIntBinopOpKind::Sub;
            }
            Operation::Multiply => {
                kind = BigIntBinopOpKind::Mul;
            }
            Operation::Divide => {
                kind = BigIntBinopOpKind::Div;
            }
            Operation::Modulus => {
                kind = BigIntBinopOpKind::Mod;
            }
            Operation::BitwiseAnd => {
                kind = BigIntBinopOpKind::BitwiseAnd;
            }
            Operation::BitwiseOr => {
                kind = BigIntBinopOpKind::BitwiseOr;
            }
            Operation::BitwiseXor => {
                kind = BigIntBinopOpKind::BitwiseXor;
            }
            Operation::ShiftLeft => {
                kind = BigIntBinopOpKind::ShiftLeft;
            }
            Operation::ShiftRight => {
                kind = BigIntBinopOpKind::ShiftRightArithmetic;
            }
            _ => {
                unreachable!();
            }
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_bigint(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .bigint_binop(
                        self.map_input_as::<BigInt>(node.left_input(), true),
                        self.map_input_as::<BigInt>(node.right_input(), true),
                        frame_state,
                        kind,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        &self,
        node: Ptr<BigIntCompare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut kind = BigIntComparisonOpKind::Equal;
        match node.operation() {
            Operation::Equal => {
                kind = BigIntComparisonOpKind::Equal;
            }
            Operation::LessThan => {
                kind = BigIntComparisonOpKind::LessThan;
            }
            Operation::LessThanOrEqual => {
                kind = BigIntComparisonOpKind::LessThanOrEqual;
            }
            _ => {
                unreachable!();
            }
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .bigint_comparison(
                        self.map_input_as::<BigInt>(node.left_input(), true),
                        self.map_input_as::<BigInt>(node.right_input(), true),
                        kind,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_negate(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_bigint(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .bigint_negate(self.map_input_as::<BigInt>(node.value_input(), true)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_equal(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tagged_equal(
                            V::from_op_index(self.map_input(node.left_input(), true)),
                            V::from_op_index(self.map_input(node.right_input(), true)),
                        ),
                    false,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_not_equal(
        &self,
        node: Ptr<TaggedNotEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tagged_equal(
                            V::from_op_index(self.map_input(node.left_input(), true)),
                            V::from_op_index(self.map_input(node.right_input(), true)),
                        ),
                    /* flip */ true,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_undetectable(
        &self,
        node: Ptr<TestUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut assumption = ObjectIsOpInputAssumptions::None;
        match node.check_type() {
            CheckType::CheckHeapObject => {
                assumption = ObjectIsOpInputAssumptions::None;
            }
            CheckType::OmitHeapObjectCheck => {
                assumption = ObjectIsOpInputAssumptions::HeapObject;
            }
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).object_is(
                    V::from_op_index(self.map_input(node.value_input(), true)),
                    ObjectIsOpKind::Undetectable,
                    assumption,
                ),
                false,
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_type_of(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult {
        let input = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        let result: V<Boolean> = match node.literal() {
            LiteralFlag::Number => {
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is(input, ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None),
                    false,
                )
            }
            LiteralFlag::String => {
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is(input, ObjectIsOpKind::String, ObjectIsOpInputAssumptions::None),
                    false,
                )
            }
            LiteralFlag::Symbol => {
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is(input, ObjectIsOpKind::Symbol, ObjectIsOpInputAssumptions::None),
                    false,
                )
            }
            LiteralFlag::BigInt => {
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is(input, ObjectIsOpKind::BigInt, ObjectIsOpInputAssumptions::None),
                    false,
                )
            }
            LiteralFlag::Function => {
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is(input, ObjectIsOpKind::DetectableCallable, ObjectIsOpInputAssumptions::None),
                    false,
                )
            }
            LiteralFlag::Boolean => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .select::<True, _>(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .root_equal(input, RootIndex::TrueValue, self.isolate),
                        ),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant(self.local_factory.true_value()),
                        self.convert_word32_to_js_bool(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .root_equal(input, RootIndex::FalseValue, self.isolate),
                            false,
                        ),
                        RegisterRepresentation::tagged(),
                        BranchHint::None,
                        SelectOpImplementation::ForceBranch,
                    )
            }
            LiteralFlag::Undefined => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .select::<False, _>(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .root_equal(input, RootIndex::NullValue, self.isolate),
                        ),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant(self.local_factory.false_value()),
                        self.convert_word32_to_js_bool(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .object_is(
                                input,
                                ObjectIsOpKind::Undetectable,
                                ObjectIsOpInputAssumptions::None,
                            ),
                            false,
                        ),
                        RegisterRepresentation::tagged(),
                        BranchHint::None,
                        SelectOpImplementation::ForceBranch,
                    )
            }
            LiteralFlag::Object => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .select::<True, _>(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .object_is(
                                input,
                                ObjectIsOpKind::NonCallable,
                                ObjectIsOpInputAssumptions::None,
                            ),
                        ),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant(self.local_factory.true_value()),
                        self.convert_word32_to_js_bool(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .root_equal(input, RootIndex::NullValue, self.isolate),
                            false,
                        ),
                        RegisterRepresentation::tagged(),
                        BranchHint::None,
                        SelectOpImplementation::ForceBranch,
                    )
            }
            LiteralFlag::Other => {
                // Should never be emitted.
                unreachable!()
            }
        };
        self.set_map(node.base.base.p(), V::from_v_boolean(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_detectable_callable(
        &self,
        node: Ptr<CheckDetectableCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let receiver = V::<Object>::from_op_index(self.map_input(node.receiver_input(), true));
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut assumptions = ObjectIsOpInputAssumptions::None;
        match node.check_type() {
            CheckType::CheckHeapObject => {
                assumptions = ObjectIsOpInputAssumptions::None;
            }
            CheckType::OmitHeapObjectCheck => {
                assumptions = ObjectIsOpInputAssumptions::HeapObject;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).object_is(
                    receiver,
                    ObjectIsOpKind::DetectableCallable,
                    assumptions,
                ),
                frame_state,
                DeoptimizeReason::NotDetectableReceiver,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_receiver_or_null_or_undefined(
        &self,
        node: Ptr<CheckJSReceiverOrNullOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let object = V::<Object>::from_op_index(self.map_input(node.object_input(), true));
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut assumptions = ObjectIsOpInputAssumptions::None;
        match node.check_type() {
            CheckType::CheckHeapObject => {
                assumptions = ObjectIsOpInputAssumptions::None;
            }
            CheckType::OmitHeapObjectCheck => {
                assumptions = ObjectIsOpInputAssumptions::HeapObject;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).object_is(
                    object,
                    ObjectIsOpKind::ReceiverOrNullOrUndefined,
                    assumptions,
                ),
                frame_state,
                DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_to_boolean_true(
        &self,
        node: Ptr<BranchIfToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let assumption: TruncateJSPrimitiveToUntaggedOpInputAssumptions =
            if matches!(node.check_type(), CheckType::CheckHeapObject) {
                TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object
            } else {
                TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject
            };
        let condition = self.to_bit(node.condition_input(), assumption);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_compare(
        &self,
        node: Ptr<BranchIfInt32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.convert_compare_word32(
            node.left_input(),
            node.right_input(),
            node.operation(),
            GraphBuildingNodeProcessorSign::Signed,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.convert_compare_word32(
            node.left_input(),
            node.right_input(),
            node.operation(),
            GraphBuildingNodeProcessorSign::Unsigned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_compare(
        &self,
        node: Ptr<BranchIfFloat64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.convert_compare_float64(
            node.left_input(),
            node.right_input(),
            node.operation(),
            GraphBuildingNodeProcessorSign::Signed,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_to_boolean_true(
        &self,
        node: Ptr<BranchIfInt32ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = V::<Word32>::from_op_index(self.map_input(node.condition_input(), true));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_bitwise_and_non_zero(
        &self,
        node: Ptr<BranchIfInt32BitwiseAndNonZero>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let masked = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .word32_bitwise_and(
                ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                <ConstOrV<Word32, u32>>::new(node.mask() as u32),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            masked,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int_ptr_to_boolean_true(
        &self,
        node: Ptr<BranchIfIntPtrToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .equal(
                V::from_op_index(self.map_input(node.condition_input(), true)),
                V::from_v_word64_word_with_bits(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .int_ptr_constant(0),
                ),
                RegisterRepresentation::word_ptr(),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_false()),
            self.map(node.if_true()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_branch_if_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.float64_to_bit(V::from_op_index(self.map_input(node.condition_input(), true)));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_branch_if_holey_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.float64_to_bit(V::from_op_index(self.map_input(node.condition_input(), true)));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_hole(
        &self,
        node: Ptr<BranchIfFloat64IsHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .float64_is_hole(V::from_op_index(self.map_input(node.condition_input(), true)));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_undefined_or_hole(
        &self,
        node: Ptr<BranchIfFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = V::<Float64>::from_op_index(self.map_input(node.condition_input(), true));
        let undefined_condition =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .float64_is_undefined(input);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).goto_if_word32(
            undefined_condition,
            self.map(node.if_true()),
            BranchHint::None,
        );
        let hole_condition =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .float64_is_hole(V::from_op_index(self.map_input(node.condition_input(), true)));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            hole_condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .tagged_equal(
                V::from_op_index(self.map_input(node.left_input(), true)),
                V::from_op_index(self.map_input(node.right_input(), true)),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_typed_array_bounds(
        &self,
        node: Ptr<BranchIfTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_int32_to_int_ptr(ConstOrV::from_v(self.map_input_as::<Word32>(node.index_input(), true)));
        let length = self.map_input_as::<Word64>(node.length_input(), true);
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .uint_ptr_less_than(ConstOrV::from_v(index), ConstOrV::from_v(length));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_root_constant(
        &self,
        node: Ptr<BranchIfRootConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.root_equal(node.condition_input(), node.root_index());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            condition,
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undefined_or_null(
        &self,
        node: Ptr<BranchIfUndefinedOrNull>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).goto_if_word32(
            self.root_equal(node.condition_input(), RootIndex::UndefinedValue),
            self.map(node.if_true()),
            BranchHint::None,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            self.root_equal(node.condition_input(), RootIndex::NullValue),
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undetectable(
        &self,
        node: Ptr<BranchIfUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut assumption = ObjectIsOpInputAssumptions::None;
        match node.check_type() {
            CheckType::CheckHeapObject => {
                assumption = ObjectIsOpInputAssumptions::None;
            }
            CheckType::OmitHeapObjectCheck => {
                assumption = ObjectIsOpInputAssumptions::HeapObject;
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).object_is(
                V::from_op_index(self.map_input(node.condition_input(), true)),
                ObjectIsOpKind::Undetectable,
                assumption,
            ),
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_smi(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .is_smi(V::from_op_index(self.map_input(node.condition_input(), true))),
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_js_receiver(
        &self,
        node: Ptr<BranchIfJSReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).goto_if_word32(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .is_smi(V::from_op_index(self.map_input(node.condition_input(), true))),
            self.map(node.if_false()),
            BranchHint::None,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).branch_word32(
            rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer)
                .js_any_is_not_primitive(V::from_op_index(self.map_input(node.condition_input(), true))),
            self.map(node.if_true()),
            self.map(node.if_false()),
            BranchHint::None,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_switch(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult {
        if self.is_visiting_generator_main_switch {
            // This is the main resume-switch for a generator, and some of its target
            // bypass loop headers. We need to re-route the destinations to the
            // bypassed loop headers, where secondary switches will be inserted.

            let cases = self.asm().output_graph().graph_zone().allocate_array::<SwitchOpCase>(node.size() as usize);
            rt::dcheck!(0 == node.value_base());
            let mut i: i32 = 0;
            while i < node.size() {
                let target = node.targets().offset(i as isize).block_ptr();
                if self.generator_analyzer.jump_bypasses_header(target) {
                    let mut new_dst = self.asm().new_block();
                    let innermost_bypassed_header = self.generator_analyzer.get_innermost_bypassed_header(target);
                    self.pre_loop_generator_blocks.index_copy(innermost_bypassed_header.p()).push_back(Ptr::to(
                        &mut GeneratorSplitEdge {
                            pre_loop_dst: new_dst,
                            inside_loop_target: self.map(target),
                            switch_value: i,
                        },
                    ));
                    // {innermost_bypassed_header} is only the innermost bypassed header.
                    // We also need to record bypasses of outer headers. In the end, we
                    // want this main Switch to go to before the outermost header, which
                    // will dispatch to the next inner loop, and so on until the innermost
                    // loop header and then to the initial destination.
                    let mut bypassed_header = self.generator_analyzer.get_loop_header(innermost_bypassed_header);
                    while !bypassed_header.is_null() {
                        let prev_loop_dst = self.asm().new_block();
                        self.pre_loop_generator_blocks.index_copy(bypassed_header.p()).push_back(Ptr::to(
                            &mut GeneratorSplitEdge {
                                pre_loop_dst: prev_loop_dst,
                                inside_loop_target: new_dst,
                                switch_value: i,
                            },
                        ));
                        new_dst = prev_loop_dst;
                        bypassed_header = self.generator_analyzer.get_loop_header(bypassed_header);
                    }
                    *cases.offset(i as isize).m() = SwitchOpCase::new(i, new_dst, BranchHint::None);
                } else {
                    *cases.offset(i as isize).m() = SwitchOpCase::new(i, self.map(target), BranchHint::None);
                }
                i += 1;
            }
            let mut default_block = self.asm().new_block();
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).switch(
                V::from_op_index(self.map_input(node.value_input(), true)),
                vector_of_with_size(cases, node.size() as usize),
                default_block,
                BranchHint::None,
            );
            self.asm().bind(default_block);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
            return ProcessResult::Continue;
        }
        let cases = self.asm().output_graph().graph_zone().allocate_array::<SwitchOpCase>(node.size() as usize);
        let case_value_base = node.value_base();
        let mut i: i32 = 0;
        while i < node.size() {
            *cases.offset(i as isize).m() = SwitchOpCase::new(
                i.wrapping_add(case_value_base),
                self.map(node.targets().offset(i as isize).block_ptr()),
                BranchHint::None,
            );
            i += 1;
        }
        let mut emit_default_block = false;
        let default_block: Ptr<Block>;
        if node.has_fallthrough() {
            default_block = self.map(state.next_block());
        } else {
            default_block = self.asm().new_block();
            emit_default_block = true;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).switch(
            V::from_op_index(self.map_input(node.value_input(), true)),
            vector_of_with_size(cases, node.size() as usize),
            default_block,
            BranchHint::None,
        );
        if emit_default_block {
            self.asm().bind(default_block);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        &self,
        node: Ptr<CheckedSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .checked_smi_untag(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_untag(
        &self,
        node: Ptr<UnsafeSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .untag_smi(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int32(
        &self,
        node: Ptr<CheckedSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int32_to_smi_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_uint32(
        &self,
        node: Ptr<CheckedSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_uint32_to_smi_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int_ptr(
        &self,
        node: Ptr<CheckedSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int_ptr_to_smi_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_smi_tag_float64(
        &self,
        node: Ptr<CheckedSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let as_int32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.cast(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int32_to_smi_or_deopt(
                        as_int32,
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_smi_tag_holey_float64(
        &self,
        node: Ptr<CheckedSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let as_int32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.cast(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int32_to_smi_or_deopt(
                        as_int32,
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int32(
        &self,
        node: Ptr<UnsafeSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tag_smi(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_float64(
        &self,
        node: Ptr<UnsafeSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let value = self.map_input_as::<Float64>(node.value_input(), true);
        let result_int32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .js_truncate_float64_to_word32(ConstOrV::from_v(value));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tag_smi(ConstOrV::from_v(result_int32)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_holey_float64(
        &self,
        node: Ptr<UnsafeSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let value = self.map_input_as::<Float64>(node.value_input(), true);
        let result_int32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .js_truncate_float64_to_word32(ConstOrV::from_v(value));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tag_smi(ConstOrV::from_v(result_int32)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_uint32(
        &self,
        node: Ptr<UnsafeSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .tag_smi(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int_ptr(
        &self,
        node: Ptr<UnsafeSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(388844115): Rename the int_ptr in Maglev to make it clear it's
        // non-negative.
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_smi(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).tag_smi(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .truncate_word_ptr_to_word32(ConstOrV::from_op_index(
                                self.map_input(node.value_input(), true),
                            )),
                    ),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_add(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        &self,
        node: Ptr<Int32Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_sub(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        &self,
        node: Ptr<Int32Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_mul(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide(
        &self,
        node: Ptr<Int32Divide>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(victorgomes): Since ARM and X64 treat this differently, maybe
        // Turbolev should lowered this div much later.
        let lhs = V::<Word32>::from_op_index(self.map_input(node.left_input(), true));
        let rhs = V::<Word32>::from_op_index(self.map_input(node.right_input(), true));
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_equal(<ConstOrV<Word32, u32>>::from_v(rhs), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                // Truncated value of anything divided by 0 is 0.
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(0),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_equal(
                                    <ConstOrV<Word32, u32>>::from_v(rhs),
                                    <ConstOrV<Word32, u32>>::new(u32::MAX),
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // Return -left if right = -1.
                        // This avoids a hardware exception if left = INT32_MIN.
                        // Int32Divide returns a truncated value and according to
                        // ecma262#sec-toint32, the truncated value of INT32_MIN
                        // is INT32_MIN.
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_sub(<ConstOrV<Word32, u32>>::new(0), ConstOrV::from_v(lhs)),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .int32_div(ConstOrV::from_v(lhs), ConstOrV::from_v(rhs)),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_overflown_bits(
        &self,
        node: Ptr<Int32MultiplyOverflownBits>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .int32_mul_overflown_bits(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Just lower it as Float64Add.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_add(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_add_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_sub_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_mul_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::CheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        &self,
        node: Ptr<Int32DivideWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_div_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::CheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        &self,
        node: Ptr<Int32ModulusWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_mod_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::CheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        &self,
        node: Ptr<Int32Increment>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Turboshaft doesn't have a dedicated Increment operation; we use a regular
        // addition instead.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_add(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(1),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        &self,
        node: Ptr<Int32Decrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Turboshaft doesn't have a dedicated Decrement operation; we use a regular
        // addition instead.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_sub(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(1),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        &self,
        node: Ptr<Int32IncrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have a dedicated Increment operation; we use a regular
        // addition instead.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_add_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(1),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        &self,
        node: Ptr<Int32DecrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have a dedicated Decrement operation; we use a regular
        // addition instead.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_sub_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(1),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        &self,
        node: Ptr<Int32NegateWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // Turboshaft doesn't have an Int32NegateWithOverflow operation, but
        // Turbofan emits multiplications by -1 for this, so using this as well
        // here.
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_mul_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(u32::MAX),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::CheckForMinusZero,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_count_leading_zeros(
        &self,
        node: Ptr<Int32CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_count_leading_zeros(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_count_leading_zeros(
        &self,
        node: Ptr<TaggedCountLeadingZeros>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        let value = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_count_leading_zeros(ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .untag_smi(V::cast(value)),
                        )),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_count_leading_zeros(ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .js_truncate_float64_to_word32(ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .load_heap_number_value(V::cast(value)),
                            )),
                        )),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_count_leading_zeros(
        &self,
        node: Ptr<Float64CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_count_leading_zeros(ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .js_truncate_float64_to_word32(ConstOrV::from_op_index(
                                self.map_input(node.value_input(), true),
                            )),
                    )),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_add(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_sub(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_mul(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        &self,
        node: Ptr<Float64Divide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_div(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_modulus(
        &self,
        node: Ptr<Float64Modulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_mod(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        &self,
        node: Ptr<Float64Exponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_power(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_min(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_min(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_max(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_max(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_bitwise_or(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_bitwise_xor(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_op_index(self.map_input(node.right_input(), true)),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut right = V::<Word32>::from_op_index(self.map_input(node.right_input(), true));
        if !SupportedOperations::word32_shift_is_safe() {
            right = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_bitwise_and(ConstOrV::from_v(right), <ConstOrV<Word32, u32>>::new(0x1f));
        }
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_shift_left(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_v(right),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut right = V::<Word32>::from_op_index(self.map_input(node.right_input(), true));
        if !SupportedOperations::word32_shift_is_safe() {
            right = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_bitwise_and(ConstOrV::from_v(right), <ConstOrV<Word32, u32>>::new(0x1f));
        }
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_shift_right_arithmetic(
                        ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                        ConstOrV::from_v(right),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut right = V::<Word32>::from_op_index(self.map_input(node.right_input(), true));
        if !SupportedOperations::word32_shift_is_safe() {
            // JavaScript spec says that the right-hand side of a shift should be
            // taken modulo 32. Some architectures do this automatically, some
            // don't. For those that don't, which do this modulo 32 with a `& 0x1f`.
            right = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_bitwise_and(ConstOrV::from_v(right), <ConstOrV<Word32, u32>>::new(0x1f));
        }
        let ts_op = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .word32_shift_right_logical(
                ConstOrV::from_op_index(self.map_input(node.left_input(), true)),
                ConstOrV::from_v(right),
            );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_word32_word_with_bits(ts_op));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_not(
        &self,
        node: Ptr<Int32BitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Turboshaft doesn't have a bitwise Not operator; we instead use "^ -1".
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_bitwise_xor(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(u32::MAX),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_abs_with_overflow(
        &self,
        node: Ptr<Int32AbsWithOverflow>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = V::<Word32>::from_op_index(self.map_input(node.value_input(), true));
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::object!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, ConstOrV<Word32, u32>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), <ConstOrV<Word32, u32>>::from_v(input)));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .int32_less_than(<ConstOrV<Word32, u32>>::from_v(input), <ConstOrV<Word32, u32>>::new(0)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                let result_with_ovf =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .int32_mul_check_overflow(ConstOrV::from_v(input), <ConstOrV<Word32, u32>>::new(u32::MAX));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .projection::<1, _, 32>(result_with_ovf),
                        frame_state,
                        DeoptimizeReason::Overflow,
                        NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    );
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .projection::<0, _, 32>(result_with_ovf),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_negate(
        &self,
        node: Ptr<Float64Negate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_negate(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_abs(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_abs(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round(
        &self,
        node: Ptr<Float64Round>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if matches!(node.kind(), Float64RoundKind::Floor) {
            self.set_map(
                node.base.base.p(),
                V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_round_down(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
                ),
            );
        } else if matches!(node.kind(), Float64RoundKind::Ceil) {
            self.set_map(
                node.base.base.p(),
                V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_round_up(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
                ),
            );
        } else if matches!(node.kind(), Float64RoundKind::Trunc) {
            self.set_map(
                node.base.base.p(),
                V::from_v_float64(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_round_to_zero(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
                ),
            );
        } else {
            rt::dcheck!(matches!(node.kind(), Float64RoundKind::Nearest));
            // Nearest rounds to +infinity on ties. We emulate this by rounding up and
            // adjusting if the difference exceeds 0.5 (like SimplifiedLowering does
            // for lower Float64Round).
            let input = self.map_input(node.value_input(), true);
            rt::object!(ScopedVar<Float64, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Float64, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, ConstOrV<Float64, f64>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), <ConstOrV<Float64, f64>>::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).float64_round_up(ConstOrV::from_op_index(input)))));
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_bind_if_not(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .float64_less_than_or_equal(
                                <ConstOrV<Float64, f64>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .float64_sub(
                                        result.to_const_or_v::<f64, RequiredOptimizationReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            >,
                                        >>(),
                                        <ConstOrV<Float64, f64>>::new(0.5),
                                    ),
                                ),
                                <ConstOrV<Float64, f64>>::from_op_index(input),
                            ),
                            BranchHint::None,
                        ),
                        state.p(),
                    )
                {
                    result.assign::<ConstOrV<Float64, f64>, RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >, List1RequiredOptimizationReducer>(<ConstOrV<Float64, f64>>::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_sub(
                                result.to_const_or_v::<f64, RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >>(),
                                <ConstOrV<Float64, f64>>::new(1.0),
                            ),
                    ));
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_finish_if_block(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_end_if(state.p());
            }
            self.set_map(
                node.base.base.p(),
                result.to_v_2::<Any, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >>(),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round_to_float32(
        &self,
        node: Ptr<Float64RoundToFloat32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float32_to_float64(ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .truncate_float64_to_float32(ConstOrV::from_op_index(
                                self.map_input(node.value_input(), true),
                            )),
                    )),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        &self,
        node: Ptr<Float64Ieee754Unary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut kind = FloatUnaryOpKind::Abs;
        match node.ieee_function() {
            Float64Ieee754UnaryIeee754Function::Acos => {
                kind = FloatUnaryOpKind::Acos;
            }
            Float64Ieee754UnaryIeee754Function::Acosh => {
                kind = FloatUnaryOpKind::Acosh;
            }
            Float64Ieee754UnaryIeee754Function::Asin => {
                kind = FloatUnaryOpKind::Asin;
            }
            Float64Ieee754UnaryIeee754Function::Asinh => {
                kind = FloatUnaryOpKind::Asinh;
            }
            Float64Ieee754UnaryIeee754Function::Atan => {
                kind = FloatUnaryOpKind::Atan;
            }
            Float64Ieee754UnaryIeee754Function::Atanh => {
                kind = FloatUnaryOpKind::Atanh;
            }
            Float64Ieee754UnaryIeee754Function::Cbrt => {
                kind = FloatUnaryOpKind::Cbrt;
            }
            Float64Ieee754UnaryIeee754Function::Cos => {
                kind = FloatUnaryOpKind::Cos;
            }
            Float64Ieee754UnaryIeee754Function::Cosh => {
                kind = FloatUnaryOpKind::Cosh;
            }
            Float64Ieee754UnaryIeee754Function::Exp => {
                kind = FloatUnaryOpKind::Exp;
            }
            Float64Ieee754UnaryIeee754Function::Expm1 => {
                kind = FloatUnaryOpKind::Expm1;
            }
            Float64Ieee754UnaryIeee754Function::Log => {
                kind = FloatUnaryOpKind::Log;
            }
            Float64Ieee754UnaryIeee754Function::Log1p => {
                kind = FloatUnaryOpKind::Log1p;
            }
            Float64Ieee754UnaryIeee754Function::Log10 => {
                kind = FloatUnaryOpKind::Log10;
            }
            Float64Ieee754UnaryIeee754Function::Log2 => {
                kind = FloatUnaryOpKind::Log2;
            }
            Float64Ieee754UnaryIeee754Function::Sin => {
                kind = FloatUnaryOpKind::Sin;
            }
            Float64Ieee754UnaryIeee754Function::Sinh => {
                kind = FloatUnaryOpKind::Sinh;
            }
            Float64Ieee754UnaryIeee754Function::Tan => {
                kind = FloatUnaryOpKind::Tan;
            }
            Float64Ieee754UnaryIeee754Function::Tanh => {
                kind = FloatUnaryOpKind::Tanh;
            }
        }
        self.set_map(
            node.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_unary(V::from_op_index(self.map_input(node.value_input(), true)), kind),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        &self,
        node: Ptr<Float64Ieee754Binary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut kind = FloatBinopOpKind::Add;
        match node.ieee_function() {
            Float64Ieee754BinaryIeee754Function::Atan2 => {
                kind = FloatBinopOpKind::Atan2;
            }
            Float64Ieee754BinaryIeee754Function::Power => {
                kind = FloatBinopOpKind::Power;
            }
        }
        self.set_map(
            node.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_binary(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        kind,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_sqrt(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_sqrt(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        &self,
        node: Ptr<CheckedSmiIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .bitcast_word32_to_smi(V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_add_deopt_on_overflow(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .bitcast_smi_to_word32_2(V::from_op_index(self.map_input(node.value_input(), true))),
                        ),
                        <ConstOrV<Word32, u32>>::new(Smi::from_int(1).ptr() as u32),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_smi(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        &self,
        node: Ptr<CheckedSmiDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .bitcast_word32_to_smi(V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_signed_sub_deopt_on_overflow(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .bitcast_smi_to_word32_2(V::from_op_index(self.map_input(node.value_input(), true))),
                        ),
                        <ConstOrV<Word32, u32>>::new(Smi::from_int(1).ptr() as u32),
                        frame_state,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    ),
            ));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_smi(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_add(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_add(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        &self,
        node: Ptr<GenericLessThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_less_than_or_equal(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        &self,
        node: Ptr<GenericStrictEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_strict_equal(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        &self,
        node: Ptr<GenericGreaterThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_greater_than_or_equal(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        &self,
        node: Ptr<GenericShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_shift_right_logical(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        &self,
        node: Ptr<GenericShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_shift_right(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        &self,
        node: Ptr<GenericLessThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_less_than(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        &self,
        node: Ptr<GenericBitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_bitwise_or(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        &self,
        node: Ptr<GenericGreaterThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_greater_than(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        &self,
        node: Ptr<GenericBitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_bitwise_and(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        &self,
        node: Ptr<GenericDivide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_divide(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_equal(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_equal(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        &self,
        node: Ptr<GenericMultiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_multiply(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        &self,
        node: Ptr<GenericBitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_bitwise_xor(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        &self,
        node: Ptr<GenericShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_shift_left(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        &self,
        node: Ptr<GenericSubtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_subtract(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        &self,
        node: Ptr<GenericModulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_modulus(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        &self,
        node: Ptr<GenericExponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_exponentiate(
                        V::from_op_index(self.map_input(node.left_input(), true)),
                        V::from_op_index(self.map_input(node.right_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        &self,
        node: Ptr<GenericIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_increment(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        &self,
        node: Ptr<GenericBitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_bitwise_not(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        &self,
        node: Ptr<GenericNegate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_negate(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        &self,
        node: Ptr<GenericDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(
                self.p(),
                node.base.base.base.base.base.base.base.p()
            )
        );
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .generic_decrement(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        self.should_lazy_deopt_on_throw(node.base.base.base.base.base.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        &self,
        node: Ptr<ToNumberOrNumeric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(throwing_scope = GraphBuildingNodeProcessorThrowingScope::construct(self.p(), node.base.base.p()));
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(node.lazy_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .to_number_or_numeric(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        V::from_v_native_context(self.native_context()),
                        node.mode(),
                        self.should_lazy_deopt_on_throw(node.base.base.p()),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_logical_not(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult {
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .tagged_equal(
                V::from_op_index(self.map_input(node.value_input(), true)),
                V::from_v_true(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(self.local_factory.true_value()),
                ),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(condition, /* flip */ true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let assumption: TruncateJSPrimitiveToUntaggedOpInputAssumptions =
            if matches!(node.check_type(), CheckType::CheckHeapObject) {
                TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object
            } else {
                TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject
            };
        let condition = self.to_bit(node.value_input(), assumption);
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(condition, /* flip */ true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut input_assumptions = TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt;
        match node.check_type() {
            CheckType::CheckHeapObject => {
                input_assumptions = TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object;
            }
            CheckType::OmitHeapObjectCheck => {
                input_assumptions = TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject;
            }
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word32_to_js_bool(self.to_bit(node.value_input(), input_assumptions), false),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_boolean(
        &self,
        node: Ptr<Int32ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word32_to_js_bool(V::from_op_index(self.map_input(node.value_input(), true)), node.flip()),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_boolean(
        &self,
        node: Ptr<IntPtrToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word_ptr_to_js_bool(
                    V::from_op_index(self.map_input(node.value_input(), true)),
                    node.flip(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_boolean(
        &self,
        node: Ptr<Float64ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = self.float64_to_bit(V::from_op_index(self.map_input(node.value_input(), true)));
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(self.convert_word32_to_js_bool(condition, node.flip())),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        &self,
        node: Ptr<Int32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let number: V<Number> = match node.conversion_mode() {
            NumberConversionMode::CanonicalizeSmi => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int32_to_number(V::from_op_index(self.map_input(node.value_input(), true)))
            }
            NumberConversionMode::ForceHeapNumber => V::<Number>::from_v_heap_number(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int32_to_heap_number(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        };
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_number(number));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        &self,
        node: Ptr<Uint32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_number(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_uint32_to_number(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        &self,
        node: Ptr<IntPtrToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_number(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_int_ptr_to_number(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        &self,
        node: Ptr<Float64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_number(
                self.float64_to_tagged(
                    V::from_op_index(self.map_input(node.value_input(), true)),
                    node.conversion_mode(),
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        &self,
        node: Ptr<HoleyFloat64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::<Any>::from_v_smi_union(self.holey_float64_to_tagged(
                V::from_op_index(self.map_input(node.value_input(), true)),
                node.conversion_mode(),
            )),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_is_undefined_or_hole(
        &self,
        node: Ptr<HoleyFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_boolean(
                self.convert_word32_to_js_bool(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_is_undefined_or_hole(V::from_op_index(self.map_input(node.value_input(), true))),
                    false,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_float64(
        &self,
        node: Ptr<CheckedNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        kind,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    /// The narrowest kind that still admits everything the conversion is allowed
    /// to assume about its input.
    #[inline]
    pub unsafe fn js_primitive_kind_for(
        assumed_input_type: NodeType,
    ) -> ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind {
        if node_type_is(assumed_input_type, node_type::NUMBER, NodeTypeIsVariant::AllowNone) {
            return ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
        }
        if node_type_is(assumed_input_type, node_type::NUMBER_OR_BOOLEAN, NodeTypeIsVariant::AllowNone) {
            return ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean;
        }
        if node_type_is(assumed_input_type, node_type::NUMBER_OR_UNDEFINED, NodeTypeIsVariant::AllowNone) {
            return ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined;
        }
        rt::dcheck!(node_type_is(assumed_input_type, node_type::NUMBER_OR_ODDBALL, NodeTypeIsVariant::AllowNone));
        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let kind = Self::js_primitive_kind_for(node.assumed_input_type());
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        kind,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *node.eager_deopt_info_mut().feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let kind = Self::js_primitive_kind_for(node.assumed_input_type());
        // V8_ENABLE_UNDEFINED_DOUBLE
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        kind,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::HoleyFloat64,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *node.eager_deopt_info_mut().feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_to_float64(
        &self,
        node: Ptr<UnsafeNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // `node->assumed_input_type()` doesn't matter here, since for both
        // HeapNumbers and Oddballs, the Float64 value is at the same index (and
        // this node never deopts, regardless of its input).
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // `node->assumed_input_type()` doesn't matter here, since for both
        // HeapNumbers and Oddballs, the Float64 value is at the same index (and
        // this node never deopts, regardless of its input).
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // `node->assumed_input_type()` doesn't matter here, since for both
        // HeapNumbers and Oddballs, the Float64 value is at the same index (and
        // this node never deopts, regardless of its input).
        self.set_map(
            node.base.base.p(),
            V::from_v_untagged(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        &self,
        node: Ptr<TruncateUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // This doesn't matter in Turboshaft: both Uint32 and Int32 are Word32.
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(node.value_input(), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        &self,
        node: Ptr<CheckedInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .int32_less_than(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(0),
                    ),
                frame_state,
                DeoptimizeReason::NotUint32,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(node.value_input(), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        &self,
        node: Ptr<CheckedUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .int32_less_than(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        <ConstOrV<Word32, u32>>::new(0),
                    ),
                frame_state,
                DeoptimizeReason::NotInt32,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(node.value_input(), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_int32(
        &self,
        node: Ptr<CheckedIntPtrToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // TODO(388844115): Rename the int_ptr in Maglev to make it clear it's
        // non-negative.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint_ptr_less_than_or_equal(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(i32::MAX as usize),
                    ),
                frame_state,
                DeoptimizeReason::NotInt32,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_word_ptr_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_uint32(
        &self,
        node: Ptr<CheckedIntPtrToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        // TODO(388844115): Rename the int_ptr in Maglev to make it clear it's
        // non-negative.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .uint_ptr_less_than_or_equal(
                        ConstOrV::from_op_index(self.map_input(node.value_input(), true)),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(u32::MAX as usize),
                    ),
                frame_state,
                DeoptimizeReason::NotUint32,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_word_ptr_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        &self,
        node: Ptr<UnsafeInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(node.value_input(), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        &self,
        node: Ptr<CheckedObjectToIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let feedback = NodeBase::eager_deopt_info_mut(&*node).feedback_to_update();
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .convert_js_primitive_to_untagged_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString,
                ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex,
                CheckForMinusZeroMode::CheckForMinusZero,
                *feedback,
            )
            .base;
        // UntaggedKind::ArrayIndex produces signed Word64 in Turboshaft, but
        // Maglev's CheckedObjectToIndex produces signed Int32. Ensure the value
        // fits in a signed Int32 before mapping it (negative indices are valid
        // and handled downstream by bounds checks).
        let i32_ = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .truncate_word64_to_word32(ConstOrV::from_op_index(result));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_not_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word64_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .change_int32_to_int64(ConstOrV::from_v(i32_)),
                        ),
                        ConstOrV::from_op_index(result),
                    ),
                frame_state,
                DeoptimizeReason::NotInt32,
                feedback,
            );
        if self.asm().generating_unreachable_operations() {
            return ProcessResult::Continue;
        }
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_word32_word_with_bits(i32_));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_int32_to_float64(
        &self,
        node: Ptr<ChangeInt32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_int32_to_float64(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_int32_to_holey_float64(
        &self,
        node: Ptr<ChangeInt32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_int32_to_float64(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_uint32_to_float64(
        &self,
        node: Ptr<ChangeUint32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_uint32_to_float64(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_change_uint32_to_holey_float64(
        &self,
        node: Ptr<ChangeUint32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_uint32_to_float64(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int_ptr_to_float64(
        &self,
        node: Ptr<ChangeIntPtrToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_int_ptr_to_float64(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_float64_to_int32(
        &self,
        node: Ptr<CheckedFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float64_to_int32_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_holey_float64_to_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float64_to_int32_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_float64_to_uint32(
        &self,
        node: Ptr<CheckedFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float64_to_uint32_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_holey_float64_to_uint32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .change_float64_to_uint32_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let as_word32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.deopt_if_int32_is_not_smi_word32(
            as_word32,
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        self.set_map(node.cast(), V::from_v_word32_word_with_bits(as_word32));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_checked_holey_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let as_word32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_float64_to_int32_or_deopt(
                V::from_op_index(self.map_input(node.value_input(), true)),
                frame_state,
                CheckForMinusZeroMode::CheckForMinusZero,
                *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.deopt_if_int32_is_not_smi_word32(
            as_word32,
            frame_state,
            NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
        );
        self.set_map(node.cast(), V::from_v_word32_word_with_bits(as_word32));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_float64_to_int32(
        &self,
        node: Ptr<UnsafeFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .js_truncate_float64_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .js_truncate_float64_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let feedback = *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update();
        let value = V::<Word64>::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .convert_js_primitive_to_untagged_or_deopt(
                    V::from_op_index(self.map_input(node.value_input(), true)),
                    frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    feedback,
                ),
        );
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_word64_to_word32(ConstOrV::from_v(value)),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let feedback = *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update();
        let input = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(input),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .untag_smi(V::cast(input)),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                let vf64 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_heap_number_value(V::cast(input));
                let value =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_float64_to_additive_safe_integer_or_deopt(
                            vf64,
                            frame_state,
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                            feedback,
                        );
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_word64_to_word32(ConstOrV::from_v(value)),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateFloat64AsSafeIntToInt32>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // holey_float64 shares the Float64 machine representation; the hole is a NaN
        // pattern which fails the AdditiveSafeInteger check and deopts.
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let feedback = *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update();
        let input = V::<Float64>::from_op_index(self.map_input(node.value_input(), true));
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        // Most of the integers here fit into an Int32, and to find that out takes
        // fewer instructions than to check for the larger range.
        let int32_value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(input));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(int32_value)),
                                ),
                                <ConstOrV<Float64, f64>>::from_v(input),
                            ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    int32_value,
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                let value =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_float64_to_additive_safe_integer_or_deopt(
                            input,
                            frame_state,
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                            feedback,
                        );
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_word64_to_word32(ConstOrV::from_v(value)),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.cast(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_holey_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // holey_float64 shares the Float64 machine representation; the hole is a NaN
        // pattern which fails the AdditiveSafeInteger check and deopts.
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let feedback = *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update();
        let input = V::<Float64>::from_op_index(self.map_input(node.value_input(), true));
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        // Most of the integers here fit into an Int32, and to find that out takes
        // fewer instructions than to check for the larger range.
        let int32_value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(input));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_equal(
                                <ConstOrV<Float64, f64>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .change_int32_to_float64(<ConstOrV<Word32, u32>>::from_v(int32_value)),
                                ),
                                <ConstOrV<Float64, f64>>::from_v(input),
                            ),
                        BranchHint::True,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    int32_value,
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                let value =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .change_float64_to_additive_safe_integer_or_deopt(
                            input,
                            frame_state,
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                            feedback,
                        );
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_word64_to_word32(ConstOrV::from_v(value)),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.cast(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
        if node_type_is(node.assumed_input_type(), node_type::NUMBER, NodeTypeIsVariant::AllowNone) {
            input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
        } else if node_type_is(node.assumed_input_type(), node_type::NUMBER_OR_BOOLEAN, NodeTypeIsVariant::AllowNone) {
            input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean;
        } else {
            rt::dcheck!(node_type_is(
                node.assumed_input_type(),
                node_type::NUMBER_OR_ODDBALL,
                NodeTypeIsVariant::AllowNone
            ));
            rt::dcheck!(node.assumed_input_type() != node_type::NUMBER_OR_UNDEFINED);
            input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball;
        }
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        self.set_map(
            node.base.base.p(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_js_primitive_to_word32_or_deopt(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        frame_state,
                        input_requirement,
                        *node.eager_deopt_info_mut().feedback_to_update(),
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // In Maglev, TruncateUnsafeNumberOrOddballToInt32 does the same thing for
        // both number_or_oddball and Number; except when debug_code is enabled: then,
        // Maglev inserts runtime checks ensuring that the input is indeed a Number
        // or number_or_oddball. Turboshaft doesn't typically introduce such runtime
        // checks, so we instead just lower both Number and number_or_oddball to the
        // number_or_oddball variant.
        self.set_map(
            node.base.base.p(),
            V::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map_input(node.value_input(), true)),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_float64_to_int32(
        &self,
        node: Ptr<TruncateFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .js_truncate_float64_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.cast(),
            V::from_v_word32_word_with_bits(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .js_truncate_float64_to_word32(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        &self,
        node: Ptr<Float64ToSilencedFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_silence_nan(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_float64_to_holey_float64(
        &self,
        node: Ptr<ChangeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_float64(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_silence_nan(ConstOrV::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_float64(
        &self,
        node: Ptr<CheckedHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = V::<Float64>::from_op_index(self.map_input(node.value_input(), true));
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_is_undefined_or_hole(input),
                frame_state,
                DeoptimizeReason::Hole,
                NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
            );
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_float64(input));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_float64(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = V::<Float64>::from_op_index(self.map_input(node.value_input(), true));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_float64(input));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_holey_float64(
        &self,
        node: Ptr<UnsafeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = V::<Float64>::from_op_index(self.map_input(node.value_input(), true));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_float64(input));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        &self,
        node: Ptr<ConvertHoleToUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cond = self.root_equal(node.object_input(), RootIndex::TheHoleValue);
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).select(
                    ConstOrV::from_v(cond),
                    self.undefined_value,
                    self.map_input_as::<Object>(node.object_input(), true),
                    RegisterRepresentation::tagged(),
                    BranchHint::None,
                    SelectOpImplementation::ForceBranch,
                ),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        &self,
        node: Ptr<ConvertReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            non_js_receiver = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let receiver = V::<Object>::from_op_index(self.map_input(node.receiver_input(), true));
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .is_smi(receiver),
                BranchHint::None
            ),
            non_js_receiver,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer)
                    .js_any_is_not_primitive(V::cast(receiver)),
                BranchHint::None
            ),
            done,
            receiver,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        if !matches!(node.mode(), ConvertReceiverMode::NotNullOrUndefined) {
            rt::object!(
                convert_global_proxy = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .root_equal(receiver, RootIndex::UndefinedValue, self.isolate),
                    BranchHint::None
                ),
                convert_global_proxy,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .root_equal(receiver, RootIndex::NullValue, self.isolate),
                    BranchHint::None
                ),
                non_js_receiver,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
            goto_3!(self, convert_global_proxy, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_label(convert_global_proxy, SourceLocation::current_if_debug())
                .parts();
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_goto(
                    done,
                    Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSGlobalProxy>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant::<JSGlobalProxy, Handle_2<JSGlobalProxy>>(
                            node.native_context().global_proxy_object(self.broker).object(),
                        ),
                    )),
                );
        } else {
            goto_3!(self, non_js_receiver, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(non_js_receiver, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, JSReceiver>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .call_builtin_context(
                            V::<Context>::from_v_native_context(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .heap_constant::<NativeContext, Handle_2<NativeContext>>(
                                    node.native_context().object(),
                                ),
                            ),
                            Ptr::to(&mut ToObjectArguments { input: V::from_v_js_primitive(V::cast(receiver)) }),
                        ),
                )),
            );
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(result));
        ProcessResult::Continue
    }

    pub const MIN_CLAMPED_UINT8: i32 = 0;

    pub const MAX_CLAMPED_UINT8: i32 = 255;

    #[inline]
    pub unsafe fn int32_to_uint8_clamped(&self, value: V<Word32>) -> V<Word32> {
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .int32_less_than(
                                <ConstOrV<Word32, u32>>::from_v(value),
                                <ConstOrV<Word32, u32>>::new(Self::MIN_CLAMPED_UINT8 as u32),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(Self::MIN_CLAMPED_UINT8),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .int32_less_than(
                                    <ConstOrV<Word32, u32>>::from_v(value),
                                    <ConstOrV<Word32, u32>>::new(Self::MAX_CLAMPED_UINT8 as u32),
                                ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(value)
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_constant_i32(Self::MAX_CLAMPED_UINT8),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >>()
    }

    #[inline]
    pub unsafe fn float64_to_uint8_clamped(&self, value: V<Float64>) -> V<Word32> {
        if SupportedOperations::float64_min_max() {
            // ToUint8Clamp, branchless: clamp to [0, 255], round ties to even,
            // truncate. NaN is correct with either NaN semantics of Float64Min/Max:
            // if it propagates through the clamping, js_truncate_float64_to_word32 maps
            // it to 0; if min/max ignore it, it was already clamped to 0.
            let clamped = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .float64_min(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_max(
                                ConstOrV::from_v(value),
                                <ConstOrV<Float64, f64>>::new(Self::MIN_CLAMPED_UINT8 as f64),
                            ),
                    ),
                    <ConstOrV<Float64, f64>>::new(Self::MAX_CLAMPED_UINT8 as f64),
                );
            return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .js_truncate_float64_to_word32(ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_round_ties_even(ConstOrV::from_v(clamped)),
                ));
        }
        // Without native Float64Min/Max, the branchless version lowers to a long
        // branchy sequence; use an explicit comparison chain instead.
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_less_than(
                                <ConstOrV<Float64, f64>>::from_v(value),
                                <ConstOrV<Float64, f64>>::new(Self::MIN_CLAMPED_UINT8 as f64),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(Self::MIN_CLAMPED_UINT8),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .float64_less_than(
                                    <ConstOrV<Float64, f64>>::new(Self::MAX_CLAMPED_UINT8 as f64),
                                    <ConstOrV<Float64, f64>>::from_v(value),
                                ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_constant_i32(Self::MAX_CLAMPED_UINT8),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_else(state.p())
                    {
                        // Note that this case handles values that are in range of Clamped Uint8
                        // and NaN. The order of the IF/ELSE-IF/ELSE in this function is so that
                        // we do indeed end up here for NaN.
                        result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >, List1RequiredOptimizationReducer>(
                            <ConstOrV<Word32, u32>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .js_truncate_float64_to_word32(ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .float64_round_ties_even(ConstOrV::from_v(value)),
                                )),
                            ),
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >>()
    }

    #[inline]
    pub unsafe fn process_int32_to_uint8_clamped(
        &self,
        node: Ptr<Int32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                self.int32_to_uint8_clamped(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_uint8_clamped(
        &self,
        node: Ptr<Uint32ToUint8Clamped>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        let value = V::<Word32>::from_op_index(self.map_input(node.value_input(), true));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .uint32_less_than(
                                <ConstOrV<Word32, u32>>::from_v(value),
                                <ConstOrV<Word32, u32>>::new(Self::MAX_CLAMPED_UINT8 as u32),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(value));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(Self::MAX_CLAMPED_UINT8),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_uint8_clamped(
        &self,
        node: Ptr<Float64ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_v_word32_word_with_bits(
                self.float64_to_uint8_clamped(V::from_op_index(self.map_input(node.value_input(), true))),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_uint8_clamped(
        &self,
        node: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        mut state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        let value = V::<Object>::from_op_index(self.map_input(node.value_input(), true));
        let _maybe_frame_state = self.build_frame_state(NodeBase::eager_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    self.int32_to_uint8_clamped(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .untag_smi(V::cast(value)),
                    ),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                let double_value = V::<Float64>::cast(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .convert_js_primitive_to_untagged_or_deopt(
                            value,
                            frame_state,
                            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball,
                            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64,
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                            *NodeBase::eager_deopt_info_mut(&*node).feedback_to_update(),
                        ),
                );
                result.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    self.float64_to_uint8_clamped(double_value),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        if self.asm().generating_unreachable_operations() {
            return ProcessResult::Continue;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            result.to_v_2::<Any, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_object(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        let mut arguments: [OpIndex; 2] =
            [self.map_input(node.value_input(), true), self.map_input(node.context_input(), true)];
        if too_many_arguments_for_call(vector_of_2(arguments.p()).size()) {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return ProcessResult::Abort;
        }
        self.set_map(
            node.base.base.base.base.base.base.p(),
            self.generate_builtin_call(
                node.base.base.base.base.base.base.p(),
                builtin::ToObject,
                OptionalV::from_v(frame_state),
                vector_of_2(arguments.p()).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
            ),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_return(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .return_(self.map_input(node.value_input(), true));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_deopt(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _maybe_frame_state = self.build_frame_state(node.eager_deopt_info_mut());
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_deoptimize_reason(
                frame_state,
                node.deoptimize_reason(),
                node.eager_deopt_info_mut().feedback_to_update(),
            );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_pending_message(
        &self,
        node: Ptr<SetPendingMessage>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let message_address = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .isolate_field(IsolateFieldId::PendingMessage),
        );
        let old_message = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_message(message_address);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_message(message_address, V::from_op_index(self.map_input(node.value_input(), true)));
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(old_message));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_store(
        &self,
        node: Ptr<GeneratorStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::object!(SmallVector<OpIndex, 32>, parameters_and_registers = <SmallVector<OpIndex, 32>>::construct());
        let num_parameters_and_registers = node.num_parameters_and_registers();
        for i in 0..num_parameters_and_registers {
            let value = node.parameters_and_registers(i).node();
            let constant = value.try_cast_mut::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>();
            if !constant.is_null() && matches!(constant.index(), RootIndex::OptimizedOut) {
                // The register is dead, and nobody reads it after a resume.
                parameters_and_registers.push_back(OpIndex::invalid());
            } else {
                parameters_and_registers.push_back(self.map_node_base(value.base.base.p(), true));
            }
        }
        {
            rt::temp!(t, SmallVector<OpIndex, 32>);
            rt::base_after!(self.asm(), AssemblerData, TurbolevEarlyLoweringReducer).generator_store(
                V::from_op_index(self.map_input(node.context_input(), true)),
                V::from_op_index(self.map_input(node.generator_input(), true)),
                {
                    t.p().construct_copy::<{ INLINE_SIZE_32 }>(parameters_and_registers);
                    t.live()
                },
                node.suspend_id(),
                node.bytecode_offset(),
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        &self,
        node: Ptr<GeneratorRestoreRegister>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let array = V::<FixedArray>::from_op_index(self.map_input(node.array_input(), true));
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_tagged_field::<Object>(
                V::from_v_fixed_array(array),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(node.index()),
            );
        let stale = V::<HeapObject>::from_op_index(self.map_input(node.stale_input(), true));
        // DCHECK(__ Get(stale).Is<Opmask::kHeapConstant>());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            array.base,
            stale.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::NoWriteBarrier,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(node.index()),
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        self.set_map(node.base.base.p(), V::from_v_object(result));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abort(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .runtime_abort(node.reason());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trap(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_identity(&self, node: Ptr<Identity>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.set_map(
            node.base.base.base.base.base.base.p(),
            V::from_op_index(self.map_input(NodeBase::input_mut(&*node, 0), true)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, node: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if !self.try_get_elided_arguments_elements(node.object_input()).is_null() {
            return ProcessResult::Continue;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).assume_map(
            V::from_op_index(self.map_input(node.object_input(), true)),
            (*node.maps()).clone(self.graph_zone()),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(&self, node: Ptr<AssumeType>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Turboshaft doesn't track node types.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_retain(&self, node: Ptr<Retain>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .retain(V::from_op_index(self.map_input(node.value_input(), true)));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_turbofan_static_assert(
        &self,
        node: Ptr<TurbofanStaticAssert>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let condition = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .tagged_equal(
                V::from_op_index(self.map_input(node.check_input(), true)),
                V::from_v_true(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(self.local_factory.true_value()),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .static_assert(condition, c"%TurbofanStaticAssert".p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_peeled(&self, node: Ptr<AssertPeeled>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // The loop peeler removes this marker when it peels the surrounding loop,
        // so reaching it means the loop was not peeled. That satisfies
        // %AssertNotPeeled but fails %AssertPeeled.
        if node.expect_peeled() {
            fatal!(c"%%AssertPeeled: loop was not peeled");
        }
        ProcessResult::Continue
    }

    #[inline]
    // DCHECK(!v8_flags.turbolev_escape_analysis);
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        &self,
        node: Ptr<MajorGCForCompilerTesting>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .major_gc_for_compiler_testing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(&self, p1: Ptr<Dead>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Nothing to do; `Dead` is in Maglev to kill a node when removing it
        // directly from the graph is not possible.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead_value(&self, p1: Ptr<DeadValue>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // `DeadValue` is a frame-state-only placeholder that must never be
        // translated into a real operation.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_debug_break(&self, p1: Ptr<DebugBreak>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).debug_break();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_gap_move(&self, p1: Ptr<GapMove>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // GapMove nodes are created by Maglev's register allocator, which
        // doesn't run when using Maglev as a frontend for Turboshaft.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_constant_gap_move(
        &self,
        p1: Ptr<ConstantGapMove>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // ConstantGapMove nodes are created by Maglev's register allocator, which
        // doesn't run when using Maglev as a frontend for Turboshaft.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_virtual_object(&self, p1: Ptr<VirtualObject>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // VirtualObjects should never be part of the Maglev graph.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_returned_value(&self, p1: Ptr<ReturnedValue>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // ReturnedValue should be removed before TS graph building.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_get_second_returned_value(
        &self,
        node: Ptr<GetSecondReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(self.second_return_value.base.valid());
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(self.second_return_value));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        &self,
        p1: Ptr<ReduceInterruptBudgetForReturn>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // No need to update the interrupt budget once we reach Turboshaft.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // ReduceInterruptBudgetForLoop nodes are not emitted by Maglev when it is
        // used as a frontend for Turboshaft.
        unreachable!()
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        &self,
        node: Ptr<HandleNoHeapWritesInterrupt>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // DCHECK(!v8_flags.disable_loop_stack_checks);
        let _maybe_frame_state = self.build_frame_state_lazy_deopt_info(NodeBase::lazy_deopt_info_mut(&*node));
        if !_maybe_frame_state.has_value() {
            // DCHECK(bailout->has_value());
            return ProcessResult::Abort;
        }
        let frame_state = _maybe_frame_state.value();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .js_loop_stack_check(V::from_v_native_context(self.native_context()), frame_state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_continuation_preserved_embedder_data(
        &self,
        node: Ptr<GetContinuationPreservedEmbedderData>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let data = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .get_continuation_preserved_embedder_data();
        self.set_map(node.base.base.base.base.base.base.p(), V::from_v_object(data));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_continuation_preserved_embedder_data(
        &self,
        node: Ptr<SetContinuationPreservedEmbedderData>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let data = V::<Object>::from_op_index(self.map_input(NodeBase::input_mut(&*node, 0), true));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .set_continuation_preserved_embedder_data(data);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_int32(&self, node: Ptr<AssertInt32>, p2: Ptr<ProcessingState>) -> ProcessResult {
        let mut negate_result = false;
        let cmp =
            self.convert_int32_compare(node.left_input(), node.right_input(), node.condition(), negate_result.p());
        rt::object!(
            abort = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            end = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if negate_result {
            goto_if!(
                self,
                ConditionWithHint::new(cmp, BranchHint::None),
                abort,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
        } else {
            goto_if_not!(
                self,
                ConditionWithHint::new(cmp, BranchHint::None),
                abort,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
        }
        goto_3!(self, end, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(abort, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .runtime_abort(node.reason());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(end, SourceLocation::current_if_debug())
            .parts();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        &self,
        node: Ptr<AssertRangeInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        check!(node.range().is_int32(), c"node->range().IsInt32()");
        check!(!node.range().is_all(), c"!node->range().is_all()");
        check!(!node.range().is_empty(), c"!node->range().is_empty()");
        rt::object!(
            abort = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            end = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Word32>::from_op_index(self.map_input(NodeBase::input_mut(&*node, 0), true));
        goto_if_not!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .int32_less_than_or_equal(
                        ConstOrV::from_v(value),
                        <ConstOrV<Word32, u32>>::new(*(*Ptr::to(&mut node.range().max())).deref_move() as u32)
                    ),
                BranchHint::None
            ),
            abort,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_if_not!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .int32_less_than_or_equal(
                        <ConstOrV<Word32, u32>>::new(*(*Ptr::to(&mut node.range().min())).deref_move() as u32),
                        ConstOrV::from_v(value)
                    ),
                BranchHint::None
            ),
            abort,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_3!(self, end, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(abort, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .runtime_abort(AbortReason::UnexpectedValue);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(end, SourceLocation::current_if_debug())
            .parts();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        &self,
        node: Ptr<AssertRangeFloat64>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        check!(!node.range().is_all(), c"!node->range().is_all()");
        check!(!node.range().is_empty(), c"!node->range().is_empty()");
        rt::object!(
            abort = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            end = Label::<LabelBase_2<false>>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let value = V::<Float64>::from_op_index(self.map_input(NodeBase::input_mut(&*node, 0), true));
        let max = node.range().max();
        if max.to_bool() {
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_less_than_or_equal(
                            ConstOrV::from_v(value),
                            <ConstOrV<Float64, f64>>::new(*max.deref_mut() as f64)
                        ),
                    BranchHint::None
                ),
                abort,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
        }
        let min = node.range().min();
        if min.to_bool() {
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .float64_less_than_or_equal(
                            <ConstOrV<Float64, f64>>::new(*min.deref_mut() as f64),
                            ConstOrV::from_v(value)
                        ),
                    BranchHint::None
                ),
                abort,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            );
        }
        goto_3!(self, end, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(abort, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .runtime_abort(AbortReason::UnexpectedValue);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(end, SourceLocation::current_if_debug())
            .parts();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_self(&self, p1: Ptr<CallSelf>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // CallSelf nodes are only created when Maglev is the top-tier compiler
        // (which can't be the case here, since we're currently compiling for
        // Turboshaft).
        unreachable!()
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerTurbolevEarlyLoweringReducer> { self.assembler.p() }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.asm().output_graph().graph_zone() }

    #[inline]
    pub unsafe fn build_frame_state(&self, eager_deopt_info: Ptr<EagerDeoptInfo>) -> OptionalV<EagerFrameState> {
        self.deduplicator.reset();
        // Eager deopts don't have a result location/size.
        let result_location = Register::invalid_value();
        let result_size: i32 = 0;
        let virtual_objects = eager_deopt_info.top_frame_mut().get_virtual_objects();
        match eager_deopt_info.top_frame_mut().type_() {
            FrameType::InterpretedFrame => self.build_frame_state_interpreted_deopt_frame::<EagerFrameState>(
                eager_deopt_info.top_frame_mut().as_interpreted_mut(),
                virtual_objects.p(),
                result_location,
                result_size,
            ),
            FrameType::BuiltinContinuationFrame => self
                .build_frame_state_builtin_continuation_deopt_frame::<EagerFrameState>(
                    eager_deopt_info.top_frame_mut().as_builtin_continuation_mut(),
                    virtual_objects.p(),
                ),
            FrameType::InlinedArgumentsFrame | FrameType::ConstructInvokeStubFrame => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn build_frame_state_lazy_deopt_info(
        &self,
        lazy_deopt_info: Ptr<LazyDeoptInfo>,
    ) -> OptionalV<LazyFrameState> {
        self.deduplicator.reset();
        let virtual_objects = lazy_deopt_info.top_frame_mut().get_virtual_objects();
        match lazy_deopt_info.top_frame_mut().type_() {
            FrameType::InterpretedFrame => self.build_frame_state_interpreted_deopt_frame::<LazyFrameState>(
                lazy_deopt_info.top_frame_mut().as_interpreted_mut(),
                virtual_objects.p(),
                lazy_deopt_info.result_location(),
                lazy_deopt_info.result_size(),
            ),
            FrameType::ConstructInvokeStubFrame => self
                .build_frame_state_construct_invoke_stub_deopt_frame::<LazyFrameState>(
                    lazy_deopt_info.top_frame_mut().as_construct_stub_mut(),
                    virtual_objects.p(),
                ),
            FrameType::BuiltinContinuationFrame => self
                .build_frame_state_builtin_continuation_deopt_frame::<LazyFrameState>(
                    lazy_deopt_info.top_frame_mut().as_builtin_continuation_mut(),
                    virtual_objects.p(),
                ),
            FrameType::InlinedArgumentsFrame => unimplemented!(),
        }
    }

    #[inline]
    pub unsafe fn build_parent_frame_state<FrameStateType: Copy>(
        &self,
        frame: Ptr<DeoptFrame>,
        virtual_objects: Ptr<VirtualObjectList>,
    ) -> OptionalV<FrameStateType>
    where
        V<AnyFrameState>: New<FrameStateType>,
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer: FrameState<FrameStateType>,
    {
        // Only the topmost frame should have a valid result_location and
        // result_size. One reason for this is that, in Maglev, the poke_at is not an
        // attribute of the DeoptFrame but rather of the LazyDeoptInfo (to which the
        // topmost frame is attached).
        let result_location = Register::invalid_value();
        let result_size: i32 = 0;
        match frame.type_() {
            FrameType::InterpretedFrame => self.build_frame_state_interpreted_deopt_frame::<FrameStateType>(
                frame.as_interpreted_mut(),
                virtual_objects,
                result_location,
                result_size,
            ),
            FrameType::ConstructInvokeStubFrame => self
                .build_frame_state_construct_invoke_stub_deopt_frame::<FrameStateType>(
                    frame.as_construct_stub_mut(),
                    virtual_objects,
                ),
            FrameType::InlinedArgumentsFrame => self.build_frame_state_inlined_arguments_deopt_frame::<FrameStateType>(
                frame.as_inlined_arguments_mut(),
                virtual_objects,
            ),
            FrameType::BuiltinContinuationFrame => self
                .build_frame_state_builtin_continuation_deopt_frame::<FrameStateType>(
                    frame.as_builtin_continuation_mut(),
                    virtual_objects,
                ),
        }
    }

    #[inline]
    pub unsafe fn build_frame_state_construct_invoke_stub_deopt_frame<FrameStateType: Copy>(
        &self,
        frame: Ptr<ConstructInvokeStubDeoptFrame>,
        virtual_objects: Ptr<VirtualObjectList>,
    ) -> OptionalV<FrameStateType>
    where
        V<AnyFrameState>: New<FrameStateType>,
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer: FrameState<FrameStateType>,
    {
        rt::object!(builder = FrameStateDataBuilder::construct());
        if !frame.parent_mut().is_null() {
            let parent_frame = self.build_parent_frame_state::<FrameStateType>(frame.parent_mut(), virtual_objects);
            if !parent_frame.has_value() {
                return OptionalV::nullopt();
            }
            builder.add_parent_frame_state(<V<AnyFrameState> as New<FrameStateType>>::new(parent_frame.value()));
        }
        // Closure
        // TODO(dmercadier): ConstructInvokeStub frames don't have a Closure input,
        // but the instruction selector assumes that they do and that it should be
        // skipped. We thus use SmiConstant(0) as a fake Closure input here, but it
        // would be nicer to fix the instruction selector to not require this input
        // at all for such frames.
        let fake_closure_input = V::<Any>::from_v_smi(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_zero_constant(),
        );
        builder.add_input(MachineType::AnyTagged(), fake_closure_input.base);
        // Parameters
        self.add_deopt_input(builder, virtual_objects, *frame.receiver_mut());
        // Context
        self.add_deopt_input(builder, virtual_objects, *frame.context_mut());
        if builder.inputs().size() > (u16::MAX as i32 - 1) as usize {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return OptionalV::nullopt();
        }
        let frame_state_info = self.make_frame_state_info_construct_invoke_stub_deopt_frame(frame);
        OptionalV::from_v(
            <AssemblerOpInterfaceTurbolevEarlyLoweringReducer as FrameState<FrameStateType>>::frame_state(
                &rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer),
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(frame_state_info, self.graph_zone()),
            ),
        )
    }

    #[inline]
    pub unsafe fn build_frame_state_inlined_arguments_deopt_frame<FrameStateType: Copy>(
        &self,
        frame: Ptr<InlinedArgumentsDeoptFrame>,
        virtual_objects: Ptr<VirtualObjectList>,
    ) -> OptionalV<FrameStateType>
    where
        V<AnyFrameState>: New<FrameStateType>,
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer: FrameState<FrameStateType>,
    {
        rt::object!(builder = FrameStateDataBuilder::construct());
        if !frame.parent_mut().is_null() {
            let parent_frame = self.build_parent_frame_state::<FrameStateType>(frame.parent_mut(), virtual_objects);
            if !parent_frame.has_value() {
                return OptionalV::nullopt();
            }
            builder.add_parent_frame_state(<V<AnyFrameState> as New<FrameStateType>>::new(parent_frame.value()));
        }
        // Closure
        self.add_deopt_input(builder, virtual_objects, *frame.closure_mut());
        // Parameters
        let range = frame.arguments();
        for at_1 in rt::each(range.begin(), range.end()) {
            let arg = *at_1;
            self.add_deopt_input(builder, virtual_objects, arg);
        }
        // Context
        // TODO(dmercadier): inlined_extra_arguments frames don't have a Context
        // input, but the instruction selector assumes that they do and that it
        // should be skipped. We thus use SmiConstant(0) as a fake Context input
        // here, but it would be nicer to fix the instruction selector to not
        // require this input at all for such frames.
        let fake_context_input = V::<Any>::from_v_smi(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_zero_constant(),
        );
        builder.add_input(MachineType::AnyTagged(), fake_context_input.base);
        if builder.inputs().size() > (u16::MAX as i32 - 1) as usize {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return OptionalV::nullopt();
        }
        let frame_state_info = self.make_frame_state_info(frame);
        OptionalV::from_v(
            <AssemblerOpInterfaceTurbolevEarlyLoweringReducer as FrameState<FrameStateType>>::frame_state(
                &rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer),
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(frame_state_info, self.graph_zone()),
            ),
        )
    }

    #[inline]
    pub unsafe fn build_frame_state_builtin_continuation_deopt_frame<FrameStateType: Copy>(
        &self,
        frame: Ptr<BuiltinContinuationDeoptFrame>,
        virtual_objects: Ptr<VirtualObjectList>,
    ) -> OptionalV<FrameStateType>
    where
        V<AnyFrameState>: New<FrameStateType>,
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer: FrameState<FrameStateType>,
    {
        rt::object!(builder = FrameStateDataBuilder::construct());
        if !frame.parent_mut().is_null() {
            let parent_frame = self.build_parent_frame_state::<FrameStateType>(frame.parent_mut(), virtual_objects);
            if !parent_frame.has_value() {
                return OptionalV::nullopt();
            }
            builder.add_parent_frame_state(<V<AnyFrameState> as New<FrameStateType>>::new(parent_frame.value()));
        }
        // Closure
        if frame.is_javascript() {
            builder.add_input(
                MachineType::AnyTagged(),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant(frame.javascript_target().object())
                    .base,
            );
        } else {
            builder.add_unused_register();
        }
        // Parameters. For stubs, this is the parameters in the expected order (the
        // first N parameters are in registers, then remaining parameters are stack
        // parameters). For JS continuations, this is the stack parameters only,
        // with the JS trampoline's register parameters handled second. This is
        // because JS frame iteration requires the receiver to be the first
        // parameter.
        let parameters = frame.parameters();
        if Self::is_continuation_with_catch(frame) {
            // The deoptimizer adds the exception.
            // DCHECK(parameters.back()->Is<maglev::RootConstant>());
            parameters.truncate(parameters.length().wrapping_sub(1) as usize);
        }
        for param in rt::values(parameters.begin(), parameters.end()) {
            self.add_deopt_input(builder, virtual_objects, param);
        }
        if frame.is_javascript() {
            // JAVA_SCRIPT_CALL_TARGET_REGISTER
            builder.add_input(
                MachineType::AnyTagged(),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant(frame.javascript_target().object())
                    .base,
            );
            // JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER
            builder.add_input(MachineType::AnyTagged(), self.undefined_value.base);
            // JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER
            builder.add_input(
                MachineType::AnyTagged(),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .smi_constant(Smi::from_int(Builtins::GetStackParameterCount(*frame.builtin_id())))
                    .base,
            );
            // JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER
            builder.add_input(
                MachineType::AnyTagged(),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .smi_constant(Smi::from_int(*INVALID_DISPATCH_HANDLE_STATIC.p().value() as i32))
                    .base,
            );
        }
        // Context
        self.add_deopt_input(builder, virtual_objects, *frame.context_mut());
        if builder.inputs().size() > (u16::MAX as i32 - 1) as usize {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return OptionalV::nullopt();
        }
        let frame_state_info = self.make_frame_state_info_builtin_continuation_deopt_frame(frame);
        OptionalV::from_v(
            <AssemblerOpInterfaceTurbolevEarlyLoweringReducer as FrameState<FrameStateType>>::frame_state(
                &rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer),
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(frame_state_info, self.graph_zone()),
            ),
        )
    }

    #[inline]
    pub unsafe fn build_frame_state_interpreted_deopt_frame<FrameStateType: Copy>(
        &self,
        frame: Ptr<InterpretedDeoptFrame>,
        virtual_objects: Ptr<VirtualObjectList>,
        result_location: Register,
        result_size: i32,
    ) -> OptionalV<FrameStateType>
    where
        V<AnyFrameState>: New<FrameStateType>,
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer: FrameState<FrameStateType>,
    {
        // DCHECK_EQ(result_size != 0, result_location.is_valid());
        rt::object!(builder = FrameStateDataBuilder::construct());
        if !frame.parent_mut().is_null() {
            let parent_frame = self.build_parent_frame_state::<FrameStateType>(frame.parent_mut(), virtual_objects);
            if !parent_frame.has_value() {
                return OptionalV::nullopt();
            }
            builder.add_parent_frame_state(<V<AnyFrameState> as New<FrameStateType>>::new(parent_frame.value()));
        }
        // Closure
        self.add_deopt_input(builder, virtual_objects, *frame.closure_mut());
        // Parameters
        frame.frame_state().for_each_parameter(frame.unit(), move |value: Ptr<ValueNode>, reg: Register| {
            self.add_deopt_input(builder, virtual_objects, value);
        });
        // Context
        self.add_deopt_input(builder, virtual_objects, *frame.frame_state().context(frame.unit()));
        // Locals
        // for_each_local in Maglev skips over dead registers, but we still need to
        // call add_unused_register on the Turboshaft FrameStateData Builder.
        // {local_index} is used to keep track of such unused registers.
        // Among the variables not included in for_each_local is the Accumulator (but
        // this is fine since there is an entry in the state specifically for the
        // accumulator later).
        let mut local_index: i32 = 0;
        frame.frame_state().for_each_local(frame.unit(), {
            let local_index = local_index.p();
            move |value: Ptr<ValueNode>, reg: Register| {
                while *local_index < reg.index() {
                    builder.add_unused_register();
                    *local_index.m() = (*local_index).wrapping_add(1);
                }
                self.add_deopt_input(builder, virtual_objects, value);
                *local_index.m() = (*local_index).wrapping_add(1);
            }
        });
        while local_index < frame.unit().register_count() {
            builder.add_unused_register();
            local_index = local_index.wrapping_add(1);
        }
        // Accumulator
        if frame.frame_state().liveness().accumulator_is_live() {
            self.add_deopt_input(builder, virtual_objects, *frame.frame_state().accumulator(frame.unit()));
        } else {
            builder.add_unused_register();
        }
        let combine = self.compute_combine(frame, result_location, result_size);
        // DCHECK_IMPLIES((std::is_same_v<FrameStateType, EagerFrameState>), combine.is_output_ignored());
        if builder.inputs().size() > (u16::MAX as i32 - 1) as usize {
            *self.bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
            return OptionalV::nullopt();
        }
        let frame_state_info = self.make_frame_state_info_interpreted_deopt_frame(frame, combine);
        OptionalV::from_v(
            <AssemblerOpInterfaceTurbolevEarlyLoweringReducer as FrameState<FrameStateType>>::frame_state(
                &rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer),
                builder.inputs(),
                builder.inlined(),
                builder.allocate_frame_state_data(frame_state_info, self.graph_zone()),
            ),
        )
    }

    #[inline]
    pub unsafe fn iter_catch_handler_phis(
        &self,
        catch_block: Ptr<BasicBlock>,
        callback: impl Fn(Register, Variable) + Copy,
    ) {
        // DCHECK_NOT_NULL(catch_block);
        // DCHECK(catch_block->has_phi());
        let range = catch_block.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            'next: {
                let phi = *begin.deref();
                // DCHECK(phi->is_exception_phi());
                let owner = phi.owner();
                if owner.eq(Register::virtual_accumulator()) {
                    // The accumulator exception phi corresponds to the exception object
                    // rather than whatever value the accumulator contained before the
                    // throwing operation. We don't need to iterate here, since there is
                    // special handling when processing Phis to use `catch_block_begin`
                    // for it instead of a Variable.
                    break 'next;
                }
                let it = self.regs_to_vars.find_mut_2(Ptr::to(&mut owner.index()));
                let var: Variable;
                if eq(it, self.regs_to_vars.end_mut()) {
                    // We use a LoopInvariantVariable: if loop phis were needed, then the
                    // Maglev value would already be a loop Phi, and we wouldn't need
                    // Turboshaft to automatically insert a loop phi.
                    var = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >
                    )
                    .new_loop_invariant_variable(RegisterRepresentation::tagged().base);
                    self.regs_to_vars.insert_2(Ptr::to(&mut pair::with_u1(owner.index(), var)));
                } else {
                    var = it.second;
                }
                callback(owner, var);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn map_input_as<T: Copy>(&self, input: Input, can_be_invalid: bool) -> V<T> {
        V::cast_op_index(self.map_node_base(input.node().base.base.p(), can_be_invalid))
    }

    #[inline]
    pub unsafe fn add_deopt_input(
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        virtual_objects: Ptr<VirtualObjectList>,
        mut node: Ptr<ValueNode>,
    ) {
        node = node.unwrap_identities();
        // Maglev FrameStates should contain InlinedAllocations instead of
        // VirtualObjects.
        // DCHECK(!node->Is<maglev::VirtualObject>());
        let alloc_ = node.try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
        if !alloc_.is_null() {
            if alloc_.has_been_analysed() && alloc_.has_been_elided() {
                self.add_virtual_object_input(builder, virtual_objects, virtual_objects.find_allocated_with(alloc_));
                return;
            }
        }
        builder.add_input(machine_type_for(node.value_representation()), self.map_node_base(node.base.base.p(), true));
    }

    #[inline]
    pub unsafe fn add_virtual_object_input(
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        virtual_objects: Ptr<VirtualObjectList>,
        vobj: Ptr<VirtualObject>,
    ) {
        let dup_id: GraphBuildingNodeProcessorDeduplicatorDuplicatedId =
            if matches!(vobj.object_type(), ObjectType::HeapNumber) {
                self.deduplicator.create_unduplicatable_id()
            } else {
                self.deduplicator.get_duplicated_id(vobj)
            };
        if dup_id.duplicated {
            builder.add_dematerialized_object_reference(dup_id.id);
            return;
        }
        // TODO(olivf): Support elided maglev cons strings in turbolev.
        rt::dcheck!(!matches!(vobj.object_type(), ObjectType::ConsString));
        let fields = vobj.slot_count();
        builder.add_dematerialized_object(dup_id.id, fields as u32);
        vobj.for_each_slot(
            move |value_node: Ptr<ValueNode>, desc: Field| -> bool {
                match desc.type_ {
                    FieldType::Tagged | FieldType::TrustedPointer | FieldType::Float64 | FieldType::Int32 => {
                        self.add_virtual_object_nested_value(builder, virtual_objects, value_node);
                    }
                    FieldType::None => {
                        unreachable!();
                    }
                }
                true
            },
            ForEachSlotIterationMode::Default,
        );
    }

    #[inline]
    pub unsafe fn add_virtual_object_nested_value(
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        virtual_objects: Ptr<VirtualObjectList>,
        value: Ptr<ValueNode>,
    ) {
        if is_constant_node(value.opcode()) {
            match value.opcode() {
                Opcode::HeapConstant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant_heap_object((*value).cast::<HeapConstant>().ref_().object())
                            .base,
                    );
                }
                Opcode::Float64Constant => {
                    builder.add_input(
                        MachineType::Float64(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_constant((*value).cast::<Float64Constant>().value())
                            .base,
                    );
                }
                Opcode::HoleyFloat64Constant => {
                    builder.add_input(
                        MachineType::HoleyFloat64(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_constant((*value).cast::<HoleyFloat64Constant>().value())
                            .base,
                    );
                }
                Opcode::Int32Constant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .number_constant_f64((*value).cast::<Int32Constant>().value() as f64)
                            .base,
                    );
                }
                Opcode::Uint32Constant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .number_constant_f64((*value).cast::<Uint32Constant>().value() as f64)
                            .base,
                    );
                }
                Opcode::IntPtrConstant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .number_constant_f64((*value).cast::<IntPtrConstant>().value() as f64)
                            .base,
                    );
                }
                Opcode::RootConstant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant_heap_object(cast::<HeapObject, Object, _, _>(
                                self.isolate.root_handle((*value).cast::<RootConstant>().index()),
                            ))
                            .base,
                    );
                }
                Opcode::SmiConstant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .smi_constant((*value).cast::<SmiConstant>().value())
                            .base,
                    );
                }
                Opcode::TrustedConstant => {
                    builder.add_input(
                        MachineType::AnyTagged(),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .trusted_heap_constant((*value).cast::<TrustedConstant>().object().object()),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            return;
        }
        // Special nodes.
        match value.opcode() {
            Opcode::ArgumentsElements => {
                builder.add_arguments_elements((*value).cast::<ArgumentsElements>().create_arguments_type());
            }
            Opcode::ArgumentsLength => {
                builder.add_arguments_length();
            }
            Opcode::RestLength => {
                builder.add_rest_length();
            }
            Opcode::VirtualObject => {
                self.add_virtual_object_input(builder, virtual_objects, (*value).cast::<VirtualObject>());
            }
            _ => {
                self.add_deopt_input(builder, virtual_objects, value);
            }
        }
    }
}

impl GraphBuildingNodeProcessorDeduplicator {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_ids: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_ids.destroy(); }
}

impl GraphBuildingNodeProcessor {
    #[inline]
    pub unsafe fn compute_combine(
        &self,
        frame: Ptr<InterpretedDeoptFrame>,
        result_location: Register,
        result_size: i32,
    ) -> OutputFrameStateCombine {
        if result_size == 0 {
            return OutputFrameStateCombine::ignore();
        }
        OutputFrameStateCombine::poke_at(frame.compute_return_offset(result_location, result_size) as usize)
    }

    #[inline]
    pub unsafe fn make_frame_state_info_interpreted_deopt_frame(
        &self,
        maglev_frame: Ptr<InterpretedDeoptFrame>,
        combine: OutputFrameStateCombine,
    ) -> Ptr<FrameStateInfo> {
        let type_ = FrameStateType::UnoptimizedFunction;
        let parameter_count = maglev_frame.unit().parameter_count();
        let max_arguments = maglev_frame.unit().max_arguments();
        let local_count = maglev_frame.unit().register_count();
        let shared_info = maglev_frame.unit().shared_function_info().object();
        let bytecode_array = maglev_frame.unit().bytecode().object();
        let info = self.graph_zone().make(FrameStateFunctionInfo::new(
            type_,
            parameter_count,
            max_arguments,
            local_count,
            shared_info,
            MaybeHandle::from_handle(bytecode_array),
            0,
            u32::MAX,
        ));
        self.graph_zone().make(FrameStateInfo::new(maglev_frame.bytecode_position(), combine, info))
    }

    #[inline]
    pub unsafe fn make_frame_state_info(&self, maglev_frame: Ptr<InlinedArgumentsDeoptFrame>) -> Ptr<FrameStateInfo> {
        let type_ = FrameStateType::InlinedExtraArguments;
        let parameter_count = maglev_frame.arguments().size() as u16;
        let max_arguments: u16 = 0;
        let local_count: i32 = 0;
        let shared_info = maglev_frame.unit().shared_function_info().object();
        let bytecode_array = maglev_frame.unit().bytecode().object();
        let info = self.graph_zone().make(FrameStateFunctionInfo::new(
            type_,
            parameter_count,
            max_arguments,
            local_count,
            shared_info,
            MaybeHandle::from_handle(bytecode_array),
            0,
            u32::MAX,
        ));
        self.graph_zone().make(FrameStateInfo::new(
            maglev_frame.bytecode_position(),
            OutputFrameStateCombine::ignore(),
            info,
        ))
    }

    #[inline]
    pub unsafe fn make_frame_state_info_construct_invoke_stub_deopt_frame(
        &self,
        maglev_frame: Ptr<ConstructInvokeStubDeoptFrame>,
    ) -> Ptr<FrameStateInfo> {
        let type_ = FrameStateType::ConstructInvokeStub;
        let shared_info = maglev_frame.unit().shared_function_info().object();
        let bytecode_array = maglev_frame.unit().bytecode().object();
        let parameter_count: u16 = 1; // Only 1 parameter: the receiver.
        let max_arguments: u16 = 0;
        let local_count: i32 = 0;
        let info = self.graph_zone().make(FrameStateFunctionInfo::new(
            type_,
            parameter_count,
            max_arguments,
            local_count,
            shared_info,
            MaybeHandle::from_handle(bytecode_array),
            0,
            u32::MAX,
        ));
        self.graph_zone().make(FrameStateInfo::new(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), info))
    }

    /// Whether the continuation takes an exception as well, and is the exception
    /// handler of the call that it continues (see resume_generator_with_catch).
    #[inline]
    pub unsafe fn is_continuation_with_catch(frame: Ptr<BuiltinContinuationDeoptFrame>) -> bool {
        *frame.builtin_id() == builtin::GeneratorPrototypeNextLazyDeoptContinuation
    }

    #[inline]
    pub unsafe fn make_frame_state_info_builtin_continuation_deopt_frame(
        &self,
        maglev_frame: Ptr<BuiltinContinuationDeoptFrame>,
    ) -> Ptr<FrameStateInfo> {
        let with_catch = Self::is_continuation_with_catch(maglev_frame);
        let type_: FrameStateType = if with_catch {
            FrameStateType::JavaScriptBuiltinContinuationWithCatch
        } else if maglev_frame.is_javascript() {
            FrameStateType::JavaScriptBuiltinContinuation
        } else {
            FrameStateType::BuiltinContinuation
        };
        // DCHECK_IMPLIES(maglev_frame.is_javascript(), Builtins::call_interface_descriptor_for(maglev_frame.builtin_id())
        //     .get_register_parameter_count() == JSTrampolineDescriptor::get_register_parameter_count());
        let parameter_count = maglev_frame.translation_height().wrapping_sub(if with_catch { 1 } else { 0 }) as u16;
        let shared_info = self.get_shared_function_info(maglev_frame.cast()).object();
        let local_count: i32 = 0;
        let max_arguments: u16 = 0;
        let info = self.graph_zone().make(FrameStateFunctionInfo::new(
            type_,
            parameter_count,
            max_arguments,
            local_count,
            shared_info,
            MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            0,
            u32::MAX,
        ));
        self.graph_zone().make(FrameStateInfo::new(
            Builtins::GetContinuationBytecodeOffset(*maglev_frame.builtin_id()),
            OutputFrameStateCombine::ignore(),
            info,
        ))
    }

    #[inline]
    pub unsafe fn get_shared_function_info(&self, deopt_frame: Ptr<DeoptFrame>) -> SharedFunctionInfoRef {
        match deopt_frame.type_() {
            FrameType::InterpretedFrame => deopt_frame.as_interpreted().unit().shared_function_info(),
            FrameType::InlinedArgumentsFrame => deopt_frame.as_inlined_arguments().unit().shared_function_info(),
            FrameType::ConstructInvokeStubFrame => deopt_frame.as_construct_stub().unit().shared_function_info(),
            FrameType::BuiltinContinuationFrame => self.get_shared_function_info(deopt_frame.parent()),
        }
    }

    #[inline]
    pub unsafe fn convert_compare_float64(
        &self,
        left_input: Input,
        right_input: Input,
        operation: Operation,
        sign: GraphBuildingNodeProcessorSign,
    ) -> V<Word32> {
        // DCHECK_IMPLIES((std::is_same_v<rep, Float64> || std::is_same_v<rep, Float32>), sign == Sign::Signed);
        let mut kind = ComparisonOpKind::Equal;
        let mut swap_inputs = false;
        match operation {
            Operation::Equal | Operation::StrictEqual => {
                kind = ComparisonOpKind::Equal;
            }
            Operation::LessThan => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThan
                } else {
                    ComparisonOpKind::UnsignedLessThan
                };
            }
            Operation::LessThanOrEqual => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThanOrEqual
                } else {
                    ComparisonOpKind::UnsignedLessThanOrEqual
                };
            }
            Operation::GreaterThan => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThan
                } else {
                    ComparisonOpKind::UnsignedLessThan
                };
                swap_inputs = true;
            }
            Operation::GreaterThanOrEqual => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThanOrEqual
                } else {
                    ComparisonOpKind::UnsignedLessThanOrEqual
                };
                swap_inputs = true;
            }
            _ => {
                unreachable!();
            }
        }
        let mut left = V::<Float64>::from_op_index(self.map_input(left_input, true));
        let mut right = V::<Float64>::from_op_index(self.map_input(right_input, true));
        if swap_inputs {
            swap_mut(left.p(), right.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).comparison(
            left.base,
            right.base,
            kind,
            V::<Float64>::REP.base,
        )
    }

    #[inline]
    pub unsafe fn convert_compare_word32(
        &self,
        left_input: Input,
        right_input: Input,
        operation: Operation,
        sign: GraphBuildingNodeProcessorSign,
    ) -> V<Word32> {
        // DCHECK_IMPLIES((std::is_same_v<rep, Float64> || std::is_same_v<rep, Float32>), sign == Sign::Signed);
        let mut kind = ComparisonOpKind::Equal;
        let mut swap_inputs = false;
        match operation {
            Operation::Equal | Operation::StrictEqual => {
                kind = ComparisonOpKind::Equal;
            }
            Operation::LessThan => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThan
                } else {
                    ComparisonOpKind::UnsignedLessThan
                };
            }
            Operation::LessThanOrEqual => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThanOrEqual
                } else {
                    ComparisonOpKind::UnsignedLessThanOrEqual
                };
            }
            Operation::GreaterThan => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThan
                } else {
                    ComparisonOpKind::UnsignedLessThan
                };
                swap_inputs = true;
            }
            Operation::GreaterThanOrEqual => {
                kind = if matches!(sign, GraphBuildingNodeProcessorSign::Signed) {
                    ComparisonOpKind::SignedLessThanOrEqual
                } else {
                    ComparisonOpKind::UnsignedLessThanOrEqual
                };
                swap_inputs = true;
            }
            _ => {
                unreachable!();
            }
        }
        let mut left = V::<Word32>::from_op_index(self.map_input(left_input, true));
        let mut right = V::<Word32>::from_op_index(self.map_input(right_input, true));
        if swap_inputs {
            swap_mut(left.p(), right.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).comparison(
            left.base,
            right.base,
            kind,
            V::<Word32>::REP.base,
        )
    }

    #[inline]
    pub unsafe fn convert_int32_compare(
        &self,
        left_input: Input,
        right_input: Input,
        condition: AssertCondition,
        negate_result: Ptr<bool>,
    ) -> V<Word32> {
        let mut kind = ComparisonOpKind::Equal;
        let mut swap_inputs = false;
        match condition {
            AssertCondition::Equal => {
                kind = ComparisonOpKind::Equal;
            }
            AssertCondition::NotEqual => {
                kind = ComparisonOpKind::Equal;
                *negate_result.m() = true;
            }
            AssertCondition::LessThan => {
                kind = ComparisonOpKind::SignedLessThan;
            }
            AssertCondition::LessThanEqual => {
                kind = ComparisonOpKind::SignedLessThanOrEqual;
            }
            AssertCondition::GreaterThan => {
                kind = ComparisonOpKind::SignedLessThan;
                swap_inputs = true;
            }
            AssertCondition::GreaterThanEqual => {
                kind = ComparisonOpKind::SignedLessThanOrEqual;
                swap_inputs = true;
            }
            AssertCondition::UnsignedLessThan => {
                kind = ComparisonOpKind::UnsignedLessThan;
            }
            AssertCondition::UnsignedLessThanEqual => {
                kind = ComparisonOpKind::UnsignedLessThanOrEqual;
            }
            AssertCondition::UnsignedGreaterThan => {
                kind = ComparisonOpKind::UnsignedLessThan;
                swap_inputs = true;
            }
            AssertCondition::UnsignedGreaterThanEqual => {
                kind = ComparisonOpKind::UnsignedLessThanOrEqual;
                swap_inputs = true;
            }
        }
        let mut left = V::<Word32>::from_op_index(self.map_input(left_input, true));
        let mut right = V::<Word32>::from_op_index(self.map_input(right_input, true));
        if swap_inputs {
            swap_mut(left.p(), right.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).comparison(
            left.base,
            right.base,
            kind,
            WordRepresentation::word32().base,
        )
    }

    #[inline]
    pub unsafe fn root_equal(&self, input: Input, root: RootIndex) -> V<Word32> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).root_equal(
            V::from_op_index(self.map_input(input, true)),
            root,
            self.isolate,
        )
    }

    #[inline]
    pub unsafe fn deopt_if_int32_is_not_smi(
        &self,
        maglev_input: Input,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
    ) {
        self.deopt_if_int32_is_not_smi_word32(self.map_input_as::<Word32>(maglev_input, true), frame_state, feedback);
    }

    #[inline]
    pub unsafe fn deopt_if_int32_is_not_smi_word32(
        &self,
        input: V<Word32>,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
    ) {
        // TODO(dmercadier): is there no higher level way of doing this?
        let add = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .int32_add_check_overflow(ConstOrV::from_v(input), ConstOrV::from_v(input));
        let check = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .projection::<1, _, 32>(add);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .deoptimize_if_deoptimize_reason(check, frame_state, DeoptimizeReason::NotASmi, feedback);
    }

    #[inline]
    pub unsafe fn get_typed_array_data_and_base_pointers(
        &self,
        typed_array: V<JSTypedArray>,
    ) -> pair<V<Word64>, V<Object>> {
        let data_pointer = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Word64>(
                V::<Object>::from_v_js_typed_array(typed_array),
                Ptr::to(&mut AccessBuilder::for_js_typed_array_external_pointer()),
            );
        let base_pointer = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Object>(
                V::<Object>::from_v_js_typed_array(typed_array),
                Ptr::to(&mut AccessBuilder::for_js_typed_array_base_pointer()),
            );
        pair::with_u1(data_pointer, base_pointer)
    }

    #[inline]
    pub unsafe fn build_typed_array_load(
        &self,
        typed_array: V<JSTypedArray>,
        index: V<Word32>,
        kind: ElementsKind,
    ) -> V<Untagged> {
        let pair { first: data_pointer, second: base_pointer } =
            self.get_typed_array_data_and_base_pointers(typed_array);
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_typed_element(
                    typed_array.base,
                    base_pointer,
                    data_pointer,
                    self.element_index(index),
                    get_array_type_from_elements_kind(kind),
                ),
        )
    }

    #[inline]
    pub unsafe fn build_constant_typed_array_load(
        &self,
        typed_array: JSTypedArrayRef,
        index: V<Word32>,
        kind: ElementsKind,
    ) -> V<Untagged> {
        // Using the 0 as the base pointer is fine, since the typed array is not on
        // the heap.
        rt::dcheck!(!typed_array.is_on_heap());
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_typed_element(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(typed_array.object())
                        .base,
                    V::from_v_smi(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .smi_constant(Smi::zero()),
                    ),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word_ptr_constant(typed_array.data_ptr().raw() as usize),
                    self.element_index(index),
                    get_array_type_from_elements_kind(kind),
                ),
        )
    }

    #[inline]
    pub unsafe fn build_typed_array_store(
        &self,
        typed_array: V<JSTypedArray>,
        index: V<Word32>,
        value: V<Untagged>,
        kind: ElementsKind,
    ) {
        let pair { first: data_pointer, second: base_pointer } =
            self.get_typed_array_data_and_base_pointers(typed_array);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_typed_element(
                typed_array.base,
                base_pointer,
                data_pointer,
                self.element_index(index),
                value.base,
                get_array_type_from_elements_kind(kind),
            );
    }

    #[inline]
    pub unsafe fn build_constant_typed_array_store(
        &self,
        typed_array: JSTypedArrayRef,
        index: V<Word32>,
        value: V<Untagged>,
        kind: ElementsKind,
    ) {
        // Using the 0 as the base pointer is fine, since the typed array is not on
        // the heap.
        rt::dcheck!(!typed_array.is_on_heap());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .store_typed_element(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .heap_constant(typed_array.object())
                    .base,
                V::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .smi_constant(Smi::zero()),
                ),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word_ptr_constant(typed_array.data_ptr().raw() as usize),
                self.element_index(index),
                value.base,
                get_array_type_from_elements_kind(kind),
            );
    }

    #[inline]
    pub unsafe fn float64_to_tagged(&self, input: V<Float64>, conversion_mode: NumberConversionMode) -> V<Number> {
        // Float64ToTagged's conversion mode is used to control whether integer
        // floats should be converted to Smis or to HeapNumbers: CanonicalizeSmi
        // means that they can be converted to Smis, and otherwise they should
        // remain HeapNumbers.
        let kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind =
            if matches!(conversion_mode, NumberConversionMode::CanonicalizeSmi) {
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number
            } else {
                ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
            };
        V::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .convert_untagged_to_js_primitive(
                    V::from_v_float64(input),
                    kind,
                    RegisterRepresentation::float64(),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
                    CheckForMinusZeroMode::CheckForMinusZero,
                ),
        )
    }

    #[inline]
    pub unsafe fn holey_float64_to_tagged(
        &self,
        input: V<Float64>,
        conversion_mode: NumberConversionMode,
    ) -> V<Union3<Smi, HeapNumber, Undefined>> {
        rt::object!(
            done = Label::<LabelBaseSmi>::construct_graph_building_node_processor(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if matches!(conversion_mode, NumberConversionMode::CanonicalizeSmi) {
            // convert_untagged_to_js_primitive cannot at the same time canonicalize smis
            // and handle holes. We thus manually insert a smi check when the
            // conversion_mode is canonicalize_smi.
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .float64_is_smi(input),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                let as_int32 =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_v(input));
                let as_smi = V::<Smi>::cast(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .convert_untagged_to_js_primitive(
                            V::from_v_word32_word_with_bits(as_int32),
                            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                            RegisterRepresentation::word32(),
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                        ),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_goto(done, Ptr::to(&mut TupleSmiUnion::from_value_2::<_, Smi>(as_smi)));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        // V8_ENABLE_UNDEFINED_DOUBLE
        let as_obj = V::<Union3<Smi, HeapNumber, Undefined>>::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .convert_untagged_to_js_primitive(
                    V::from_v_float64(input),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                    RegisterRepresentation::float64(),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole,
                    CheckForMinusZeroMode::CheckForMinusZero,
                ),
        );
        if done.has_incoming_jump() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_goto(done, Ptr::to(&mut TupleSmiUnion::from_value(as_obj)));
            let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                .parts()
                .1;
            result
        } else {
            // Avoid creating a new block if {as_obj} is the only possible return
            // value.
            as_obj
        }
    }

    #[inline]
    pub unsafe fn fix_loop_phis(&self, loop_: Ptr<BasicBlock>) {
        rt::dcheck!(loop_.is_loop());
        if !loop_.has_phi() {
            return;
        }
        let range = loop_.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let maglev_phi = *begin.deref();
            // Note that we've already emitted the backedge Goto, which means that
            // we're currently not in a block, which means that we need to pass
            // can_be_invalid=false to `Map`, otherwise it will think that we're
            // currently emitting unreachable operations and return
            // OpIndex::invalid().
            let index_can_be_invalid = false;
            let phi_index = self.map_node_base(maglev_phi.base.base.p(), index_can_be_invalid);
            let pending_phi = (*self.asm().output_graph().get_mut(phi_index)).cast_mut::<PendingLoopPhiOp>();
            self.asm().output_graph().replace(
                phi_index,
                vector_of_initializer_list(initializer_list::of(&[
                    pending_phi.first(),
                    self.map_node_base(maglev_phi.backedge().base.base.p(), index_can_be_invalid),
                ])),
                pending_phi.rep,
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn register_representation_for(&self, value_rep: ValueRepresentation) -> RegisterRepresentation {
        match value_rep {
            ValueRepresentation::Tagged => RegisterRepresentation::tagged(),
            ValueRepresentation::Int32 | ValueRepresentation::Uint32 => RegisterRepresentation::word32(),
            ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => RegisterRepresentation::float64(),
            ValueRepresentation::IntPtr | ValueRepresentation::RawPtr => RegisterRepresentation::word_ptr(),
            ValueRepresentation::None => unreachable!(),
        }
    }

    /// TODO(dmercadier): Using a Branch would open more optimization opportunities
    /// for BranchElimination compared to using a Select. However, in most cases,
    /// Maglev should avoid materializing JS booleans, so there is a good chance
    /// that it we actually need to do it, it's because we have to, and
    /// BranchElimination probably cannot help. Thus, using a Select rather than a
    /// Branch leads to smaller graphs, which is generally beneficial. Still, once
    /// the graph builder is finished, we should evaluate whether Select or Branch
    /// is the best choice here.
    #[inline]
    pub unsafe fn convert_word32_to_js_bool(&self, b: V<Word32>, flip: bool) -> V<Boolean> {
        let mut true_idx = V::<Boolean>::from_v_true(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.true_value()),
        );
        let mut false_idx = V::<Boolean>::from_v_false(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.false_value()),
        );
        if flip {
            swap_mut(true_idx.p(), false_idx.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).select(
            ConstOrV::from_v(b),
            true_idx,
            false_idx,
            RegisterRepresentation::tagged(),
            BranchHint::None,
            SelectOpImplementation::ForceBranch,
        )
    }

    /// The elements of an arguments object or of a rest parameter don't have to
    /// exist if the function only reads single elements, which are on the stack.
    /// Frame states describe the elements without the object.
    #[inline]
    pub unsafe fn find_elidable_arguments_elements(&self, graph: Ptr<Graph>) {
        let visit_inputs = move |node: Ptr<NodeBase>| {
            let mut i: i32 = 0;
            while i < node.input_count() {
                'next: {
                    let elements = node
                        .input_node_mut(i)
                        .try_cast_mut::<ArgumentsElements, { NodeBase::OPCODE_OF_ARGUMENTS_ELEMENTS as u16 }>();
                    if elements.is_null() {
                        break 'next;
                    }
                    if node.is::<{ NodeBase::OPCODE_OF_ASSUME_MAP as u16 }>() {
                        break 'next;
                    }
                    if node.is::<{ NodeBase::OPCODE_OF_LOAD_FIXED_ARRAY_ELEMENT as u16 }>() {
                        break 'next;
                    }
                    {
                        let load =
                            node.try_cast_mut::<LoadTaggedField, { NodeBase::OPCODE_OF_LOAD_TAGGED_FIELD as u16 }>();
                        if !load.is_null() && (*load).offset() >= FixedArray::offset_of_data_start_fixed_array() {
                            break 'next;
                        }
                    }
                    let load = node.try_cast_mut::<LoadInt32, { NodeBase::OPCODE_OF_LOAD_INT32 as u16 }>();
                    if !load.is_null() && (*load).offset() as usize == offset_of!(FixedArray, base.base.length) {
                        break 'next;
                    }
                    erase(self.elided_arguments_elements.p(), elements.p());
                }
                i += 1;
            }
        };
        for block in rt::values(graph.begin(), graph.end()) {
            let range = block.nodes();
            for node in rt::values(range.begin_mut(), range.end_mut()) {
                if node.is_null() {
                    continue;
                }
                // Parameters may be mapped to a context.
                let elements =
                    node.try_cast_mut::<ArgumentsElements, { NodeBase::OPCODE_OF_ARGUMENTS_ELEMENTS as u16 }>();
                if !elements.is_null()
                    && !matches!(elements.create_arguments_type(), CreateArgumentsType::MappedArguments)
                {
                    self.elided_arguments_elements.push_back_copy(elements);
                }
            }
        }
        for block in rt::values(graph.begin(), graph.end()) {
            if self.elided_arguments_elements.empty() {
                return;
            }
            if block.has_phi() {
                let range = block.phis();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while !begin.eq(end) {
                    let phi = *begin.deref();
                    visit_inputs(phi.base.base.p());
                    begin.inc();
                }
            }
            let range = block.nodes();
            for node in rt::values(range.begin_mut(), range.end_mut()) {
                if !node.is_null() {
                    visit_inputs(node.cast());
                }
            }
            visit_inputs(block.control_node().cast());
        }
    }

    #[inline]
    pub unsafe fn is_elided(&self, elements: Ptr<ArgumentsElements>) -> bool {
        !eq_wrap_iter(
            find_wrap_iter::<_, _, *mut ArgumentsElements>(
                self.elided_arguments_elements.begin_mut(),
                self.elided_arguments_elements.end_mut(),
                elements.p(),
            ),
            self.elided_arguments_elements.end_mut(),
        )
    }

    #[inline]
    pub unsafe fn try_get_elided_arguments_elements(&self, input: Input) -> Ptr<ArgumentsElements> {
        let elements =
            input.node().try_cast_mut::<ArgumentsElements, { NodeBase::OPCODE_OF_ARGUMENTS_ELEMENTS as u16 }>();
        if !elements.is_null() && self.is_elided(elements) { elements } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn argument_index(&self, load: Ptr<LoadTaggedField>) -> i32 {
        (*load).offset().wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE
    }

    #[inline]
    pub unsafe fn arguments_elements_length(&self, elements: Ptr<ArgumentsElements>) -> V<Word32> {
        if matches!(elements.create_arguments_type(), CreateArgumentsType::RestParameter) {
            return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .untag_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .rest_length(elements.formal_parameter_count()),
                );
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .untag_smi(self.map_input_as::<Smi>(elements.arguments_count_input(), true))
    }

    #[inline]
    pub unsafe fn load_argument(&self, elements: Ptr<ArgumentsElements>, index: V<Word64>) -> V<Object> {
        let mut first = CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP;
        if matches!(elements.create_arguments_type(), CreateArgumentsType::RestParameter) {
            first = first.wrapping_add(elements.formal_parameter_count());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_stack_argument(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .frame_pointer(),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word_ptr_add(
                        ConstOrV::from_v(index),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(first as usize),
                    ),
            )
    }

    #[inline]
    pub unsafe fn convert_word_ptr_to_js_bool(&self, b: V<Word64>, flip: bool) -> V<Boolean> {
        let mut true_idx = V::<Boolean>::from_v_true(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.true_value()),
        );
        let mut false_idx = V::<Boolean>::from_v_false(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.false_value()),
        );
        if flip {
            swap_mut(true_idx.p(), false_idx.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).select(
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word_ptr_equal(ConstOrV::from_v(b), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)),
            ),
            false_idx,
            true_idx,
            RegisterRepresentation::tagged(),
            BranchHint::None,
            SelectOpImplementation::ForceBranch,
        )
    }

    /// The index of an access that comes after its bounds check. As it isn't
    /// negative, zero extension gives the same as sign extension, and costs
    /// nothing on machines whose 32-bit operations clear the upper half.
    #[inline]
    pub unsafe fn element_index(&self, index: V<Word32>) -> V<Word64> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .change_uint32_to_uint_ptr(index)
    }

    #[inline]
    pub unsafe fn element_index_input(&self, index: Input) -> V<Word64> {
        self.element_index(self.map_input_as::<Word32>(index, true))
    }

    /// This function corresponds to MaglevAssembler::ToBoolean.
    #[inline]
    pub unsafe fn to_bit(
        &self,
        input: Input,
        assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Word32> {
        // TODO(dmercadier): {input} in Maglev is of type Object (like, any
        // HeapObject or Smi). However, the implementation of ToBoolean in Maglev is
        // identical to the lowering of TruncateJSPrimitiveToUntaggedOp(Bit) in
        // Turboshaft (which is done in MachineLoweringReducer), so we're using
        // TruncateJSPrimitiveToUntaggedOp with a non-JSPrimitive input (but it
        // still works). We should avoid doing this to avoid any confusion. Renaming
        // truncate_js_primitive_to_untagged to TruncateObjectToUntagged might be the
        // proper fix, in particular because it seems that the Turbofan input to
        // this operation is indeed an Object rather than a JSPrimitive (since
        // we use this operation in the regular TF->TS graph builder to translate
        // truncate_tagged_to_bit and truncate_tagged_pointer_to_bit).
        V::cast(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .truncate_js_primitive_to_untagged(
                    V::from_op_index(self.map_node_base(input.node().base.base.p(), true)),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                    assumptions,
                ),
        )
    }

    /// Converts a Float64 to a Word32 boolean, correctly producing 0 for NaN, by
    /// relying on the fact that "0.0 < abs(x)" is only false for NaN and 0.
    #[inline]
    pub unsafe fn float64_to_bit(&self, input: V<Float64>) -> V<Word32> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).float64_less_than(
            <ConstOrV<Float64, f64>>::new(0.0),
            ConstOrV::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .float64_abs(ConstOrV::from_v(input)),
            ),
        )
    }

    /// Allocates the closure inline if its instantiation site has seen more than
    /// one of them, like JSCreateLowering::reduce_js_create_closure.
    #[inline]
    pub unsafe fn try_inline_create_closure(&self, node: Ptr<FastCreateClosure>) -> OptionalV<JSFunction> {
        let shared = node.shared_function_info();
        let feedback_cell = node.feedback_cell();
        if !feedback_cell.map(self.broker).equals(self.broker.many_closures_cell_map().base.base) {
            return OptionalV::nullopt();
        }
        // Class constructors need more fields, and builtins have static dispatch
        // handles.
        if is_class_constructor(shared.kind()) || shared.has_builtin_id() {
            return OptionalV::nullopt();
        }
        let map =
            self.broker.target_native_context().get_function_map_from_index(self.broker, shared.function_map_index());
        rt::dcheck!(!map.is_inobject_slack_tracking_in_progress());
        rt::dcheck!(!map.is_dictionary_map());
        let context = V::<Context>::from_op_index(self.map_input(node.context_input(), true));
        let cell = V::<HeapObject>::from_v_feedback_cell(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(feedback_cell.object()),
        );
        let empty_fixed_array = V::<HeapObject>::from_v_fixed_array(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.local_factory.empty_fixed_array()),
        );
        // DCHECK_NE(feedback_cell.object()->dispatch_handle(), NULL_JS_DISPATCH_HANDLE);
        let dispatch_handle =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_field::<Word32>(
                    V::from_v_heap_object(cell),
                    Ptr::to(&mut AccessBuilder::for_feedback_cell_dispatch_handle_no_write_barrier()),
                );
        const { assert!(JSFunctionWithoutPrototype::HEADER_SIZE == 7 * TAGGED_SIZE) };
        let mut closure = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .allocate::<JSFunction>(
            ConstOrV::<Word64, usize, optional_2<usize>>::new(map.instance_size() as usize),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(map.object()),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                V::from_v_heap_object(empty_fixed_array),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                V::from_v_heap_object(empty_fixed_array),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_function_shared_function_info()),
                V::from_v_shared_function_info(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(shared.object()),
                ),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_function_context()),
                V::from_v_context(context),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_function_feedback_cell()),
                V::from_v_heap_object(cell),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                closure.p(),
                Ptr::to(&mut AccessBuilder::for_js_function_dispatch_handle_no_write_barrier()),
                V::from_v_word32_word_with_bits(dispatch_handle),
            );
        if is_js_function_with_prototype(map.instance_type()) {
            const { assert!(JSFunctionWithPrototype::HEADER_SIZE == 8 * TAGGED_SIZE) };
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .initialize_field_field_access(
                    closure.p(),
                    Ptr::to(&mut AccessBuilder::for_js_function_prototype_or_initial_map()),
                    V::from_v_the_hole(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant(self.local_factory.the_hole_value()),
                    ),
                );
        }
        let mut i: i32 = 0;
        while i < map.get_in_object_properties() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .initialize_field_field_access(
                    closure.p(),
                    Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(map, i, MachineType::AnyTagged())),
                    V::from_v_heap_object(self.undefined_value),
                );
            i += 1;
        }
        OptionalV::from_v(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .finish_initialization(closure.p()),
        )
    }

    #[inline]
    pub unsafe fn should_lazy_deopt_on_throw(&self, node: Ptr<NodeBase>) -> LazyDeoptOnThrow {
        if !node.properties().can_throw() {
            return LazyDeoptOnThrow::new(false);
        }
        let info = node.exception_handler_info_mut();
        if info.should_lazy_deopt() {
            return LazyDeoptOnThrow::new(true);
        }
        LazyDeoptOnThrow::new(false)
    }

    #[inline]
    pub unsafe fn map_phi_input(&self, input: Input, input_index: i32) -> OpIndex {
        self.map_phi_input_node_base(input.node().base.base.p(), input_index)
    }

    #[inline]
    pub unsafe fn map_phi_input_node_base(&self, node: Ptr<NodeBase>, input_index: i32) -> OpIndex {
        if node == self.maglev_generator_context_node {
            let generator_context = rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .get_variable(self.generator_context);
            if self.asm().current_block().contains(generator_context) {
                rt::dcheck!(!self.asm().current_block().is_loop());
                // DCHECK(__ output_graph().Get(generator_context).Is<PhiOp>());
                // If {generator_context} is a Phi defined in the current block and it's
                // used as input for another Phi, then we need to use it's value from
                // the correct predecessor, since a Phi can't be an input to another Phi
                // in the same block.
                return rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >
                )
                .get_predecessor_value(self.generator_context, input_index);
            }
            return generator_context;
        }
        self.map_node_base(node, true)
    }

    #[inline]
    pub unsafe fn map_input(&self, input: Input, can_be_invalid: bool) -> OpIndex {
        self.map_node_base(input.node().base.base.p(), can_be_invalid)
    }

    #[inline]
    pub unsafe fn map_node_base(&self, node: Ptr<NodeBase>, can_be_invalid: bool) -> OpIndex {
        // If {can_be_invalid} is true (which it should be in most cases) and we're
        // currently in unreachable code, then `OpIndex::invalid` is returned. The
        // only case where `can_be_invalid` is false is FixLoopPhis: this is called
        // after having emitted the backedge Goto, which means that we are in
        // unreachable code, but we know that the mappings should still exist.
        if can_be_invalid && self.asm().generating_unreachable_operations() {
            return OpIndex::invalid();
        }
        if node == self.maglev_generator_context_node {
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >,
                >
            )
            .get_variable(self.generator_context);
        }
        // DCHECK(node_mapping[node].valid());
        *UnorderedMapOpIndexNodeBase::index_copy(&self.node_mapping, node.p())
    }

    #[inline]
    pub unsafe fn map(&self, block: Ptr<BasicBlock>) -> Ptr<Block> {
        *UnorderedMapBlock::index_copy(&self.block_mapping, block.p())
    }

    #[inline]
    pub unsafe fn set_map(&self, node: Ptr<NodeBase>, mut idx: V<Any>) {
        if self.asm().generating_unreachable_operations() {
            return;
        }
        rt::dcheck!(idx.base.valid());
        // DCHECK_EQ(__ output_graph().Get(idx).outputs_rep().size(), 1);
        UnorderedMapOpIndexNodeBase::insert_or_assign_any(&self.node_mapping, node.p(), idx.p());
    }

    #[inline]
    pub unsafe fn set_map_maybe_multi_return(&self, node: Ptr<NodeBase>, idx: V<Any>) {
        let op = self.asm().output_graph().get_mut(idx.base);
        let tuple = op.try_cast::<MakeTupleOp, { OperationT::<MakeTupleOp>::OPCODE as u8 }>();
        if !tuple.is_null() {
            // If the call returned multiple values, then in Maglev, {node} is
            // used as the 1st returned value, and a GetSecondReturnedValue node is
            // used to access the 2nd value. We thus call `set_map` with the 1st
            // projection of the call, and record the 2nd projection in
            // {second_return_value}, which we'll use when translating
            // GetSecondReturnedValue.
            rt::dcheck!(tuple.input_count == 2);
            self.set_map(node, tuple.input(0));
            self.m().second_return_value = tuple.input_as_object(1);
        } else {
            self.set_map(node, idx);
        }
    }

    #[inline]
    // DCHECK(native_context.valid());
    pub unsafe fn native_context(&self) -> V<NativeContext> { self.native_context }

    pub const DEFAULT_SWITCH_VAR_VALUE: i32 = -1;
}

rt::forward!(GraphBuildingNodeProcessor as Process<HeapConstant>: process(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(GraphBuildingNodeProcessor as Process<RootConstant>: process(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_root_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Constant>: process(&self, node: Ptr<Int32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<Uint32Constant>: process(&self, node: Ptr<Uint32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<IntPtrConstant>: process(&self, node: Ptr<IntPtrConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Constant>: process(&self, node: Ptr<Float64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<HoleyFloat64Constant>: process(&self, node: Ptr<HoleyFloat64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<SmiConstant>: process(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<TaggedIndexConstant>: process(&self, node: Ptr<TaggedIndexConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_index_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<TrustedConstant>: process(&self, node: Ptr<TrustedConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trusted_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<InitialValue>: process(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_initial_value);
rt::forward!(GraphBuildingNodeProcessor as Process<RegisterInput>: process(&self, node: Ptr<RegisterInput>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_register_input);
rt::forward!(GraphBuildingNodeProcessor as Process<FunctionEntryStackCheck>: process(&self, node: Ptr<FunctionEntryStackCheck>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_function_entry_stack_check);
rt::forward!(GraphBuildingNodeProcessor as Process<Phi>: process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_phi);
rt::forward!(GraphBuildingNodeProcessor as Process<Call>: process(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call);
rt::forward!(GraphBuildingNodeProcessor as Process<CallKnownJSFunction>: process(&self, node: Ptr<CallKnownJSFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_js_function);
rt::forward!(GraphBuildingNodeProcessor as Process<CallKnownBuiltin>: process(&self, node: Ptr<CallKnownBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_builtin);
rt::forward!(GraphBuildingNodeProcessor as Process<CallKnownApiFunction>: process(&self, node: Ptr<CallKnownApiFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_api_function);
rt::forward!(GraphBuildingNodeProcessor as Process<CallBuiltin>: process(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_builtin);
rt::forward!(GraphBuildingNodeProcessor as Process<CallRuntime>: process(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_runtime);
rt::forward!(GraphBuildingNodeProcessor as Process<Throw>: process(&self, node: Ptr<Throw>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw);
rt::forward!(GraphBuildingNodeProcessor as Process<ThrowReferenceErrorIfTdzHole>: process(&self, node: Ptr<ThrowReferenceErrorIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_reference_error_if_tdz_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<ThrowIfNotSuperConstructor>: process(&self, node: Ptr<ThrowIfNotSuperConstructor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_super_constructor);
rt::forward!(GraphBuildingNodeProcessor as Process<ThrowSuperAlreadyCalledIfNotTdzHole>: process(&self, node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_already_called_if_not_tdz_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<ThrowSuperNotCalledIfTdzHole>: process(&self, node: Ptr<ThrowSuperNotCalledIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_not_called_if_tdz_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<ThrowIfNotCallable>: process(&self, node: Ptr<ThrowIfNotCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_callable);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateFunctionContext>: process(&self, node: Ptr<CreateFunctionContext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_function_context);
rt::forward!(GraphBuildingNodeProcessor as Process<FastCreateClosure>: process(&self, node: Ptr<FastCreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fast_create_closure);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateClosure>: process(&self, node: Ptr<CreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_closure);
rt::forward!(GraphBuildingNodeProcessor as Process<CallWithArrayLike>: process(&self, node: Ptr<CallWithArrayLike>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_array_like);
rt::forward!(GraphBuildingNodeProcessor as Process<CallWithSpread>: process(&self, node: Ptr<CallWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_spread);
rt::forward!(GraphBuildingNodeProcessor as Process<CallForwardVarargs>: process(&self, node: Ptr<CallForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_forward_varargs);
rt::forward!(GraphBuildingNodeProcessor as Process<Construct>: process(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct);
rt::forward!(GraphBuildingNodeProcessor as Process<ConstructWithSpread>: process(&self, node: Ptr<ConstructWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_with_spread);
rt::forward!(GraphBuildingNodeProcessor as Process<ConstructForwardVarargs>: process(&self, node: Ptr<ConstructForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_forward_varargs);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckConstructResult>: process(&self, node: Ptr<CheckConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_construct_result);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckDerivedConstructResult>: process(&self, node: Ptr<CheckDerivedConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_derived_construct_result);
rt::forward!(GraphBuildingNodeProcessor as Process<SetKeyedGeneric>: process(&self, node: Ptr<SetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_keyed_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<GetKeyedGeneric>: process(&self, node: Ptr<GetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_keyed_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<SetNamedGeneric>: process(&self, node: Ptr<SetNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_named_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadNamedGeneric>: process(&self, node: Ptr<LoadNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDictionaryField>: process(&self, node: Ptr<LoadDictionaryField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_dictionary_field);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadNamedFromSuperGeneric>: process(&self, node: Ptr<LoadNamedFromSuperGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_from_super_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadGlobal>: process(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_global);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreGlobal>: process(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_global);
rt::forward!(GraphBuildingNodeProcessor as Process<DefineKeyedOwnGeneric>: process(&self, node: Ptr<DefineKeyedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_keyed_own_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<DefineNamedOwnGeneric>: process(&self, node: Ptr<DefineNamedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_named_own_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<GetIterator>: process(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_iterator);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateShallowObjectLiteral>: process(&self, node: Ptr<CreateShallowObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_object_literal);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateShallowArrayLiteral>: process(&self, node: Ptr<CreateShallowArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_array_literal);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreInArrayLiteralGeneric>: process(&self, node: Ptr<StoreInArrayLiteralGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_in_array_literal_generic);
rt::forward!(GraphBuildingNodeProcessor as Process<MapPrototypeGet>: process(&self, node: Ptr<MapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get);
rt::forward!(GraphBuildingNodeProcessor as Process<MapPrototypeGetInt32Key>: process(&self, node: Ptr<MapPrototypeGetInt32Key>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get_int32_key);
rt::forward!(GraphBuildingNodeProcessor as Process<SetPrototypeHas>: process(&self, node: Ptr<SetPrototypeHas>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_prototype_has);
rt::forward!(GraphBuildingNodeProcessor as Process<WeakMapPrototypeGet>: process(&self, node: Ptr<WeakMapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_weak_map_prototype_get);
rt::forward!(GraphBuildingNodeProcessor as Process<StringSlice>: process(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_slice);
rt::forward!(GraphBuildingNodeProcessor as Process<StringSubstring>: process(&self, node: Ptr<StringSubstring>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_substring);
rt::forward!(GraphBuildingNodeProcessor as Process<ObjectIsArray>: process(&self, node: Ptr<ObjectIsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_object_is_array);
rt::forward!(GraphBuildingNodeProcessor as Process<ProcessWasmArgument>: process(&self, node: Ptr<ProcessWasmArgument>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_process_wasm_argument);
rt::forward!(GraphBuildingNodeProcessor as Process<TestInstanceOf>: process(&self, node: Ptr<TestInstanceOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_instance_of);
rt::forward!(GraphBuildingNodeProcessor as Process<DeleteProperty>: process(&self, node: Ptr<DeleteProperty>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_delete_property);
rt::forward!(GraphBuildingNodeProcessor as Process<ToName>: process(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_name);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateRegExpLiteral>: process(&self, node: Ptr<CreateRegExpLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_regexp_literal);
rt::forward!(GraphBuildingNodeProcessor as Process<GetTemplateObject>: process(&self, node: Ptr<GetTemplateObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_template_object);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateObjectLiteral>: process(&self, node: Ptr<CreateObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_object_literal);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateFastArrayElements>: process(&self, node: Ptr<CreateFastArrayElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_fast_array_elements);
rt::forward!(GraphBuildingNodeProcessor as Process<NewConsString>: process(&self, node: Ptr<NewConsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_new_cons_string);
rt::forward!(GraphBuildingNodeProcessor as Process<CreateArrayLiteral>: process(&self, node: Ptr<CreateArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_array_literal);
rt::forward!(GraphBuildingNodeProcessor as Process<ForInPrepare>: process(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_prepare);
rt::forward!(GraphBuildingNodeProcessor as Process<ForInNext>: process(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_next);
rt::forward!(GraphBuildingNodeProcessor as Process<FulfillPromise>: process(&self, node: Ptr<FulfillPromise>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_fulfill_promise);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckSmi>: process(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_smi);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckInt32IsSmi>: process(&self, node: Ptr<CheckInt32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_is_smi);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckUint32IsSmi>: process(&self, node: Ptr<CheckUint32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_uint32_is_smi);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckIntPtrIsSmi>: process(&self, node: Ptr<CheckIntPtrIsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int_ptr_is_smi);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckFloat64IsSmi>: process(&self, node: Ptr<CheckFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_check_float64_is_smi);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckHoleyFloat64IsSmi>: process(&self, node: Ptr<CheckHoleyFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_check_holey_float64_is_smi);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckNumber>: process(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_number);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckHeapObject>: process(&self, node: Ptr<CheckHeapObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_heap_object);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedNumberToInt32>: process(&self, node: Ptr<CheckedNumberToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckMaps>: process(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckHomomorphicMap>: process(&self, node: Ptr<CheckHomomorphicMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_homomorphic_map);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckMapsWithAlreadyLoadedMap>: process(&self, node: Ptr<CheckMapsWithAlreadyLoadedMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_already_loaded_map);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckMapsWithMigration>: process(&self, node: Ptr<CheckMapsWithMigration>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckMapsWithMigrationAndDeopt>: process(&self, node: Ptr<CheckMapsWithMigrationAndDeopt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration_and_deopt);
rt::forward!(GraphBuildingNodeProcessor as Process<MigrateMapIfNeeded>: process(&self, node: Ptr<MigrateMapIfNeeded>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_migrate_map_if_needed);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckValue>: process(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckValueEqualsInt32>: process(&self, node: Ptr<CheckValueEqualsInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value_equals_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckFloat64SameValue>: process(&self, node: Ptr<CheckFloat64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_float64_same_value);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckString>: process(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckStringOrStringWrapper>: process(&self, node: Ptr<CheckStringOrStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_string_wrapper);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckStringOrOddball>: process(&self, node: Ptr<CheckStringOrOddball>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_oddball);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckSymbol>: process(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_symbol);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckInstanceType>: process(&self, node: Ptr<CheckInstanceType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_instance_type);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckDynamicValue>: process(&self, node: Ptr<CheckDynamicValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_dynamic_value);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiSizedInt32>: process(&self, node: Ptr<CheckedSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_sized_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckNotHole>: process(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckNotUndefined>: process(&self, node: Ptr<CheckNotUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_undefined);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckHoleyFloat64NotHoleOrUndefined>: process(&self, node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_holey_float64_not_hole_or_undefined);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckInt32Condition>: process(&self, node: Ptr<CheckInt32Condition>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_condition);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckMaglevType>: process(&self, node: Ptr<CheckMaglevType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maglev_type);
rt::forward!(GraphBuildingNodeProcessor as Process<AllocationBlock>: process(&self, node: Ptr<AllocationBlock>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocation_block);
rt::forward!(GraphBuildingNodeProcessor as Process<InlinedAllocation>: process(&self, node: Ptr<InlinedAllocation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_inlined_allocation);
rt::forward!(GraphBuildingNodeProcessor as Process<EnsureWritableFastElements>: process(&self, node: Ptr<EnsureWritableFastElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_ensure_writable_fast_elements);
rt::forward!(GraphBuildingNodeProcessor as Process<MaybeGrowFastElements>: process(&self, node: Ptr<MaybeGrowFastElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_maybe_grow_fast_elements);
rt::forward!(GraphBuildingNodeProcessor as Process<ExtendPropertiesBackingStore>: process(&self, node: Ptr<ExtendPropertiesBackingStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_extend_properties_backing_store);
rt::forward!(GraphBuildingNodeProcessor as Process<TransitionAndStoreArrayElement>: process(&self, node: Ptr<TransitionAndStoreArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_and_store_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<TransitionElementsKindOrCheckMap>: process(&self, node: Ptr<TransitionElementsKindOrCheckMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_elements_kind_or_check_map);
rt::forward!(GraphBuildingNodeProcessor as Process<TransitionElementsKind>: process(&self, node: Ptr<TransitionElementsKind>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_elements_kind);
rt::forward!(GraphBuildingNodeProcessor as Process<HasInPrototypeChain>: process(&self, node: Ptr<HasInPrototypeChain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_has_in_prototype_chain);
rt::forward!(GraphBuildingNodeProcessor as Process<UpdateJSArrayLength>: process(&self, node: Ptr<UpdateJSArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_update_js_array_length);
rt::forward!(GraphBuildingNodeProcessor as Process<AllocateElementsArray>: process(&self, node: Ptr<AllocateElementsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocate_elements_array);
rt::forward!(GraphBuildingNodeProcessor as Process<StringConcat>: process(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_concat);
rt::forward!(GraphBuildingNodeProcessor as Process<UnwrapStringWrapper>: process(&self, node: Ptr<UnwrapStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unwrap_string_wrapper);
rt::forward!(GraphBuildingNodeProcessor as Process<ConsStringMap>: process(&self, node: Ptr<ConsStringMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_cons_string_map);
rt::forward!(GraphBuildingNodeProcessor as Process<StringEqual>: process(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<StringLength>: process(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_length);
rt::forward!(GraphBuildingNodeProcessor as Process<StringIndexOf>: process(&self, node: Ptr<StringIndexOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_index_of);
rt::forward!(GraphBuildingNodeProcessor as Process<StringLocaleCompareIntl>: process(&self, node: Ptr<StringLocaleCompareIntl>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_locale_compare_intl);
rt::forward!(GraphBuildingNodeProcessor as Process<StringAt>: process(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_at);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedInternalizedString>: process(&self, node: Ptr<CheckedInternalizedString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_internalized_string);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckValueEqualsString>: process(&self, node: Ptr<CheckValueEqualsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value_equals_string);
rt::forward!(GraphBuildingNodeProcessor as Process<BuiltinStringFromCharCode>: process(&self, node: Ptr<BuiltinStringFromCharCode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_from_char_code);
rt::forward!(GraphBuildingNodeProcessor as Process<BuiltinStringPrototypeCharCodeOrCodePointAt>: process(&self, node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(GraphBuildingNodeProcessor as Process<ToString>: process(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_string);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ToString>: process(&self, node: Ptr<Int32ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_string);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64ToString>: process(&self, node: Ptr<Float64ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_string);
rt::forward!(GraphBuildingNodeProcessor as Process<SmiToString>: process(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_to_string);
rt::forward!(GraphBuildingNodeProcessor as Process<NumberToString>: process(&self, node: Ptr<NumberToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_number_to_string);
rt::forward!(GraphBuildingNodeProcessor as Process<ArgumentsLength>: process(&self, node: Ptr<ArgumentsLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_length);
rt::forward!(GraphBuildingNodeProcessor as Process<ArgumentsElements>: process(&self, node: Ptr<ArgumentsElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_elements);
rt::forward!(GraphBuildingNodeProcessor as Process<RestLength>: process(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_rest_length);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadContextSlotNoCells>: process(&self, node: Ptr<LoadContextSlotNoCells>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot_no_cells);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadContextSlot>: process(&self, node: Ptr<LoadContextSlot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadInt32>: process(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_double_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadHoleyFixedDoubleArrayElement>: process(&self, node: Ptr<LoadHoleyFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_holey_fixed_double_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreTaggedFieldNoWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_no_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreTaggedFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_with_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreContextSlotWithWriteBarrier>: process(&self, node: Ptr<StoreContextSlotWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_context_slot_with_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreSmiContextCell>: process(&self, node: Ptr<StoreSmiContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_smi_context_cell);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreInt32ContextCell>: process(&self, node: Ptr<StoreInt32ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_context_cell);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFloat64ContextCell>: process(&self, node: Ptr<StoreFloat64ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64_context_cell);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreTrustedPointerFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_trusted_pointer_field_with_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFixedDoubleArrayHole>: process(&self, node: Ptr<StoreFixedDoubleArrayHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFixedHoleyDoubleArrayElement>: process(&self, node: Ptr<StoreFixedHoleyDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_holey_double_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreMap>: process(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_map);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreInt32>: process(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadEnumCacheLength>: process(&self, node: Ptr<LoadEnumCacheLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_enum_cache_length);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckCacheIndicesNotCleared>: process(&self, node: Ptr<CheckCacheIndicesNotCleared>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_cache_indices_not_cleared);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadTaggedFieldByFieldIndex>: process(&self, node: Ptr<LoadTaggedFieldByFieldIndex>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field_by_field_index);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadTypedArrayLength>: process(&self, node: Ptr<LoadTypedArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_typed_array_length);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDataViewByteLength>: process(&self, node: Ptr<LoadDataViewByteLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_byte_length);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDataViewDataPointer>: process(&self, node: Ptr<LoadDataViewDataPointer>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_data_pointer);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckTypedArrayBounds>: process(&self, node: Ptr<CheckTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_bounds);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadUnsignedIntTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadSignedIntTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDoubleTypedArrayElement>: process(&self, node: Ptr<LoadDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadUnsignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_constant_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadSignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_constant_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDoubleConstantTypedArrayElement>: process(&self, node: Ptr<LoadDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_constant_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreIntTypedArrayElement>: process(&self, node: Ptr<StoreIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreDoubleTypedArrayElement>: process(&self, node: Ptr<StoreDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreIntConstantTypedArrayElement>: process(&self, node: Ptr<StoreIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_constant_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreDoubleConstantTypedArrayElement>: process(&self, node: Ptr<StoreDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_constant_typed_array_element);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckJSDataViewBounds>: process(&self, node: Ptr<CheckJSDataViewBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_data_view_bounds);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadInt32DataViewElement>: process(&self, node: Ptr<LoadInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32_data_view_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadUint32DataViewElement>: process(&self, node: Ptr<LoadUint32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_uint32_data_view_element);
rt::forward!(GraphBuildingNodeProcessor as Process<LoadDoubleDataViewElement>: process(&self, node: Ptr<LoadDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_data_view_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreInt32DataViewElement>: process(&self, node: Ptr<StoreInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_data_view_element);
rt::forward!(GraphBuildingNodeProcessor as Process<StoreDoubleDataViewElement>: process(&self, node: Ptr<StoreDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_data_view_element);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckTypedArrayValid>: process(&self, node: Ptr<CheckTypedArrayValid>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_valid);
rt::forward!(GraphBuildingNodeProcessor as Process<Jump>: process(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckpointedJump>: process(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checkpointed_jump);
rt::forward!(GraphBuildingNodeProcessor as Process<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump_loop);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Compare>: process(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Compare>: process(&self, node: Ptr<Float64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64SameValue>: process(&self, node: Ptr<Float64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_same_value);
rt::forward!(GraphBuildingNodeProcessor as Process<BigIntBinaryOperation>: process(&self, node: Ptr<BigIntBinaryOperation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_binary_operation);
rt::forward!(GraphBuildingNodeProcessor as Process<BigIntCompare>: process(&self, node: Ptr<BigIntCompare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<BigIntNegate>: process(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_negate);
rt::forward!(GraphBuildingNodeProcessor as Process<TaggedEqual>: process(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<TaggedNotEqual>: process(&self, node: Ptr<TaggedNotEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_not_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<TestUndetectable>: process(&self, node: Ptr<TestUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_undetectable);
rt::forward!(GraphBuildingNodeProcessor as Process<TestTypeOf>: process(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_type_of);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckDetectableCallable>: process(&self, node: Ptr<CheckDetectableCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_detectable_callable);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckJSReceiverOrNullOrUndefined>: process(&self, node: Ptr<CheckJSReceiverOrNullOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_receiver_or_null_or_undefined);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfToBooleanTrue>: process(&self, node: Ptr<BranchIfToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_to_boolean_true);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfInt32Compare>: process(&self, node: Ptr<BranchIfInt32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfUint32Compare>: process(&self, node: Ptr<BranchIfUint32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_uint32_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfFloat64Compare>: process(&self, node: Ptr<BranchIfFloat64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_compare);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfInt32ToBooleanTrue>: process(&self, node: Ptr<BranchIfInt32ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_to_boolean_true);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfInt32BitwiseAndNonZero>: process(&self, node: Ptr<BranchIfInt32BitwiseAndNonZero>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_bitwise_and_non_zero);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfIntPtrToBooleanTrue>: process(&self, node: Ptr<BranchIfIntPtrToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int_ptr_to_boolean_true);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<BranchIfFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_branch_if_float64_to_boolean_true);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<BranchIfHoleyFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_branch_if_holey_float64_to_boolean_true);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfFloat64IsHole>: process(&self, node: Ptr<BranchIfFloat64IsHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfFloat64IsUndefinedOrHole>: process(&self, node: Ptr<BranchIfFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_undefined_or_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_reference_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfTypedArrayBounds>: process(&self, node: Ptr<BranchIfTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_typed_array_bounds);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfRootConstant>: process(&self, node: Ptr<BranchIfRootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_root_constant);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfUndefinedOrNull>: process(&self, node: Ptr<BranchIfUndefinedOrNull>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undefined_or_null);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfUndetectable>: process(&self, node: Ptr<BranchIfUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undetectable);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfSmi>: process(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_smi);
rt::forward!(GraphBuildingNodeProcessor as Process<BranchIfJSReceiver>: process(&self, node: Ptr<BranchIfJSReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_js_receiver);
rt::forward!(GraphBuildingNodeProcessor as Process<Switch>: process(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_switch);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiUntag>: process(&self, node: Ptr<CheckedSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_untag);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiUntag>: process(&self, node: Ptr<UnsafeSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_untag);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiTagInt32>: process(&self, node: Ptr<CheckedSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiTagUint32>: process(&self, node: Ptr<CheckedSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_uint32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiTagIntPtr>: process(&self, node: Ptr<CheckedSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int_ptr);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedSmiTagFloat64>: process(&self, node: Ptr<CheckedSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_smi_tag_float64);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedSmiTagHoleyFloat64>: process(&self, node: Ptr<CheckedSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_smi_tag_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiTagInt32>: process(&self, node: Ptr<UnsafeSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiTagFloat64>: process(&self, node: Ptr<UnsafeSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiTagHoleyFloat64>: process(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiTagUint32>: process(&self, node: Ptr<UnsafeSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_uint32);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeSmiTagIntPtr>: process(&self, node: Ptr<UnsafeSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int_ptr);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Add>: process(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Subtract>: process(&self, node: Ptr<Int32Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Multiply>: process(&self, node: Ptr<Int32Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Divide>: process(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32MultiplyOverflownBits>: process(&self, node: Ptr<Int32MultiplyOverflownBits>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_overflown_bits);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64SpeculateSafeAdd>: process(&self, node: Ptr<Float64SpeculateSafeAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_speculate_safe_add);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32AddWithOverflow>: process(&self, node: Ptr<Int32AddWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32SubtractWithOverflow>: process(&self, node: Ptr<Int32SubtractWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32MultiplyWithOverflow>: process(&self, node: Ptr<Int32MultiplyWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32DivideWithOverflow>: process(&self, node: Ptr<Int32DivideWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ModulusWithOverflow>: process(&self, node: Ptr<Int32ModulusWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_modulus_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Increment>: process(&self, node: Ptr<Int32Increment>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32Decrement>: process(&self, node: Ptr<Int32Decrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32IncrementWithOverflow>: process(&self, node: Ptr<Int32IncrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32DecrementWithOverflow>: process(&self, node: Ptr<Int32DecrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32NegateWithOverflow>: process(&self, node: Ptr<Int32NegateWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_negate_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32CountLeadingZeros>: process(&self, node: Ptr<Int32CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_count_leading_zeros);
rt::forward!(GraphBuildingNodeProcessor as Process<TaggedCountLeadingZeros>: process(&self, node: Ptr<TaggedCountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_count_leading_zeros);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64CountLeadingZeros>: process(&self, node: Ptr<Float64CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_count_leading_zeros);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Add>: process(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_add);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Subtract>: process(&self, node: Ptr<Float64Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_subtract);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Multiply>: process(&self, node: Ptr<Float64Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_multiply);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Divide>: process(&self, node: Ptr<Float64Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_divide);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Modulus>: process(&self, node: Ptr<Float64Modulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_modulus);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Exponentiate>: process(&self, node: Ptr<Float64Exponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_exponentiate);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Min>: process(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_min);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Max>: process(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_max);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32BitwiseAnd>: process(&self, node: Ptr<Int32BitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_and);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32BitwiseOr>: process(&self, node: Ptr<Int32BitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_or);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32BitwiseXor>: process(&self, node: Ptr<Int32BitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_xor);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ShiftLeft>: process(&self, node: Ptr<Int32ShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_left);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ShiftRight>: process(&self, node: Ptr<Int32ShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ShiftRightLogical>: process(&self, node: Ptr<Int32ShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right_logical);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32BitwiseNot>: process(&self, node: Ptr<Int32BitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_not);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32AbsWithOverflow>: process(&self, node: Ptr<Int32AbsWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_abs_with_overflow);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Negate>: process(&self, node: Ptr<Float64Negate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_negate);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Abs>: process(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_abs);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Round>: process(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64RoundToFloat32>: process(&self, node: Ptr<Float64RoundToFloat32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round_to_float32);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Ieee754Unary>: process(&self, node: Ptr<Float64Ieee754Unary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_unary);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Ieee754Binary>: process(&self, node: Ptr<Float64Ieee754Binary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_binary);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64Sqrt>: process(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_sqrt);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiIncrement>: process(&self, node: Ptr<CheckedSmiIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_increment);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedSmiDecrement>: process(&self, node: Ptr<CheckedSmiDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_decrement);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericAdd>: process(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_add);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericLessThanOrEqual>: process(&self, node: Ptr<GenericLessThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than_or_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericStrictEqual>: process(&self, node: Ptr<GenericStrictEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_strict_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericGreaterThanOrEqual>: process(&self, node: Ptr<GenericGreaterThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than_or_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericShiftRightLogical>: process(&self, node: Ptr<GenericShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right_logical);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericShiftRight>: process(&self, node: Ptr<GenericShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericLessThan>: process(&self, node: Ptr<GenericLessThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericBitwiseOr>: process(&self, node: Ptr<GenericBitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_or);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericGreaterThan>: process(&self, node: Ptr<GenericGreaterThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericBitwiseAnd>: process(&self, node: Ptr<GenericBitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_and);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericDivide>: process(&self, node: Ptr<GenericDivide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_divide);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericEqual>: process(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_equal);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericMultiply>: process(&self, node: Ptr<GenericMultiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_multiply);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericBitwiseXor>: process(&self, node: Ptr<GenericBitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_xor);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericShiftLeft>: process(&self, node: Ptr<GenericShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_left);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericSubtract>: process(&self, node: Ptr<GenericSubtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_subtract);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericModulus>: process(&self, node: Ptr<GenericModulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_modulus);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericExponentiate>: process(&self, node: Ptr<GenericExponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_exponentiate);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericIncrement>: process(&self, node: Ptr<GenericIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_increment);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericBitwiseNot>: process(&self, node: Ptr<GenericBitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_not);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericNegate>: process(&self, node: Ptr<GenericNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_negate);
rt::forward!(GraphBuildingNodeProcessor as Process<GenericDecrement>: process(&self, node: Ptr<GenericDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_decrement);
rt::forward!(GraphBuildingNodeProcessor as Process<ToNumberOrNumeric>: process(&self, node: Ptr<ToNumberOrNumeric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_number_or_numeric);
rt::forward!(GraphBuildingNodeProcessor as Process<LogicalNot>: process(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_logical_not);
rt::forward!(GraphBuildingNodeProcessor as Process<ToBooleanLogicalNot>: process(&self, node: Ptr<ToBooleanLogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean_logical_not);
rt::forward!(GraphBuildingNodeProcessor as Process<ToBoolean>: process(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ToBoolean>: process(&self, node: Ptr<Int32ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_boolean);
rt::forward!(GraphBuildingNodeProcessor as Process<IntPtrToBoolean>: process(&self, node: Ptr<IntPtrToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_boolean);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64ToBoolean>: process(&self, node: Ptr<Float64ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_boolean);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ToNumber>: process(&self, node: Ptr<Int32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_number);
rt::forward!(GraphBuildingNodeProcessor as Process<Uint32ToNumber>: process(&self, node: Ptr<Uint32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_number);
rt::forward!(GraphBuildingNodeProcessor as Process<IntPtrToNumber>: process(&self, node: Ptr<IntPtrToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_number);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64ToTagged>: process(&self, node: Ptr<Float64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_tagged);
rt::forward!(GraphBuildingNodeProcessor as Process<HoleyFloat64ToTagged>: process(&self, node: Ptr<HoleyFloat64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_to_tagged);
rt::forward!(GraphBuildingNodeProcessor as Process<HoleyFloat64IsUndefinedOrHole>: process(&self, node: Ptr<HoleyFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_is_undefined_or_hole);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedNumberToFloat64>: process(&self, node: Ptr<CheckedNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedNumberOrOddballToFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeNumberToFloat64>: process(&self, node: Ptr<UnsafeNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeNumberOrOddballToFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<TruncateUint32ToInt32>: process(&self, node: Ptr<TruncateUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_uint32_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedInt32ToUint32>: process(&self, node: Ptr<CheckedInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int32_to_uint32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedUint32ToInt32>: process(&self, node: Ptr<CheckedUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_uint32_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedIntPtrToInt32>: process(&self, node: Ptr<CheckedIntPtrToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedIntPtrToUint32>: process(&self, node: Ptr<CheckedIntPtrToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_uint32);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeInt32ToUint32>: process(&self, node: Ptr<UnsafeInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_int32_to_uint32);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedObjectToIndex>: process(&self, node: Ptr<CheckedObjectToIndex>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_object_to_index);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<ChangeInt32ToFloat64>: process(&self, node: Ptr<ChangeInt32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_change_int32_to_float64);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<ChangeInt32ToHoleyFloat64>: process(&self, node: Ptr<ChangeInt32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_change_int32_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<ChangeUint32ToFloat64>: process(&self, node: Ptr<ChangeUint32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_change_uint32_to_float64);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<ChangeUint32ToHoleyFloat64>: process(&self, node: Ptr<ChangeUint32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_change_uint32_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<ChangeIntPtrToFloat64>: process(&self, node: Ptr<ChangeIntPtrToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int_ptr_to_float64);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedFloat64ToInt32>: process(&self, node: Ptr<CheckedFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedHoleyFloat64ToInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_holey_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedFloat64ToUint32>: process(&self, node: Ptr<CheckedFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_float64_to_uint32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedHoleyFloat64ToUint32>: process(&self, node: Ptr<CheckedHoleyFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_holey_float64_to_uint32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_float64_to_smi_sized_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<CheckedHoleyFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_checked_holey_float64_to_smi_sized_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<UnsafeFloat64ToInt32>: process(&self, node: Ptr<UnsafeFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_unsafe_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<UnsafeHoleyFloat64ToInt32>: process(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_unsafe_holey_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<TruncateCheckedNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<TruncateUnsafeNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<TruncateFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_truncate_float64_as_safe_int_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<TruncateHoleyFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<TruncateCheckedNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateCheckedNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_or_oddball_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<TruncateUnsafeNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<TruncateFloat64ToInt32>: process(&self, node: Ptr<TruncateFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_truncate_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<TruncateHoleyFloat64ToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_truncate_holey_float64_to_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64ToSilencedFloat64>: process(&self, node: Ptr<Float64ToSilencedFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_silenced_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<ChangeFloat64ToHoleyFloat64>: process(&self, node: Ptr<ChangeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_float64_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedHoleyFloat64ToFloat64>: process(&self, node: Ptr<CheckedHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeHoleyFloat64ToFloat64>: process(&self, node: Ptr<UnsafeHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_holey_float64_to_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<UnsafeFloat64ToHoleyFloat64>: process(&self, node: Ptr<UnsafeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_float64_to_holey_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<ConvertHoleToUndefined>: process(&self, node: Ptr<ConvertHoleToUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_hole_to_undefined);
rt::forward!(GraphBuildingNodeProcessor as Process<ConvertReceiver>: process(&self, node: Ptr<ConvertReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_receiver);
rt::forward!(GraphBuildingNodeProcessor as Process<Int32ToUint8Clamped>: process(&self, node: Ptr<Int32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_uint8_clamped);
rt::forward!(GraphBuildingNodeProcessor as Process<Uint32ToUint8Clamped>: process(&self, node: Ptr<Uint32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_uint8_clamped);
rt::forward!(GraphBuildingNodeProcessor as Process<Float64ToUint8Clamped>: process(&self, node: Ptr<Float64ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_uint8_clamped);
rt::forward!(GraphBuildingNodeProcessor as Process<CheckedNumberOrOddballToUint8Clamped>: process(&self, node: Ptr<CheckedNumberOrOddballToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(GraphBuildingNodeProcessor as Process<ToObject>: process(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_object);
rt::forward!(GraphBuildingNodeProcessor as Process<Return>: process(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_return);
rt::forward!(GraphBuildingNodeProcessor as Process<Deopt>: process(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_deopt);
rt::forward!(GraphBuildingNodeProcessor as Process<SetPendingMessage>: process(&self, node: Ptr<SetPendingMessage>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_pending_message);
rt::forward!(GraphBuildingNodeProcessor as Process<GeneratorStore>: process(&self, node: Ptr<GeneratorStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_store);
rt::forward!(GraphBuildingNodeProcessor as Process<GeneratorRestoreRegister>: process(&self, node: Ptr<GeneratorRestoreRegister>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_restore_register);
rt::forward!(GraphBuildingNodeProcessor as Process<Abort>: process(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_abort);
rt::forward!(GraphBuildingNodeProcessor as Process<Trap>: process(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trap);
rt::forward!(GraphBuildingNodeProcessor as Process<Identity>: process(&self, node: Ptr<Identity>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_identity);
rt::forward!(GraphBuildingNodeProcessor as Process<AssumeMap>: process(&self, node: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_map);
rt::forward!(GraphBuildingNodeProcessor as Process<AssumeType>: process(&self, node: Ptr<AssumeType>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_type);
rt::forward!(GraphBuildingNodeProcessor as Process<Retain>: process(&self, node: Ptr<Retain>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_retain);
rt::forward!(GraphBuildingNodeProcessor as Process<TurbofanStaticAssert>: process(&self, node: Ptr<TurbofanStaticAssert>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_turbofan_static_assert);
rt::forward!(GraphBuildingNodeProcessor as Process<AssertPeeled>: process(&self, node: Ptr<AssertPeeled>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_peeled);
rt::forward!(GraphBuildingNodeProcessor as Process<AssertEscapeAnalysisElided>: process(&self, node: Ptr<AssertEscapeAnalysisElided>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_escape_analysis_elided);
rt::forward!(GraphBuildingNodeProcessor as Process<MajorGCForCompilerTesting>: process(&self, node: Ptr<MajorGCForCompilerTesting>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_major_gc_for_compiler_testing);
rt::forward!(GraphBuildingNodeProcessor as Process<Dead>: process(&self, p1: Ptr<Dead>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead);
rt::forward!(GraphBuildingNodeProcessor as Process<DeadValue>: process(&self, p1: Ptr<DeadValue>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead_value);
rt::forward!(GraphBuildingNodeProcessor as Process<DebugBreak>: process(&self, p1: Ptr<DebugBreak>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_debug_break);
rt::forward!(GraphBuildingNodeProcessor as Process<GapMove>: process(&self, p1: Ptr<GapMove>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_gap_move);
rt::forward!(GraphBuildingNodeProcessor as Process<ConstantGapMove>: process(&self, p1: Ptr<ConstantGapMove>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_constant_gap_move);
rt::forward!(GraphBuildingNodeProcessor as Process<VirtualObject>: process(&self, p1: Ptr<VirtualObject>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_virtual_object);
rt::forward!(GraphBuildingNodeProcessor as Process<ReturnedValue>: process(&self, p1: Ptr<ReturnedValue>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_returned_value);
rt::forward!(GraphBuildingNodeProcessor as Process<GetSecondReturnedValue>: process(&self, node: Ptr<GetSecondReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_second_returned_value);
rt::forward!(GraphBuildingNodeProcessor as Process<ReduceInterruptBudgetForReturn>: process(&self, p1: Ptr<ReduceInterruptBudgetForReturn>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_return);
rt::forward!(GraphBuildingNodeProcessor as Process<ReduceInterruptBudgetForLoop>: process(&self, node: Ptr<ReduceInterruptBudgetForLoop>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_loop);
rt::forward!(GraphBuildingNodeProcessor as Process<HandleNoHeapWritesInterrupt>: process(&self, node: Ptr<HandleNoHeapWritesInterrupt>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_handle_no_heap_writes_interrupt);
rt::forward!(GraphBuildingNodeProcessor as Process<GetContinuationPreservedEmbedderData>: process(&self, node: Ptr<GetContinuationPreservedEmbedderData>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_continuation_preserved_embedder_data);
rt::forward!(GraphBuildingNodeProcessor as Process<SetContinuationPreservedEmbedderData>: process(&self, node: Ptr<SetContinuationPreservedEmbedderData>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_continuation_preserved_embedder_data);
rt::forward!(GraphBuildingNodeProcessor as Process<AssertInt32>: process(&self, node: Ptr<AssertInt32>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<AssertRangeInt32>: process(&self, node: Ptr<AssertRangeInt32>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_int32);
rt::forward!(GraphBuildingNodeProcessor as Process<AssertRangeFloat64>: process(&self, node: Ptr<AssertRangeFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_float64);
rt::forward!(GraphBuildingNodeProcessor as Process<CallSelf>: process(&self, p1: Ptr<CallSelf>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_self);

pub trait FrameState<FrameStateType>: Sized {
    unsafe fn frame_state(
        &self,
        inputs: Vector<OpIndex>,
        inlined: bool,
        data: Ptr<FrameStateData>,
    ) -> V<FrameStateType>;
}

pub trait New<U>: Sized {
    unsafe fn new(index: V<U>) -> V<AnyFrameState>;
}

/// A wrapper around GraphBuildingNodeProcessor that takes care of
///  - skipping nodes when we are in Unreachable code.
///  - recording source positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeProcessorBase {
    pub base: GraphBuildingNodeProcessor,
    pub graph: Ptr<graph::Graph>,
    pub data: Ptr<PipelineData>,
    pub maglev_compilation_unit: Ptr<MaglevCompilationUnit>,
}

rt::derives!(NodeProcessorBase, base: GraphBuildingNodeProcessor);

impl NodeProcessorBase {
    #[inline]
    pub unsafe fn destroy(&self) { GraphBuildingNodeProcessor::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        graph: Ptr<graph::Graph>,
        temp_zone: Ptr<Zone>,
        maglev_compilation_unit: Ptr<MaglevCompilationUnit>,
        bailout: Ptr<optional_2<BailoutReason>>,
    ) {
        GraphBuildingNodeProcessor::construct(self, data, graph, temp_zone, maglev_compilation_unit, bailout);
        self.m().graph = graph;
        self.m().data = data;
        self.m().maglev_compilation_unit = maglev_compilation_unit;
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        GraphBuildingNodeProcessor: Process<NodeT>,
    {
        if self.asm().generating_unreachable_operations() {
            return ProcessResult::Continue;
        }
        if !self.data.node_origins().is_null() && self.maglev_compilation_unit.has_graph_labeller() {
            let maglev_id = self.maglev_compilation_unit.graph_labeller().node_id(node.cast());
            // DCHECK_GE(maglev_id, 0);
            self.asm().set_current_origin(OpIndex::encode_external_id(maglev_id as u32));
        }
        let end_index_before = self.graph.end_index();
        let result = <GraphBuildingNodeProcessor as Process<NodeT>>::process(self, node, state);
        // DCHECK_IMPLIES(result == maglev::ProcessResult::Continue && !GraphBuildingNodeProcessor::Asm()
        //     .generating_unreachable_operations() && maglev::is_value_node(node->opcode()), IsMapped(node));
        // Recording the SourcePositions of the OpIndex that were just created.
        let source = get_current_graph_labeller().get_node_provenance(node.cast()).position;
        let mut idx = end_index_before;
        while idx.ne(self.graph.end_index()) {
            *self.graph.source_positions_mut().index_mut(idx).m() = source;
            idx = self.graph.next_index(idx);
        }
        result
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        GraphBuildingNodeProcessor: ProcessCheckFloat64IsSmi<NodeT>,
    {
        if self.asm().generating_unreachable_operations() {
            return ProcessResult::Continue;
        }
        if !self.data.node_origins().is_null() && self.maglev_compilation_unit.has_graph_labeller() {
            let maglev_id = self.maglev_compilation_unit.graph_labeller().node_id(node.cast());
            // DCHECK_GE(maglev_id, 0);
            self.asm().set_current_origin(OpIndex::encode_external_id(maglev_id as u32));
        }
        let end_index_before = self.graph.end_index();
        let result = <GraphBuildingNodeProcessor as ProcessCheckFloat64IsSmi<NodeT>>::process(self, node, state);
        // DCHECK_IMPLIES(result == maglev::ProcessResult::Continue && !GraphBuildingNodeProcessor::Asm()
        //     .generating_unreachable_operations() && maglev::is_value_node(node->opcode()), IsMapped(node));
        // Recording the SourcePositions of the OpIndex that were just created.
        let source = get_current_graph_labeller().get_node_provenance(node.cast()).position;
        let mut idx = end_index_before;
        while idx.ne(self.graph.end_index()) {
            *self.graph.source_positions_mut().index_mut(idx).m() = source;
            idx = self.graph.next_index(idx);
        }
        result
    }
}

pub trait Process<T>: Sized {
    unsafe fn process(&self, node: Ptr<T>, state: Ptr<ProcessingState>) -> ProcessResult;
}

pub trait ProcessCheckFloat64IsSmi<T>: Sized {
    unsafe fn process(&self, node: Ptr<T>, state: Ptr<ProcessingState>) -> ProcessResult;
}

pub unsafe fn print_bytecode(data: Ptr<PipelineData>, compilation_info: Ptr<MaglevCompilationInfo>) {
    // DCHECK(data.info()->trace_turbo_graph() || v8_flags.print_turbolev_frontend);
    let top_level_unit = compilation_info.toplevel_compilation_unit();
    let code_tracer = data.get_code_tracer();
    rt::object!(tracing_scope = StreamScope::construct(code_tracer));
    print_str(tracing_scope.stream(), c"\n----- Bytecode before MaglevGraphBuilding -----\n".p()).shl(Some(endl_plain));
    print_brief(
        print_str(tracing_scope.stream(), c"Function: ".p()),
        Ptr::to(&mut Brief::new(compilation_info.toplevel_function().deref().base.base)),
    )
    .shl(Some(endl_plain));
    BytecodeArray::disassemble_bytecode_array(top_level_unit.bytecode().object(), tracing_scope.stream());
    print_with_os(top_level_unit.feedback().object().deref().base.base, tracing_scope.stream());
}

impl TurbolevGraphBuildingPhase {
    pub unsafe fn run(
        &self,
        data: Ptr<PipelineData>,
        temp_zone: Ptr<Zone>,
        maglev_graph: Ptr<Graph>,
    ) -> optional_2<BailoutReason> {
        let broker = data.broker();
        rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct(broker, true));
        let mut bailout = optional_2::<BailoutReason>::new();
        rt::object!(
            builder = GraphProcessor::<NodeProcessorBase>::construct(
                data,
                data.graph(),
                temp_zone,
                maglev_graph.compilation_info().toplevel_compilation_unit(),
                bailout.p()
            )
        );
        builder.process_graph(maglev_graph);
        // Copying {inlined_functions} from Maglev to Turboshaft.
        let range = maglev_graph.inlined_functions();
        for holder in rt::values(range.begin_mut(), range.end_mut()) {
            data.info().inlined_functions().push_back_copy_3(holder.p());
        }
        if !data.node_origins().is_null() {
            // Decode and record Maglev node origins for Turboshaft operations.
            let range_2 = data.graph().all_operation_indices();
            let begin = range_2.begin();
            let end = range_2.end();
            while begin.ne(end) {
                let index = begin.deref();
                let origin = *data.graph().operation_origins().index_mut(index);
                if origin.valid() && origin.is_external_id() {
                    data.node_origins().set_node_origin_u32_with_phase_name(
                        index.id(),
                        origin.decode_external_id(),
                        data.node_origins().previous_phase_name(),
                    );
                }
                begin.inc();
            }
        }
        if bailout.has_value() && (V8_FLAGS.trace_turbo.to_value() || V8_FLAGS.trace_turbo_graph.to_value()) {
            // If we've bailed out, then we've probably left the graph in some kind of
            // invalid state. We Reset it now, so that --trace-turbo doesn't try to
            // print an invalid graph.
            data.graph().reset();
        }
        bailout
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/turbolev_graph_builder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
