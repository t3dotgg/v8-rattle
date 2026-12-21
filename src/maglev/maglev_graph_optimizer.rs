// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-optimizer.cc, src/maglev/maglev-graph-optimizer.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{eq, ne};
use crate::lib::math::{abs_f64, isnan_f64};
use crate::lib::memory::unique_ptr;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseValueNodePair, OptionalOpProperties, OptionalStorageBasePendingSplice_2, optional,
    optional_2, optional_3,
};
use crate::lib::tuple::tuple;
use crate::lib::utility::{pair, swap_mut, swap_mut_zone_vector};
use crate::src::base::discriminated_union::DiscriminatedUnionFrameType;
use crate::src::base::logging::{check, check_2, check_not_null, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::vector::vector_of_vector;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{VariableMode, is_sloppy};
use crate::src::common::operation::Operation;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::heap_refs;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::eq_object_ref;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::bits::is_power_of_two_isize;
use crate::src::copies::lib::optional::{ge_isize, le, lt_isize};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{
    AddNewControlNodeBasicBlockRef, AddNewControlNodeI32, CatchBlockDetails, MaglevCallSiteInfo, MaglevCallerDetails,
    MaglevGraphBuilder,
};
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessAssertPeeled, ProcessBranchIfFloat64IsUndefinedOrHole, ProcessGeneratorStore,
    ProcessJumpLoop_2, ProcessLoadTypedArrayLength, ProcessResult, ProcessStoreDoubleTypedArrayElement,
    ProcessStoreFixedDoubleArrayElement, ProcessStoreGlobal, ProcessStoreTaggedFieldWithWriteBarrier,
    ProcessThrowIfNotSuperConstructor, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateCheckType, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength,
    AssertCondition, AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32,
    AssumeMap, AssumeType, BasicBlockRef, BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinContinuationFrameData, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructInvokeStubFrameData, ConstructWithSpread, ControlNode, ConvertHoleToUndefined,
    ConvertReceiver, CreateArrayLiteral, CreateClosure, CreateFastArrayElements, CreateFunctionContext,
    CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue,
    DebugBreak, DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame,
    EnsureWritableFastElements, ExceptionHandlerInfo, ExtendPropertiesBackingStore, FIXED_INPUT_COUNT_4,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundKind, Float64RoundToFloat32,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare,
    FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HasProperties, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation, Input,
    InputRepresentations, InputRepresentations_2, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow,
    Int32BinaryNode, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant,
    Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow,
    Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    Int32Unary, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, LoadContextSlot,
    LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, New, NewConsString, Node,
    NodeBase, NodeTMixin, NumberConversionMode, NumberToString, ObjectIsArray, Opcode, Phi, ProcessWasmArgument,
    PropertyKey, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain,
    Return, ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal,
    StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement,
    StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier,
    StringAt, StringConcat, StringEqual, StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice,
    StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf,
    TestTypeOf, TestUndetectable, Throw, ThrowFunction, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean,
    ToBooleanLogicalNot, ToName, ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, Trap, Tribool, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, UseRepresentation, VALUE_INDEX, ValueNode, ValueRepresentation, VarargsNodeTMixinCall,
    VarargsNodeTMixinCallKnownBuiltin, VirtualObject, VirtualObjectList, WeakMapPrototypeGet, from_constant_to_bool,
    is_constant_node,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_INT32_COMPARE, ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32, ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR,
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32, EnsureTypeResult, KnownMapsMerger, KnownNodeAspects,
    KnownNodeAspectsDeleter,
};
use crate::src::maglev::maglev_node_type::{NodeType, NodeTypeIsVariant, node_type, node_type_is};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_INT32_COMPARE, ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT32,
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT_PTR, ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_UINT32,
    AttachExtraInfoAndAddToGraph, BasicBlockPosition, CallArguments, MAX_BOUND_FUNCTION_DEPTH,
    MaglevReducerLazyDeoptFrameScope, MaglevReducerMaglevGraphOptimizer, MaybeReduceResult, PendingSplice,
    ReduceResult, SubgraphBase, SubgraphBaseLabel, UseReprHintRecording, get_value_or_abort_2,
};
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger};
use crate::src::numbers::conversions::{double_to_int32, fast_i2_d, is_smi_double};
use crate::src::objects::elements_kind::is_rab_gsab_typed_array_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::MAX_LENGTH;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizer {
    pub reducer: MaglevReducerMaglevGraphOptimizer,
    pub kna_processor: Ptr<RecomputeKnownNodeAspectsProcessor>,
    pub ranges: Ptr<NodeRanges>,
    pub loop_depth: i32,
    /// Range analysis doesn't support changing/updating a range in the middle of
    /// the block, it only records entry/exit block ranges. We use a separate map
    /// for refinements done in the middle of the block.
    pub block_range_refinements: ZoneMap<Ptr<ValueNode>, Range>,
    /// Identities removed from the graph, whose forwarding use is dropped in
    /// PostProcessGraph. See visit_identity.
    pub removed_identities: ZoneVector<Ptr<Identity>>,
    pub current_node: Ptr<NodeBase>,
}

impl MaglevGraphOptimizer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.block_range_refinements.destroy();
        self.reducer.destroy();
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_transition_elements_kind_or_check_map(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_compare(
        &self,
        node: Ptr<Float64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_compare(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_add(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_add(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_already_loaded_map(
        &self,
        node: Ptr<CheckMapsWithAlreadyLoadedMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_maps_with_already_loaded_map(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int_ptr(
        &self,
        node: Ptr<UnsafeSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_tag_int_ptr(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_maybe_grow_fast_elements(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        &self,
        node: Ptr<Int32DivideWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_divide_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        &self,
        node: Ptr<BigIntBinaryOperation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_bigint_binary_operation(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_set_continuation_preserved_embedder_data(
        &self,
        node: Ptr<SetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_set_continuation_preserved_embedder_data(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_get_iterator(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_get_iterator(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        &self,
        node: Ptr<GenericLessThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_less_than_or_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_hole(
        &self,
        node: Ptr<BranchIfFloat64IsHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_float64_is_hole(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_to_boolean_true(
        &self,
        node: Ptr<BranchIfToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_to_boolean_true(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_tagged_field(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_assert_int32(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assert_int32(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, node: Ptr<AssumeMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assume_map(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_uint32_constant(
        &self,
        node: Ptr<Uint32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_uint32_constant(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_compare(
        &self,
        node: Ptr<BranchIfInt32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_int32_compare(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_unsigned_int_typed_array_element(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        &self,
        node: Ptr<Float64Ieee754Unary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_float64_ieee754_unary(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_load_global(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_global(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        &self,
        node: Ptr<GenericStrictEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_strict_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_unsigned_int_constant_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_abs_with_overflow(
        &self,
        node: Ptr<Int32AbsWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_abs_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_uint8_clamped(
        &self,
        node: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_number_or_oddball_to_uint8_clamped(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        &self,
        node: Ptr<ConstructForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_construct_forward_varargs(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_holey_float64_as_safe_int_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_js_receiver_or_null_or_undefined(
        &self,
        node: Ptr<CheckJSReceiverOrNullOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_js_receiver_or_null_or_undefined(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_dead(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_symbol(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_symbol(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_not_hole(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_not_hole(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_tagged_equal(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_tagged_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_undefined_or_hole(
        &self,
        node: Ptr<BranchIfFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_float64_is_undefined_or_hole(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_context_slot_(
        &self,
        node: Ptr<LoadContextSlot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_context_slot(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_generator_store(
        &self,
        node: Ptr<GeneratorStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_generator_store(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_change_int_ptr_to_float64(
        &self,
        node: Ptr<ChangeIntPtrToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_int_ptr_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_value_equals_int32(
        &self,
        node: Ptr<CheckValueEqualsInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_value_equals_int32(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int32(
        &self,
        node: Ptr<CheckedSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_tag_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_maps_with_migration_and_deopt(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_known_js_function(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        &self,
        node: Ptr<CheckDerivedConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_check_derived_construct_result(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_constant_gap_move(
        &self,
        node: Ptr<ConstantGapMove>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_constant_gap_move(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_throw_reference_error_if_tdz_hole(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_untag(
        &self,
        node: Ptr<UnsafeSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_untag(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_int32(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_int32(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_holey_float64(
        &self,
        node: Ptr<ChangeUint32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_uint32_to_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        &self,
        node: Ptr<HandleNoHeapWritesInterrupt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_handle_no_heap_writes_interrupt(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_to_float64(
        &self,
        node: Ptr<UnsafeNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_number_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_double_constant_typed_array_element(
        &self,
        node: Ptr<LoadDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_double_constant_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_int_typed_array_element(
        &self,
        node: Ptr<StoreIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_int_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_trap(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_trap(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_smi(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_closure(
        &self,
        node: Ptr<CreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_closure(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        &self,
        node: Ptr<ObjectIsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_object_is_array(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        &self,
        node: Ptr<AllocationBlock>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_allocation_block(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_float64_to_smi_sized_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_to_object(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_to_object(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_sqrt(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_sqrt(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        &self,
        node: Ptr<CheckValueEqualsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_value_equals_string(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_deopt(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_deopt(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_dynamic_value(
        &self,
        node: Ptr<CheckDynamicValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_dynamic_value(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_for_in_next(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_for_in_next(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        &self,
        node: Ptr<GenericGreaterThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_greater_than_or_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_heap_object(
        &self,
        node: Ptr<CheckHeapObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_heap_object(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        &self,
        node: Ptr<CheckHomomorphicMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_homomorphic_map(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        &self,
        node: Ptr<CreateFunctionContext>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_function_context(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        &self,
        node: Ptr<Float64ToSilencedFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_to_silenced_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_root_constant(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_root_constant(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_dead_value(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_dead_value(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_add_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_add(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_add(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_holey_double_array_element(
        &self,
        node: Ptr<StoreFixedHoleyDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_store_fixed_holey_double_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_fast_array_elements(
        &self,
        node: Ptr<CreateFastArrayElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_fast_array_elements(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_bigint_negate(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_bigint_negate(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_builtin_string_prototype_char_code_or_code_point_at(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_int32(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_undetectable(
        &self,
        node: Ptr<BranchIfUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_undetectable(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        &self,
        node: Ptr<CallWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_call_with_spread(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        &self,
        node: Ptr<GetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_get_keyed_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_uint32_is_smi(
        &self,
        node: Ptr<CheckUint32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_uint32_is_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        &self,
        node: Ptr<GenericShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_shift_right_logical(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_add(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_add(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        &self,
        node: Ptr<LoadEnumCacheLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_enum_cache_length(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_multiply_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_phi(node, state);
        let result = self.visit_phi(node, state);
        self.post_process_node_phi(node);
        result
    }

    #[inline]
    pub unsafe fn process_returned_value(
        &self,
        node: Ptr<ReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.p(), state);
        let result = self.visit_returned_value(node, state);
        self.post_process_node(node.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_substring(
        &self,
        node: Ptr<StringSubstring>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_substring(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        &self,
        node: Ptr<ExtendPropertiesBackingStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_extend_properties_backing_store(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_typed_array_bounds(
        &self,
        node: Ptr<CheckTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_typed_array_bounds(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_bitwise_and(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        &self,
        node: Ptr<LoadNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_named_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_boolean(
        &self,
        node: Ptr<Float64ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_to_boolean(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_subtract(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(
        &self,
        node: Ptr<UpdateJSArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_update_js_array_length(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        &self,
        node: Ptr<ConvertReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_convert_receiver(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_holey_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        &self,
        node: Ptr<Int32Decrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_decrement(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_migrate_map_if_needed(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_signed_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_signed_int_constant_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        &self,
        node: Ptr<HoleyFloat64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_holey_float64_to_tagged(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_change_int32_to_holey_float64(
        &self,
        node: Ptr<ChangeInt32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_int32_to_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        &self,
        node: Ptr<GenericShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_shift_right(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_string(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_string(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_concat(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_concat(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_double_typed_array_element(
        &self,
        node: Ptr<StoreDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_double_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        &self,
        node: Ptr<GenericLessThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_less_than(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        &self,
        node: Ptr<TruncateFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        &self,
        node: Ptr<GenericBitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_bitwise_or(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        &self,
        node: Ptr<ConvertHoleToUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_convert_hole_to_undefined(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        &self,
        node: Ptr<BuiltinStringFromCharCode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_builtin_string_from_char_code(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_throw(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        &self,
        node: Ptr<MajorGCForCompilerTesting>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_major_gc_for_compiler_testing(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        &self,
        node: Ptr<CheckedSmiDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_decrement(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_switch(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.p(), state);
        let result = self.visit_switch(node, state);
        self.post_process_node_control_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        &self,
        node: Ptr<SetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_set_keyed_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_get_second_returned_value(
        &self,
        node: Ptr<GetSecondReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_get_second_returned_value(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_register_input(
        &self,
        node: Ptr<RegisterInput>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_register_input(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        &self,
        node: Ptr<CreateShallowArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_shallow_array_literal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        &self,
        node: Ptr<GenericGreaterThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_greater_than(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_rest_length(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_rest_length(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_cons_string_map(
        &self,
        node: Ptr<ConsStringMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_cons_string_map(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_constant(
        &self,
        node: Ptr<Float64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        &self,
        node: Ptr<DefineKeyedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_define_keyed_own_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_retain(&self, node: Ptr<Retain>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_retain(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_construct(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_construct(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_maps(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_arguments_length(
        &self,
        node: Ptr<ArgumentsLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_arguments_length(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_known_builtin(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_test_undetectable(
        &self,
        node: Ptr<TestUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_test_undetectable(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        &self,
        node: Ptr<Int32ModulusWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_modulus_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_count_leading_zeros(
        &self,
        node: Ptr<Float64CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_count_leading_zeros(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        &self,
        node: Ptr<GenericBitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_bitwise_and(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_to_float64(
        &self,
        node: Ptr<CheckedNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_number_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unwrap_string_wrapper(
        &self,
        node: Ptr<UnwrapStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unwrap_string_wrapper(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        &self,
        node: Ptr<AssertRangeInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assert_range_int32(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        &self,
        node: Ptr<CheckInt32Condition>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_int32_condition(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        &self,
        node: Ptr<Float64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_to_tagged(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_holey_float64(
        &self,
        node: Ptr<UnsafeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_float64_to_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        &self,
        node: Ptr<GenericDivide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_divide(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        &self,
        node: Ptr<IntPtrToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int_ptr_to_number(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_checked_number_as_safe_int_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_initial_value(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_initial_value(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_string_at(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_at(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_map(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_float64(
        &self,
        node: Ptr<ChangeUint32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_uint32_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_typed_array_bounds(
        &self,
        node: Ptr<BranchIfTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_typed_array_bounds(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_count_leading_zeros(
        &self,
        node: Ptr<Int32CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_count_leading_zeros(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        &self,
        node: Ptr<Uint32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_uint32_to_number(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_bitwise_or(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_int_ptr_is_smi(
        &self,
        node: Ptr<CheckIntPtrIsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_int_ptr_is_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        &self,
        node: Ptr<CallKnownApiFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_call_known_api_function(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_context_slot_with_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_is_undefined_or_hole(
        &self,
        node: Ptr<HoleyFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_holey_float64_is_undefined_or_hole(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        &self,
        node: Ptr<GenericIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_increment(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assert_peeled(&self, node: Ptr<AssertPeeled>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assert_peeled(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_checked_number_or_oddball_to_holey_float64(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_heap_constant(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_heap_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        &self,
        node: Ptr<Int32ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_to_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        &self,
        node: Ptr<StoreFloat64ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_float64_context_cell(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        &self,
        node: Ptr<DefineNamedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_define_named_own_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        &self,
        node: Ptr<GenericBitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_bitwise_not(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        &self,
        node: Ptr<LoadDictionaryField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_dictionary_field(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_abort(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_abort(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        &self,
        node: Ptr<WeakMapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_weak_map_prototype_get(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_checked_number_or_oddball_to_float64(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_holey_float64(
        &self,
        node: Ptr<CheckedSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_tag_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_uint32_to_uint8_clamped(
        &self,
        node: Ptr<Uint32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_uint32_to_uint8_clamped(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        &self,
        node: Ptr<CheckInstanceType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_instance_type(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_slice(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_slice(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_float64(
        &self,
        node: Ptr<CheckedSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_tag_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_shift_left(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_float64(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_holey_float64_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_constant(
        &self,
        node: Ptr<IntPtrConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int_ptr_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        &self,
        node: Ptr<Int32Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_subtract(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_unsafe_number_or_oddball_to_float64(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_uint32(
        &self,
        node: Ptr<CheckedIntPtrToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_int_ptr_to_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_internalized_string(
        &self,
        node: Ptr<CheckedInternalizedString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_internalized_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_value(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_value(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        &self,
        node: Ptr<Int32NegateWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_negate_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        &self,
        node: Ptr<CheckedUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_uint32_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_store_fixed_double_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        &self,
        node: Ptr<StringLocaleCompareIntl>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_locale_compare_intl(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_holey_fixed_double_array_element(
        &self,
        node: Ptr<LoadHoleyFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_holey_fixed_double_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_fixed_double_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_construct_result(
        &self,
        node: Ptr<CheckConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_check_construct_result(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        &self,
        node: Ptr<FunctionEntryStackCheck>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_function_entry_stack_check(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_sized_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_delete_property(
        &self,
        node: Ptr<DeleteProperty>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_delete_property(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_bitwise_xor(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        &self,
        node: Ptr<Int32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_to_number(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_shift_right(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_change_float64_to_holey_float64(
        &self,
        node: Ptr<ChangeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_float64_to_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_float64_as_safe_int_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assume_type(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.p(), state);
        let result = self.visit_assume_type(node, state);
        self.post_process_node(node.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_runtime(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_runtime(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_to_string(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_to_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_typed_array_valid(
        &self,
        node: Ptr<CheckTypedArrayValid>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_typed_array_valid(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_turbofan_static_assert(
        &self,
        node: Ptr<TurbofanStaticAssert>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_turbofan_static_assert(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_float64_is_smi(
        &self,
        node: Ptr<CheckFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_float64_is_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_speculate_safe_add(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        &self,
        node: Ptr<UnsafeFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_to_boolean_logical_not(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        &self,
        node: Ptr<CreateObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_object_literal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_not_hole_or_undefined(
        &self,
        node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_holey_float64_not_hole_or_undefined(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_fixed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_smi(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_smi(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_uint8_clamped(
        &self,
        node: Ptr<Int32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_to_uint8_clamped(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        &self,
        node: Ptr<CheckCacheIndicesNotCleared>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_cache_indices_not_cleared(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_equal(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_holey_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_holey_float64_to_boolean_true(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        &self,
        node: Ptr<CheckedInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_int32_to_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        &self,
        node: Ptr<GetTemplateObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_get_template_object(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_uint32(
        &self,
        node: Ptr<UnsafeSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_tag_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_to_int32(
        &self,
        node: Ptr<CheckedNumberToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_number_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_trusted_pointer_field_with_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        &self,
        node: Ptr<GenericMultiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_multiply(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_tagged_count_leading_zeros(
        &self,
        node: Ptr<TaggedCountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_tagged_count_leading_zeros(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        &self,
        node: Ptr<GenericBitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_bitwise_xor(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        &self,
        node: Ptr<GenericShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_shift_left(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        &self,
        node: Ptr<ArgumentsElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_arguments_elements(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_float64_to_boolean_true(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int_ptr(
        &self,
        node: Ptr<CheckedSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_tag_int_ptr(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        &self,
        node: Ptr<SetPrototypeHas>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_set_prototype_has(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_float64(
        &self,
        node: Ptr<UnsafeSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_tag_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        &self,
        node: Ptr<LoadNamedFromSuperGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_named_from_super_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_transition_elements_kind(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_ensure_writable_fast_elements(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_gap_move(&self, node: Ptr<GapMove>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_gap_move(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_smi_context_cell(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_int32(
        &self,
        node: Ptr<CheckedIntPtrToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_int_ptr_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_not_undefined(
        &self,
        node: Ptr<CheckNotUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_not_undefined(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_to_boolean_true(
        &self,
        node: Ptr<BranchIfInt32ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_int32_to_boolean_true(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        &self,
        node: Ptr<FastCreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_fast_create_closure(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        &self,
        node: Ptr<Int32Increment>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_increment(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_test_type_of(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_test_type_of(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_jump_loop(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_unsafe_number_as_safe_int_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_self(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_self(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        &self,
        node: Ptr<AllocateElementsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_allocate_elements_array(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_construct_with_spread(
        &self,
        node: Ptr<ConstructWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_construct_with_spread(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_subtract_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_int32(
        &self,
        node: Ptr<CheckedFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_double_typed_array_element(
        &self,
        node: Ptr<LoadDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_double_typed_array_element(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_debug_break(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_debug_break(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_holey_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        &self,
        node: Ptr<TruncateUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_truncate_uint32_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_unsafe_number_or_oddball_to_holey_float64(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_store_int32_data_view_element(
        &self,
        node: Ptr<StoreInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_int32_data_view_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_tagged_not_equal(
        &self,
        node: Ptr<TaggedNotEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_tagged_not_equal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_smi_constant(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_smi_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply_overflown_bits(
        &self,
        node: Ptr<Int32MultiplyOverflownBits>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_multiply_overflown_bits(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_for_in_prepare(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_data_view_data_pointer(
        &self,
        node: Ptr<LoadDataViewDataPointer>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_data_view_data_pointer(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_negate(
        &self,
        node: Ptr<Float64Negate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_negate(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_abs(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_abs(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_round_to_float32(
        &self,
        node: Ptr<Float64RoundToFloat32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_round_to_float32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_float64_same_value(
        &self,
        node: Ptr<CheckFloat64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_float64_same_value(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_uint32_data_view_element(
        &self,
        node: Ptr<LoadUint32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_uint32_data_view_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        &self,
        node: Ptr<Float64ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_to_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        &self,
        node: Ptr<HasInPrototypeChain>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_has_in_prototype_chain(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        &self,
        node: Ptr<Int32DecrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_decrement_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        &self,
        node: Ptr<CallForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_forward_varargs(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_float64(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        &self,
        node: Ptr<ThrowSuperNotCalledIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_throw_super_not_called_if_tdz_hole(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_trusted_constant(
        &self,
        node: Ptr<TrustedConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_trusted_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        &self,
        node: Ptr<CheckpointedJump>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checkpointed_jump(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        &self,
        node: Ptr<Int32IncrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_increment_with_overflow(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_multiply(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_int_constant_typed_array_element(
        &self,
        node: Ptr<StoreIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_int_constant_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_logical_not(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_logical_not(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        &self,
        node: Ptr<ToNumberOrNumeric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_to_number_or_numeric(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_context_slot_no_cells(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_call_builtin(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_jump(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_holey_float64_to_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_string_or_oddball(
        &self,
        node: Ptr<CheckStringOrOddball>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_string_or_oddball(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        &self,
        node: Ptr<VirtualObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<Ptr<NodeBase>>::new(self.current_node.p(), node.cast()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_virtual_object(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_tagged_field_with_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_compare(
        &self,
        node: Ptr<BranchIfFloat64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_float64_compare(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_to_name(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_to_name(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        &self,
        node: Ptr<BigIntCompare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_bigint_compare(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_double_constant_typed_array_element(
        &self,
        node: Ptr<StoreDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_double_constant_typed_array_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_is_smi(
        &self,
        node: Ptr<CheckHoleyFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_holey_float64_is_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_reduce_interrupt_budget_for_loop(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        &self,
        node: Ptr<CreateArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_array_literal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_process_wasm_argument(
        &self,
        node: Ptr<ProcessWasmArgument>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_process_wasm_argument(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_constant(
        &self,
        node: Ptr<HoleyFloat64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_holey_float64_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_bitwise_and_non_zero(
        &self,
        node: Ptr<BranchIfInt32BitwiseAndNonZero>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_int32_bitwise_and_non_zero(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_double_data_view_element(
        &self,
        node: Ptr<LoadDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_double_data_view_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_string_or_string_wrapper(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_data_view_byte_length(
        &self,
        node: Ptr<LoadDataViewByteLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_data_view_byte_length(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assert_escape_analysis_elided(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        &self,
        node: Ptr<Float64Divide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_divide(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        &self,
        node: Ptr<Float64Ieee754Binary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_float64_ieee754_binary(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_check_detectable_callable(
        &self,
        node: Ptr<CheckDetectableCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_detectable_callable(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        &self,
        node: Ptr<AssertRangeFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_assert_range_float64(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        &self,
        node: Ptr<GenericSubtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_subtract(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_uint8_clamped(
        &self,
        node: Ptr<Float64ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_to_uint8_clamped(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_holey_float64(
        &self,
        node: Ptr<UnsafeSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_tag_holey_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_tagged_field_by_field_index(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        &self,
        node: Ptr<StringIndexOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_index_of(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        &self,
        node: Ptr<TestInstanceOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_test_instance_of(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_uint32(
        &self,
        node: Ptr<CheckedSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_tag_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        &self,
        node: Ptr<CheckedSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_untag(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        &self,
        node: Ptr<ThrowIfNotSuperConstructor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_throw_if_not_super_constructor(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        &self,
        node: Ptr<CreateShallowObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_shallow_object_literal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int_ptr_to_boolean_true(
        &self,
        node: Ptr<BranchIfIntPtrToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_int_ptr_to_boolean_true(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        &self,
        node: Ptr<GenericModulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_modulus(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        &self,
        node: Ptr<InlinedAllocation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_inlined_allocation(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_modulus(
        &self,
        node: Ptr<Float64Modulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_modulus(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_round(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_float64_round(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_tagged_field_no_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_max(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_max(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_equal(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_string_equal(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        &self,
        node: Ptr<Float64Exponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_float64_exponentiate(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int32(
        &self,
        node: Ptr<UnsafeSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_smi_tag_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_same_value(
        &self,
        node: Ptr<Float64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_same_value(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_boolean(
        &self,
        node: Ptr<Int32ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_to_boolean(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        &self,
        node: Ptr<GeneratorRestoreRegister>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_generator_restore_register(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        &self,
        node: Ptr<StoreInt32ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_int32_context_cell(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        &self,
        node: Ptr<NumberToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_number_to_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_js_data_view_bounds(
        &self,
        node: Ptr<CheckJSDataViewBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_js_data_view_bounds(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_double_data_view_element(
        &self,
        node: Ptr<StoreDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_double_data_view_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_uint32(
        &self,
        node: Ptr<CheckedFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_float64_to_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_call_with_array_like(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_int32_data_view_element(
        &self,
        node: Ptr<LoadInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_load_int32_data_view_element(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_holey_float64_to_smi_sized_int32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_fixed_array_element_no_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        &self,
        node: Ptr<Int32Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_multiply(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        &self,
        node: Ptr<MapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_map_prototype_get(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_identity(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_identity(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_truncate_checked_number_or_oddball_to_int32(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_int32_constant(
        &self,
        node: Ptr<Int32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_int32_constant(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        &self,
        node: Ptr<CheckMaglevType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_maglev_type(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        &self,
        node: Ptr<GenericExponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_exponentiate(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_compare(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_compare(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_divide(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_int32_divide(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_get_continuation_preserved_embedder_data(
        &self,
        node: Ptr<GetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_get_continuation_preserved_embedder_data(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_hole(
        &self,
        node: Ptr<StoreFixedDoubleArrayHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_fixed_double_array_hole(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_float64(
        &self,
        node: Ptr<CheckedHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_holey_float64_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        &self,
        node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_throw_super_already_called_if_not_tdz_hole(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_undefined_or_null(
        &self,
        node: Ptr<BranchIfUndefinedOrNull>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_undefined_or_null(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        &self,
        node: Ptr<CheckInt32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_int32_is_smi(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        &self,
        node: Ptr<CheckedObjectToIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_object_to_index(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_to_boolean(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_to_boolean(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        &self,
        node: Ptr<CheckedSmiIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_smi_increment(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_maps_with_migration(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_reference_equal(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_float64(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_new_cons_string(
        &self,
        node: Ptr<NewConsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_new_cons_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_truncate_unsafe_number_or_oddball_to_int32(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_return(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_return(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_root_constant(
        &self,
        node: Ptr<BranchIfRootConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_root_constant(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(
        &self,
        node: Ptr<FulfillPromise>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_fulfill_promise(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_check_number(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_check_number(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_global(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_store_global(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_js_receiver(
        &self,
        node: Ptr<BranchIfJSReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_js_receiver(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_change_int32_to_float64(
        &self,
        node: Ptr<ChangeInt32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_change_int32_to_float64(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_map_prototype_get_int32_key(
        &self,
        node: Ptr<MapPrototypeGetInt32Key>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_map_prototype_get_int32_key(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        &self,
        node: Ptr<GenericNegate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_negate(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        &self,
        node: Ptr<SetNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_set_named_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        &self,
        node: Ptr<UnsafeInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_unsafe_int32_to_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_shift_right_logical(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        &self,
        node: Ptr<GenericDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_generic_decrement(node, state);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_smi_to_string(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_smi_to_string(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        &self,
        node: Ptr<ReduceInterruptBudgetForReturn>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_reduce_interrupt_budget_for_return(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        &self,
        node: Ptr<StoreInArrayLiteralGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_store_in_array_literal_generic(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_string_length(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_string_length(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        &self,
        node: Ptr<ThrowIfNotCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_throw_if_not_callable(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_signed_int_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_signed_int_typed_array_element(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        &self,
        node: Ptr<CreateRegExpLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_create_regexp_literal(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_boolean(
        &self,
        node: Ptr<IntPtrToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int_ptr_to_boolean(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_set_pending_message(
        &self,
        node: Ptr<SetPendingMessage>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_set_pending_message(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        &self,
        node: Ptr<TransitionAndStoreArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_transition_and_store_array_element(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_min(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_float64_min(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.p(), state);
        let result = self.visit_store_fixed_array_element_with_write_barrier(node, state);
        self.post_process_node(node.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        &self,
        node: Ptr<LoadTypedArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.cast(), state);
        let result = self.visit_load_typed_array_length(node, state);
        self.post_process_node(node.cast());
        result
    }

    #[inline]
    pub unsafe fn process_tagged_index_constant(
        &self,
        node: Ptr<TaggedIndexConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_tagged_index_constant(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_not(
        &self,
        node: Ptr<Int32BitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_int32_bitwise_not(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node_control_node(node.base.base.base.base.base.base.p(), state);
        let result = self.visit_branch_if_uint32_compare(node, state);
        self.post_process_node_control_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_uint32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.p()));
        self.unwrap_inputs();
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.visit_checked_holey_float64_to_uint32(node, state);
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn is_tracing(&self) -> bool {
        V8_FLAGS.trace_maglev_graph_optimizer.to_value() && self.reducer.graph().compilation_info().is_tracing_enabled()
    }

    #[inline]
    pub unsafe fn known_node_aspects(&self) -> Ptr<KnownNodeAspects> { self.kna_processor.known_node_aspects() }

    #[inline]
    pub unsafe fn take_known_node_aspects(&self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        self.kna_processor.take_known_node_aspects()
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        &self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(known_node_aspects.p());
        self.kna_processor.set_known_node_aspects(unique_ptr::new_move(known_node_aspects.p()));
    }

    /// get_deopt_frame_for_eager_deopt can only clone an existing eager deopt frame, so
    /// reductions of nodes that don't have one must not emit eager deopting nodes.
    #[inline]
    pub unsafe fn can_eager_deopt(&self) -> bool { self.current_node.properties().has_eager_deopt_info() }

    /// Called by the reducer for every node emitted while lowering. Such nodes
    /// (e.g. the specific call a generic call is reduced to) bypass
    /// PostProcessNode, so mirror its allocation-folding barrier here: a
    /// side-effecting node must stop folding into the current allocation block.
    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.reducer.clear_current_allocation_block();
    }

    pub unsafe fn replace_with_initializer_list_2<NodeT: Copy, const N: u16, const M: u8>(
        &self,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> ProcessResult
    where
        Int32BinaryNode<NodeT, M>: HasProperties + InputRepresentations_2,
    {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!((*self.current_node()).cast_mut::<ValueNode>(), c"current_node()->Cast<ValueNode>()");
        let current_value = (*self.current_node()).cast_mut::<ValueNode>();
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<11>(Ptr::new(rt::literal(b"Replacing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(current_value.base.base.p())))
                .shl_i8::<17>(Ptr::new(rt::literal(b" with a new node\0")));
        }
        current_value.clear_inputs();
        let new_node = current_value.overwrite_with::<NodeT, N, Int32BinaryNode<NodeT, M>>();
        let result = self.reducer.set_node_inputs_2::<_, Int32BinaryNode<NodeT, M>>(new_node, inputs);
        // DCHECK(result.is_done());
        if result.is_done_with_abort() {
            return self.deopt_and_truncate(DeoptimizeReason::Unknown);
        }
        ProcessResult::Revisit
    }

    pub unsafe fn replace_with_initializer_list<NodeT: Copy, const N: u16, T: Copy>(
        &self,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> ProcessResult
    where
        T: HasProperties + InputRepresentations,
    {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!((*self.current_node()).cast_mut::<ValueNode>(), c"current_node()->Cast<ValueNode>()");
        let current_value = (*self.current_node()).cast_mut::<ValueNode>();
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<11>(Ptr::new(rt::literal(b"Replacing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(current_value.base.base.p())))
                .shl_i8::<17>(Ptr::new(rt::literal(b" with a new node\0")));
        }
        current_value.clear_inputs();
        let new_node = current_value.overwrite_with::<NodeT, N, T>();
        let result = self.reducer.set_node_inputs::<_, T, { UseReprHintRecording::Record as i32 }>(new_node, inputs);
        // DCHECK(result.is_done());
        if result.is_done_with_abort() {
            return self.deopt_and_truncate(DeoptimizeReason::Unknown);
        }
        ProcessResult::Revisit
    }

    pub unsafe fn try_smi_tag<NodeT: Copy, const N: u16, const M: u16, const K: u16>(
        &self,
        input: Input,
    ) -> Ptr<ValueNode>
    where
        NodeT: InputRepresentations + HasProperties + New,
        MaglevReducerMaglevGraphOptimizer: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        let cst = self.reducer.try_get_int32_constant(input.node());
        if cst.has_value() && Smi::is_valid(*cst.value_mut()) {
            return self.reducer.get_smi_constant(*cst.value_mut()).base.base.base.base.p();
        }
        let range = self.get_range(input.node());
        if range.to_bool_2() {
            if range.arrow_mut_2().is_smi() {
                return MaglevReducerMaglevGraphOptimizer::add_new_node_no_input_conversion::<NodeT, N, M, 0, NodeT, K>(&self.reducer, initializer_list::of(&[input.node()])).cast();
            }
        }
        Ptr::null()
    }

    pub unsafe fn try_fold_int32_operation<const OPERATION: u8>(
        &self,
        node: Ptr<ValueNode>,
    ) -> optional_2<ProcessResult> {
        let result =
            self.reducer.try_fold_int32_binary_operation::<OPERATION>(node.input_node_mut(0), node.input_node_mut(1));
        if !result.is_done() {
            return optional_2::new();
        }
        if result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(result.is_done_with_value());
        let int32_result = self.reducer.get_int32(result.value(), false);
        if int32_result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(int32_result.is_done_with_value());
        optional_2::from_value(self.replace_with(int32_result.value()))
    }

    pub unsafe fn try_fold_int32_operation_2<const OPERATION: u8>(
        &self,
        node: Ptr<ValueNode>,
    ) -> optional_2<ProcessResult> {
        let result = self.reducer.try_fold_int32_unary_operation::<OPERATION>(node.input_node_mut(0));
        if !result.is_done() {
            return optional_2::new();
        }
        if result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(result.is_done_with_value());
        let int32_result = self.reducer.get_int32(result.value(), false);
        if int32_result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(int32_result.is_done_with_value());
        optional_2::from_value(self.replace_with(int32_result.value()))
    }

    pub unsafe fn try_fold_float64_operation<const OPERATION: u8>(
        &self,
        node: Ptr<ValueNode>,
    ) -> optional_2<ProcessResult> {
        let result = self.reducer.try_fold_float64_binary_operation_for_to_number::<OPERATION>(
            node_type::NUMBER,
            node.input_node_mut(0),
            node.input_node_mut(1),
        );
        if !result.is_done() {
            return optional_2::new();
        }
        if result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(result.is_done_with_value());
        let float64_result = self.reducer.get_float64(result.value());
        if float64_result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(float64_result.is_done_with_value());
        optional_2::from_value(self.replace_with(float64_result.value()))
    }

    pub unsafe fn replace_branch<BranchT: Copy, Args0: Copy>(
        &self,
        node: Ptr<BranchControlNode>,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<Args0>,
    ) -> ProcessResult
    where
        MaglevReducerMaglevGraphOptimizer:
            AddNewControlNodeI32<Args0, Ptr<BasicBlockRef>, BranchT, Args0, Ptr<BasicBlockRef>, Ptr<BasicBlockRef>>,
    {
        let mut if_true_ref = BasicBlockRef::new();
        let mut if_false_ref = BasicBlockRef::new();
        let _cmp = self.reducer.current_block().reset_control_node() == node.cast();
        rt::check!(_cmp, v8_fatal, c"reducer_.current_block()->reset_control_node() == node");
        check!(!<MaglevReducerMaglevGraphOptimizer as AddNewControlNodeI32<Args0, Ptr<BasicBlockRef>, BranchT, Args0, Ptr<BasicBlockRef>, Ptr<BasicBlockRef>>>::add_new_control_node(&self.reducer, inputs, args, Ptr::to(&mut if_true_ref.p()), Ptr::to(&mut if_false_ref.p())).is_done_with_abort(), c"!reducer_ .AddNewControlNode<BranchT>(inputs, std::forward<Args>(args)..., &if_true_ref, &if_false_ref) .IsDoneWithAbort()");
        if_true_ref.bind(if_true);
        if_false_ref.bind(if_false);
        node.clear_inputs();
        ProcessResult::Revisit
    }

    pub unsafe fn replace_branch_branch_control_node<BranchT: Copy>(
        &self,
        node: Ptr<BranchControlNode>,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> ProcessResult
    where
        MaglevReducerMaglevGraphOptimizer: AddNewControlNodeBasicBlockRef<BranchT, Ptr<BasicBlockRef>>,
    {
        let mut if_true_ref = BasicBlockRef::new();
        let mut if_false_ref = BasicBlockRef::new();
        let _cmp = self.reducer.current_block().reset_control_node() == node.cast();
        rt::check!(_cmp, v8_fatal, c"reducer_.current_block()->reset_control_node() == node");
        check!(!<MaglevReducerMaglevGraphOptimizer as AddNewControlNodeBasicBlockRef<BranchT, Ptr<BasicBlockRef>>>::add_new_control_node(&self.reducer, inputs, Ptr::to(&mut if_true_ref.p()), Ptr::to(&mut if_false_ref.p())).is_done_with_abort(), c"!reducer_ .AddNewControlNode<BranchT>(inputs, std::forward<Args>(args)..., &if_true_ref, &if_false_ref) .IsDoneWithAbort()");
        if_true_ref.bind(if_true);
        if_false_ref.bind(if_false);
        node.clear_inputs();
        ProcessResult::Revisit
    }

    /// Records the untagged input of a tagging conversion as the matching
    /// untagged alternative of `tagged`, so a later untagging use can reuse it.
    pub unsafe fn register_untagged_alternative<const REPRESENTATION: u8>(&self, tagged: Ptr<ValueNode>) {
        let input = tagged.input_node_mut(0);
        // DCHECK_EQ(input->value_representation(), kRepresentation);
        let alternative = self.known_node_aspects().get_or_create_info_for(self.broker(), tagged).alternative_mut();
        match ValueRepresentation::from_raw(REPRESENTATION) {
            ValueRepresentation::Int32 => {
                if alternative.int32().is_null() {
                    alternative.set_int32(input);
                }
            }
            ValueRepresentation::Float64 => {
                if alternative.float64().is_null() {
                    alternative.set_float64(input);
                }
            }
            ValueRepresentation::HoleyFloat64 => {
                if alternative.holey_float64().is_null() {
                    alternative.set_holey_float64(input);
                }
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn deopt_and_truncate(&self, reason: DeoptimizeReason) -> ProcessResult {
        let result = self.reducer.emit_unconditional_deopt(reason);
        check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn remove_check_or_deopt(&self, passed: bool, reason: DeoptimizeReason) -> ProcessResult {
        if passed { self.remove_current_node() } else { self.deopt_and_truncate(reason) }
    }

    #[inline]
    pub unsafe fn throw_and_truncate(&self, function: ThrowFunction, input: Ptr<ValueNode>) -> ProcessResult {
        let result = self.reducer.emit_throw(function, input);
        check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn abort_and_truncate(&self, reason: AbortReason) -> ProcessResult {
        let result = self.reducer.build_abort(reason);
        check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn has_pending_splice(&self) -> bool { self.reducer.has_pending_splice() }

    #[inline]
    pub unsafe fn take_pending_splice(&self, ret: Ptr<PendingSplice<Self>>) { self.reducer.take_pending_splice(ret); }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<Graph> { self.reducer.graph() }

    #[inline]
    pub unsafe fn current_node(&self) -> Ptr<NodeBase> {
        check_not_null!(self.current_node, c"(current_node_) != nullptr");
        self.current_node
    }
}

impl rt::Destroy for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevGraphOptimizer) { MaglevGraphOptimizer::destroy(&*this) }
}

rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Compare>: process(&self, node: Ptr<Float64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_compare);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericAdd>: process(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_add);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckMapsWithAlreadyLoadedMap>: process(&self, node: Ptr<CheckMapsWithAlreadyLoadedMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_already_loaded_map);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiTagIntPtr>: process(&self, node: Ptr<UnsafeSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int_ptr);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32DivideWithOverflow>: process(&self, node: Ptr<Int32DivideWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<BigIntBinaryOperation>: process(&self, node: Ptr<BigIntBinaryOperation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_binary_operation);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<SetContinuationPreservedEmbedderData>: process(&self, node: Ptr<SetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_continuation_preserved_embedder_data);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GetIterator>: process(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_iterator);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericLessThanOrEqual>: process(&self, node: Ptr<GenericLessThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than_or_equal);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfFloat64IsHole>: process(&self, node: Ptr<BranchIfFloat64IsHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_hole);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfToBooleanTrue>: process(&self, node: Ptr<BranchIfToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_to_boolean_true);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AssertInt32>: process(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_int32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<AssumeMap>: process(&self, node: Ptr<AssumeMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_map);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Uint32Constant>: process(&self, node: Ptr<Uint32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_constant);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfInt32Compare>: process(&self, node: Ptr<BranchIfInt32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_compare);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadUnsignedIntTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Ieee754Unary>: process(&self, node: Ptr<Float64Ieee754Unary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_unary);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<LoadGlobal>: process(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_global);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericStrictEqual>: process(&self, node: Ptr<GenericStrictEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_strict_equal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadUnsignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_constant_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32AbsWithOverflow>: process(&self, node: Ptr<Int32AbsWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_abs_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedNumberOrOddballToUint8Clamped>: process(&self, node: Ptr<CheckedNumberOrOddballToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ConstructForwardVarargs>: process(&self, node: Ptr<ConstructForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_forward_varargs);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateHoleyFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckJSReceiverOrNullOrUndefined>: process(&self, node: Ptr<CheckJSReceiverOrNullOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_receiver_or_null_or_undefined);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Dead>: process(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckSymbol>: process(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_symbol);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckNotHole>: process(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_hole);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TaggedEqual>: process(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_equal);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfFloat64IsUndefinedOrHole>: process(&self, node: Ptr<BranchIfFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_undefined_or_hole);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadContextSlot>: process(&self, node: Ptr<LoadContextSlot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot_);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<GeneratorStore>: process(&self, node: Ptr<GeneratorStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_store);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<ChangeIntPtrToFloat64>: process(&self, node: Ptr<ChangeIntPtrToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int_ptr_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckValueEqualsInt32>: process(&self, node: Ptr<CheckValueEqualsInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value_equals_int32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedSmiTagInt32>: process(&self, node: Ptr<CheckedSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallKnownJSFunction>: process(&self, node: Ptr<CallKnownJSFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_js_function);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<CheckDerivedConstructResult>: process(&self, node: Ptr<CheckDerivedConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_derived_construct_result);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ConstantGapMove>: process(&self, node: Ptr<ConstantGapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_constant_gap_move);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ThrowReferenceErrorIfTdzHole>: process(&self, node: Ptr<ThrowReferenceErrorIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_reference_error_if_tdz_hole);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiUntag>: process(&self, node: Ptr<UnsafeSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_untag);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadInt32>: process(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ChangeUint32ToHoleyFloat64>: process(&self, node: Ptr<ChangeUint32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_uint32_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<HandleNoHeapWritesInterrupt>: process(&self, node: Ptr<HandleNoHeapWritesInterrupt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_handle_no_heap_writes_interrupt);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeNumberToFloat64>: process(&self, node: Ptr<UnsafeNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadDoubleConstantTypedArrayElement>: process(&self, node: Ptr<LoadDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_constant_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreIntTypedArrayElement>: process(&self, node: Ptr<StoreIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Trap>: process(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trap);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckSmi>: process(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_smi);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CreateClosure>: process(&self, node: Ptr<CreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_closure);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ObjectIsArray>: process(&self, node: Ptr<ObjectIsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_object_is_array);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AllocationBlock>: process(&self, node: Ptr<AllocationBlock>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocation_block);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_smi_sized_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ToObject>: process(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_object);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Sqrt>: process(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_sqrt);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckValueEqualsString>: process(&self, node: Ptr<CheckValueEqualsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value_equals_string);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<Deopt>: process(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_deopt);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckDynamicValue>: process(&self, node: Ptr<CheckDynamicValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_dynamic_value);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ForInNext>: process(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_next);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericGreaterThanOrEqual>: process(&self, node: Ptr<GenericGreaterThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than_or_equal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckHeapObject>: process(&self, node: Ptr<CheckHeapObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_heap_object);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckHomomorphicMap>: process(&self, node: Ptr<CheckHomomorphicMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_homomorphic_map);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CreateFunctionContext>: process(&self, node: Ptr<CreateFunctionContext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_function_context);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64ToSilencedFloat64>: process(&self, node: Ptr<Float64ToSilencedFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_silenced_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<RootConstant>: process(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_root_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<DeadValue>: process(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32AddWithOverflow>: process(&self, node: Ptr<Int32AddWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Add>: process(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add);
rt::forward!(MaglevGraphOptimizer as ProcessStoreFixedDoubleArrayElement<StoreFixedHoleyDoubleArrayElement>: process(&self, node: Ptr<StoreFixedHoleyDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_holey_double_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CreateFastArrayElements>: process(&self, node: Ptr<CreateFastArrayElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_fast_array_elements);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<BigIntNegate>: process(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_negate);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<BuiltinStringPrototypeCharCodeOrCodePointAt>: process(&self, node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreInt32>: process(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfUndetectable>: process(&self, node: Ptr<BranchIfUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undetectable);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallWithSpread>: process(&self, node: Ptr<CallWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_spread);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GetKeyedGeneric>: process(&self, node: Ptr<GetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_keyed_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckUint32IsSmi>: process(&self, node: Ptr<CheckUint32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_uint32_is_smi);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericShiftRightLogical>: process(&self, node: Ptr<GenericShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right_logical);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Add>: process(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_add);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadEnumCacheLength>: process(&self, node: Ptr<LoadEnumCacheLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_enum_cache_length);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32MultiplyWithOverflow>: process(&self, node: Ptr<Int32MultiplyWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Phi>: process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ReturnedValue>: process(&self, node: Ptr<ReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_returned_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringSubstring>: process(&self, node: Ptr<StringSubstring>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_substring);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<ExtendPropertiesBackingStore>: process(&self, node: Ptr<ExtendPropertiesBackingStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_extend_properties_backing_store);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckTypedArrayBounds>: process(&self, node: Ptr<CheckTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_bounds);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32BitwiseAnd>: process(&self, node: Ptr<Int32BitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_and);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<LoadNamedGeneric>: process(&self, node: Ptr<LoadNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64ToBoolean>: process(&self, node: Ptr<Float64ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_boolean);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Subtract>: process(&self, node: Ptr<Float64Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_subtract);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<UpdateJSArrayLength>: process(&self, node: Ptr<UpdateJSArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_update_js_array_length);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ConvertReceiver>: process(&self, node: Ptr<ConvertReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_receiver);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedHoleyFloat64ToInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Decrement>: process(&self, node: Ptr<Int32Decrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadSignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_constant_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<HoleyFloat64ToTagged>: process(&self, node: Ptr<HoleyFloat64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_to_tagged);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<ChangeInt32ToHoleyFloat64>: process(&self, node: Ptr<ChangeInt32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int32_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericShiftRight>: process(&self, node: Ptr<GenericShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckString>: process(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<StringConcat>: process(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_concat);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreDoubleTypedArrayElement>: process(&self, node: Ptr<StoreDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericLessThan>: process(&self, node: Ptr<GenericLessThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateFloat64ToInt32>: process(&self, node: Ptr<TruncateFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericBitwiseOr>: process(&self, node: Ptr<GenericBitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_or);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ConvertHoleToUndefined>: process(&self, node: Ptr<ConvertHoleToUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_hole_to_undefined);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<BuiltinStringFromCharCode>: process(&self, node: Ptr<BuiltinStringFromCharCode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_from_char_code);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<MajorGCForCompilerTesting>: process(&self, node: Ptr<MajorGCForCompilerTesting>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_major_gc_for_compiler_testing);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedSmiDecrement>: process(&self, node: Ptr<CheckedSmiDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_decrement);
rt::forward!(MaglevGraphOptimizer as ProcessJumpLoop_2<Switch>: process(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_switch);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<SetKeyedGeneric>: process(&self, node: Ptr<SetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_keyed_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<GetSecondReturnedValue>: process(&self, node: Ptr<GetSecondReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_second_returned_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<RegisterInput>: process(&self, node: Ptr<RegisterInput>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_register_input);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CreateShallowArrayLiteral>: process(&self, node: Ptr<CreateShallowArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_array_literal);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericGreaterThan>: process(&self, node: Ptr<GenericGreaterThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<RestLength>: process(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_rest_length);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ConsStringMap>: process(&self, node: Ptr<ConsStringMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_cons_string_map);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Constant>: process(&self, node: Ptr<Float64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_constant);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<DefineKeyedOwnGeneric>: process(&self, node: Ptr<DefineKeyedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_keyed_own_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Retain>: process(&self, node: Ptr<Retain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_retain);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<Construct>: process(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckMaps>: process(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ArgumentsLength>: process(&self, node: Ptr<ArgumentsLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_length);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallKnownBuiltin>: process(&self, node: Ptr<CallKnownBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_builtin);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TestUndetectable>: process(&self, node: Ptr<TestUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_undetectable);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ModulusWithOverflow>: process(&self, node: Ptr<Int32ModulusWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_modulus_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64CountLeadingZeros>: process(&self, node: Ptr<Float64CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_count_leading_zeros);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericBitwiseAnd>: process(&self, node: Ptr<GenericBitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_and);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedNumberToFloat64>: process(&self, node: Ptr<CheckedNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<UnwrapStringWrapper>: process(&self, node: Ptr<UnwrapStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unwrap_string_wrapper);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AssertRangeInt32>: process(&self, node: Ptr<AssertRangeInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckInt32Condition>: process(&self, node: Ptr<CheckInt32Condition>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_condition);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64ToTagged>: process(&self, node: Ptr<Float64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_tagged);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<UnsafeFloat64ToHoleyFloat64>: process(&self, node: Ptr<UnsafeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_float64_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericDivide>: process(&self, node: Ptr<GenericDivide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_divide);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<IntPtrToNumber>: process(&self, node: Ptr<IntPtrToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_number);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateCheckedNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<InitialValue>: process(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_initial_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringAt>: process(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_at);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ChangeUint32ToFloat64>: process(&self, node: Ptr<ChangeUint32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_uint32_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfTypedArrayBounds>: process(&self, node: Ptr<BranchIfTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_typed_array_bounds);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32CountLeadingZeros>: process(&self, node: Ptr<Int32CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_count_leading_zeros);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Uint32ToNumber>: process(&self, node: Ptr<Uint32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_number);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32BitwiseOr>: process(&self, node: Ptr<Int32BitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_or);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckIntPtrIsSmi>: process(&self, node: Ptr<CheckIntPtrIsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int_ptr_is_smi);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallKnownApiFunction>: process(&self, node: Ptr<CallKnownApiFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_api_function);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreContextSlotWithWriteBarrier>: process(&self, node: Ptr<StoreContextSlotWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_context_slot_with_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<HoleyFloat64IsUndefinedOrHole>: process(&self, node: Ptr<HoleyFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_is_undefined_or_hole);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericIncrement>: process(&self, node: Ptr<GenericIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_increment);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AssertPeeled>: process(&self, node: Ptr<AssertPeeled>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_peeled);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<HeapConstant>: process(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_heap_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ToString>: process(&self, node: Ptr<Int32ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_string);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreFloat64ContextCell>: process(&self, node: Ptr<StoreFloat64ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64_context_cell);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<DefineNamedOwnGeneric>: process(&self, node: Ptr<DefineNamedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_named_own_generic);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericBitwiseNot>: process(&self, node: Ptr<GenericBitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_not);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<LoadDictionaryField>: process(&self, node: Ptr<LoadDictionaryField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_dictionary_field);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<Abort>: process(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_abort);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<WeakMapPrototypeGet>: process(&self, node: Ptr<WeakMapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_weak_map_prototype_get);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedNumberOrOddballToFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedSmiTagHoleyFloat64>: process(&self, node: Ptr<CheckedSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Uint32ToUint8Clamped>: process(&self, node: Ptr<Uint32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_uint8_clamped);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckInstanceType>: process(&self, node: Ptr<CheckInstanceType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_instance_type);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringSlice>: process(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_slice);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedSmiTagFloat64>: process(&self, node: Ptr<CheckedSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ShiftLeft>: process(&self, node: Ptr<Int32ShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_left);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeHoleyFloat64ToFloat64>: process(&self, node: Ptr<UnsafeHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_holey_float64_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<IntPtrConstant>: process(&self, node: Ptr<IntPtrConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Subtract>: process(&self, node: Ptr<Int32Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<Call>: process(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeNumberOrOddballToFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedIntPtrToUint32>: process(&self, node: Ptr<CheckedIntPtrToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedInternalizedString>: process(&self, node: Ptr<CheckedInternalizedString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_internalized_string);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckValue>: process(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32NegateWithOverflow>: process(&self, node: Ptr<Int32NegateWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_negate_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedUint32ToInt32>: process(&self, node: Ptr<CheckedUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_uint32_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreFixedDoubleArrayElement<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<StringLocaleCompareIntl>: process(&self, node: Ptr<StringLocaleCompareIntl>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_locale_compare_intl);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadHoleyFixedDoubleArrayElement>: process(&self, node: Ptr<LoadHoleyFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_holey_fixed_double_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_double_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckConstructResult>: process(&self, node: Ptr<CheckConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_construct_result);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<FunctionEntryStackCheck>: process(&self, node: Ptr<FunctionEntryStackCheck>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_function_entry_stack_check);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedSmiSizedInt32>: process(&self, node: Ptr<CheckedSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_sized_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<DeleteProperty>: process(&self, node: Ptr<DeleteProperty>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_delete_property);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32BitwiseXor>: process(&self, node: Ptr<Int32BitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_xor);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ToNumber>: process(&self, node: Ptr<Int32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_number);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ShiftRight>: process(&self, node: Ptr<Int32ShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ChangeFloat64ToHoleyFloat64>: process(&self, node: Ptr<ChangeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_float64_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_float64_as_safe_int_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<AssumeType>: process(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_type);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallRuntime>: process(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_runtime);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ToString>: process(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_string);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckTypedArrayValid>: process(&self, node: Ptr<CheckTypedArrayValid>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_valid);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TurbofanStaticAssert>: process(&self, node: Ptr<TurbofanStaticAssert>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_turbofan_static_assert);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckFloat64IsSmi>: process(&self, node: Ptr<CheckFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_float64_is_smi);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64SpeculateSafeAdd>: process(&self, node: Ptr<Float64SpeculateSafeAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_speculate_safe_add);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeFloat64ToInt32>: process(&self, node: Ptr<UnsafeFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ToBooleanLogicalNot>: process(&self, node: Ptr<ToBooleanLogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean_logical_not);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CreateObjectLiteral>: process(&self, node: Ptr<CreateObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_object_literal);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckHoleyFloat64NotHoleOrUndefined>: process(&self, node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_holey_float64_not_hole_or_undefined);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfSmi>: process(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_smi);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ToUint8Clamped>: process(&self, node: Ptr<Int32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_uint8_clamped);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckCacheIndicesNotCleared>: process(&self, node: Ptr<CheckCacheIndicesNotCleared>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_cache_indices_not_cleared);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericEqual>: process(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_equal);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfHoleyFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_holey_float64_to_boolean_true);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedInt32ToUint32>: process(&self, node: Ptr<CheckedInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int32_to_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GetTemplateObject>: process(&self, node: Ptr<GetTemplateObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_template_object);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiTagUint32>: process(&self, node: Ptr<UnsafeSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedNumberToInt32>: process(&self, node: Ptr<CheckedNumberToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreTrustedPointerFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_trusted_pointer_field_with_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericMultiply>: process(&self, node: Ptr<GenericMultiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_multiply);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TaggedCountLeadingZeros>: process(&self, node: Ptr<TaggedCountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_count_leading_zeros);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericBitwiseXor>: process(&self, node: Ptr<GenericBitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_xor);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericShiftLeft>: process(&self, node: Ptr<GenericShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_left);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ArgumentsElements>: process(&self, node: Ptr<ArgumentsElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_elements);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_to_boolean_true);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedSmiTagIntPtr>: process(&self, node: Ptr<CheckedSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int_ptr);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<SetPrototypeHas>: process(&self, node: Ptr<SetPrototypeHas>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_prototype_has);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiTagFloat64>: process(&self, node: Ptr<UnsafeSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_float64);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<LoadNamedFromSuperGeneric>: process(&self, node: Ptr<LoadNamedFromSuperGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_from_super_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<GapMove>: process(&self, node: Ptr<GapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_gap_move);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreSmiContextCell>: process(&self, node: Ptr<StoreSmiContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_smi_context_cell);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedIntPtrToInt32>: process(&self, node: Ptr<CheckedIntPtrToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckNotUndefined>: process(&self, node: Ptr<CheckNotUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_undefined);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfInt32ToBooleanTrue>: process(&self, node: Ptr<BranchIfInt32ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_to_boolean_true);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<FastCreateClosure>: process(&self, node: Ptr<FastCreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fast_create_closure);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Increment>: process(&self, node: Ptr<Int32Increment>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TestTypeOf>: process(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_type_of);
rt::forward!(MaglevGraphOptimizer as ProcessJumpLoop_2<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump_loop);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateUnsafeNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallSelf>: process(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_self);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AllocateElementsArray>: process(&self, node: Ptr<AllocateElementsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocate_elements_array);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ConstructWithSpread>: process(&self, node: Ptr<ConstructWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_with_spread);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32SubtractWithOverflow>: process(&self, node: Ptr<Int32SubtractWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedFloat64ToInt32>: process(&self, node: Ptr<CheckedFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadDoubleTypedArrayElement>: process(&self, node: Ptr<LoadDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<DebugBreak>: process(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_debug_break);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateHoleyFloat64ToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_holey_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TruncateUint32ToInt32>: process(&self, node: Ptr<TruncateUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_uint32_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<UnsafeNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreInt32DataViewElement>: process(&self, node: Ptr<StoreInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_data_view_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TaggedNotEqual>: process(&self, node: Ptr<TaggedNotEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_not_equal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<SmiConstant>: process(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32MultiplyOverflownBits>: process(&self, node: Ptr<Int32MultiplyOverflownBits>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_overflown_bits);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ForInPrepare>: process(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_prepare);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadDataViewDataPointer>: process(&self, node: Ptr<LoadDataViewDataPointer>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_data_pointer);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Negate>: process(&self, node: Ptr<Float64Negate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_negate);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Abs>: process(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_abs);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64RoundToFloat32>: process(&self, node: Ptr<Float64RoundToFloat32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round_to_float32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckFloat64SameValue>: process(&self, node: Ptr<CheckFloat64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_float64_same_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadUint32DataViewElement>: process(&self, node: Ptr<LoadUint32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_uint32_data_view_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64ToString>: process(&self, node: Ptr<Float64ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_string);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<HasInPrototypeChain>: process(&self, node: Ptr<HasInPrototypeChain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_has_in_prototype_chain);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32DecrementWithOverflow>: process(&self, node: Ptr<Int32DecrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallForwardVarargs>: process(&self, node: Ptr<CallForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_forward_varargs);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ThrowSuperNotCalledIfTdzHole>: process(&self, node: Ptr<ThrowSuperNotCalledIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_not_called_if_tdz_hole);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TrustedConstant>: process(&self, node: Ptr<TrustedConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trusted_constant);
rt::forward!(MaglevGraphOptimizer as ProcessJumpLoop_2<CheckpointedJump>: process(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checkpointed_jump);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32IncrementWithOverflow>: process(&self, node: Ptr<Int32IncrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment_with_overflow);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Multiply>: process(&self, node: Ptr<Float64Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_multiply);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreIntConstantTypedArrayElement>: process(&self, node: Ptr<StoreIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_constant_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LogicalNot>: process(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_logical_not);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ToNumberOrNumeric>: process(&self, node: Ptr<ToNumberOrNumeric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_number_or_numeric);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadContextSlotNoCells>: process(&self, node: Ptr<LoadContextSlotNoCells>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot_no_cells);
rt::forward!(MaglevGraphOptimizer as ProcessJumpLoop_2<Jump>: process(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeHoleyFloat64ToInt32>: process(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_holey_float64_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckStringOrOddball>: process(&self, node: Ptr<CheckStringOrOddball>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_oddball);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<VirtualObject>: process(&self, node: Ptr<VirtualObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_virtual_object);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreTaggedFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_with_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfFloat64Compare>: process(&self, node: Ptr<BranchIfFloat64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_compare);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<ToName>: process(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_name);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<BigIntCompare>: process(&self, node: Ptr<BigIntCompare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_compare);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreDoubleConstantTypedArrayElement>: process(&self, node: Ptr<StoreDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_constant_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckHoleyFloat64IsSmi>: process(&self, node: Ptr<CheckHoleyFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_holey_float64_is_smi);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ReduceInterruptBudgetForLoop>: process(&self, node: Ptr<ReduceInterruptBudgetForLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_loop);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CreateArrayLiteral>: process(&self, node: Ptr<CreateArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_array_literal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ProcessWasmArgument>: process(&self, node: Ptr<ProcessWasmArgument>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_process_wasm_argument);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<HoleyFloat64Constant>: process(&self, node: Ptr<HoleyFloat64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_constant);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfInt32BitwiseAndNonZero>: process(&self, node: Ptr<BranchIfInt32BitwiseAndNonZero>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_bitwise_and_non_zero);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadDoubleDataViewElement>: process(&self, node: Ptr<LoadDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_data_view_element);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckStringOrStringWrapper>: process(&self, node: Ptr<CheckStringOrStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_string_wrapper);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadDataViewByteLength>: process(&self, node: Ptr<LoadDataViewByteLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_byte_length);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AssertEscapeAnalysisElided>: process(&self, node: Ptr<AssertEscapeAnalysisElided>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_escape_analysis_elided);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Divide>: process(&self, node: Ptr<Float64Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_divide);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Ieee754Binary>: process(&self, node: Ptr<Float64Ieee754Binary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_binary);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckDetectableCallable>: process(&self, node: Ptr<CheckDetectableCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_detectable_callable);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<AssertRangeFloat64>: process(&self, node: Ptr<AssertRangeFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_float64);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericSubtract>: process(&self, node: Ptr<GenericSubtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_subtract);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64ToUint8Clamped>: process(&self, node: Ptr<Float64ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_uint8_clamped);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiTagHoleyFloat64>: process(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_holey_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadTaggedFieldByFieldIndex>: process(&self, node: Ptr<LoadTaggedFieldByFieldIndex>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field_by_field_index);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringIndexOf>: process(&self, node: Ptr<StringIndexOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_index_of);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<TestInstanceOf>: process(&self, node: Ptr<TestInstanceOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_instance_of);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedSmiTagUint32>: process(&self, node: Ptr<CheckedSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedSmiUntag>: process(&self, node: Ptr<CheckedSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_untag);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ThrowIfNotSuperConstructor>: process(&self, node: Ptr<ThrowIfNotSuperConstructor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_super_constructor);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CreateShallowObjectLiteral>: process(&self, node: Ptr<CreateShallowObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_object_literal);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfIntPtrToBooleanTrue>: process(&self, node: Ptr<BranchIfIntPtrToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int_ptr_to_boolean_true);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericModulus>: process(&self, node: Ptr<GenericModulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_modulus);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<InlinedAllocation>: process(&self, node: Ptr<InlinedAllocation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_inlined_allocation);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Modulus>: process(&self, node: Ptr<Float64Modulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_modulus);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Round>: process(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreTaggedFieldNoWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_no_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Max>: process(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_max);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringEqual>: process(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_equal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Exponentiate>: process(&self, node: Ptr<Float64Exponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_exponentiate);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<UnsafeSmiTagInt32>: process(&self, node: Ptr<UnsafeSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64SameValue>: process(&self, node: Ptr<Float64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_same_value);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ToBoolean>: process(&self, node: Ptr<Int32ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_boolean);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<GeneratorRestoreRegister>: process(&self, node: Ptr<GeneratorRestoreRegister>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_restore_register);
rt::forward!(MaglevGraphOptimizer as ProcessStoreTaggedFieldWithWriteBarrier<StoreInt32ContextCell>: process(&self, node: Ptr<StoreInt32ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_context_cell);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<NumberToString>: process(&self, node: Ptr<NumberToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_number_to_string);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckJSDataViewBounds>: process(&self, node: Ptr<CheckJSDataViewBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_data_view_bounds);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreDoubleDataViewElement>: process(&self, node: Ptr<StoreDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_data_view_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedFloat64ToUint32>: process(&self, node: Ptr<CheckedFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<CallWithArrayLike>: process(&self, node: Ptr<CallWithArrayLike>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_array_like);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadInt32DataViewElement>: process(&self, node: Ptr<LoadInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32_data_view_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedHoleyFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_smi_sized_int32);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Multiply>: process(&self, node: Ptr<Int32Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<MapPrototypeGet>: process(&self, node: Ptr<MapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Identity>: process(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_identity);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<TruncateCheckedNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateCheckedNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_or_oddball_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Constant>: process(&self, node: Ptr<Int32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckMaglevType>: process(&self, node: Ptr<CheckMaglevType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maglev_type);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericExponentiate>: process(&self, node: Ptr<GenericExponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_exponentiate);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Compare>: process(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_compare);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32Divide>: process(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<GetContinuationPreservedEmbedderData>: process(&self, node: Ptr<GetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_continuation_preserved_embedder_data);
rt::forward!(MaglevGraphOptimizer as ProcessStoreFixedDoubleArrayElement<StoreFixedDoubleArrayHole>: process(&self, node: Ptr<StoreFixedDoubleArrayHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_hole);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckedHoleyFloat64ToFloat64>: process(&self, node: Ptr<CheckedHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ThrowSuperAlreadyCalledIfNotTdzHole>: process(&self, node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_already_called_if_not_tdz_hole);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfUndefinedOrNull>: process(&self, node: Ptr<BranchIfUndefinedOrNull>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undefined_or_null);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckInt32IsSmi>: process(&self, node: Ptr<CheckInt32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_is_smi);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedObjectToIndex>: process(&self, node: Ptr<CheckedObjectToIndex>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_object_to_index);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ToBoolean>: process(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedSmiIncrement>: process(&self, node: Ptr<CheckedSmiIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_increment);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_reference_equal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<NewConsString>: process(&self, node: Ptr<NewConsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_new_cons_string);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<TruncateUnsafeNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<Return>: process(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_return);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfRootConstant>: process(&self, node: Ptr<BranchIfRootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_root_constant);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<FulfillPromise>: process(&self, node: Ptr<FulfillPromise>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fulfill_promise);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<CheckNumber>: process(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_number);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<StoreGlobal>: process(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_global);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfJSReceiver>: process(&self, node: Ptr<BranchIfJSReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_js_receiver);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<ChangeInt32ToFloat64>: process(&self, node: Ptr<ChangeInt32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int32_to_float64);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<MapPrototypeGetInt32Key>: process(&self, node: Ptr<MapPrototypeGetInt32Key>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get_int32_key);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericNegate>: process(&self, node: Ptr<GenericNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_negate);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<SetNamedGeneric>: process(&self, node: Ptr<SetNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_named_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<UnsafeInt32ToUint32>: process(&self, node: Ptr<UnsafeInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_int32_to_uint32);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32ShiftRightLogical>: process(&self, node: Ptr<Int32ShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right_logical);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<GenericDecrement>: process(&self, node: Ptr<GenericDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_decrement);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<SmiToString>: process(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_to_string);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<ReduceInterruptBudgetForReturn>: process(&self, node: Ptr<ReduceInterruptBudgetForReturn>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_return);
rt::forward!(MaglevGraphOptimizer as ProcessStoreGlobal<StoreInArrayLiteralGeneric>: process(&self, node: Ptr<StoreInArrayLiteralGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_in_array_literal_generic);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<StringLength>: process(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_length);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<ThrowIfNotCallable>: process(&self, node: Ptr<ThrowIfNotCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_callable);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<LoadSignedIntTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_typed_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessThrowIfNotSuperConstructor<CreateRegExpLiteral>: process(&self, node: Ptr<CreateRegExpLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_regexp_literal);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<IntPtrToBoolean>: process(&self, node: Ptr<IntPtrToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_boolean);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<SetPendingMessage>: process(&self, node: Ptr<SetPendingMessage>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_pending_message);
rt::forward!(MaglevGraphOptimizer as ProcessGeneratorStore<TransitionAndStoreArrayElement>: process(&self, node: Ptr<TransitionAndStoreArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_and_store_array_element);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Float64Min>: process(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_min);
rt::forward!(MaglevGraphOptimizer as ProcessStoreDoubleTypedArrayElement<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(MaglevGraphOptimizer as ProcessLoadTypedArrayLength<LoadTypedArrayLength>: process(&self, node: Ptr<LoadTypedArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_typed_array_length);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<TaggedIndexConstant>: process(&self, node: Ptr<TaggedIndexConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_index_constant);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<Int32BitwiseNot>: process(&self, node: Ptr<Int32BitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_not);
rt::forward!(MaglevGraphOptimizer as ProcessBranchIfFloat64IsUndefinedOrHole<BranchIfUint32Compare>: process(&self, node: Ptr<BranchIfUint32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_uint32_compare);
rt::forward!(MaglevGraphOptimizer as ProcessAssertPeeled<CheckedHoleyFloat64ToUint32>: process(&self, node: Ptr<CheckedHoleyFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_uint32);

/// Optimizer-side Subgraph: synthesises an off-graph CFG (entry / branches /
/// labels / join) and records a pending splice when it goes out of scope, so
/// the GraphProcessor can stitch the new blocks into the live graph at the
/// node currently being visited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubgraphMaglevGraphOptimizer {
    pub base: SubgraphBase<SubgraphMaglevGraphOptimizer, MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    pub zone: Ptr<Zone>,
    pub blocks: ZoneVector<Ptr<BasicBlock>>,
    pub saved_block: Ptr<BasicBlock>,
    pub saved_position: BasicBlockPosition,
    pub saved_kna: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    /// Enclosing subgraph, or nullptr if this is a top-level subgraph.
    pub parent: Ptr<SubgraphMaglevGraphOptimizer>,
    pub stashed_nodes_at: ZoneVector<pair<i32, Ptr<Node>>>,
    pub stashed_nodes_at_end: ZoneVector<Ptr<Node>>,
}

rt::derives!(SubgraphMaglevGraphOptimizer, base: SubgraphBase<SubgraphMaglevGraphOptimizer, MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>);

impl rt::Destroy for SubgraphMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubgraphMaglevGraphOptimizer) { SubgraphMaglevGraphOptimizer::destroy(&*this) }
}

/// The scope's captured nodes become inputs of the cloned deopt frame, so they
/// need a deopt use each. Without it, reducing the current node can drop their
/// last regular use, letting dead node sweeping remove a node that the frame
/// still references.
pub unsafe fn add_deopt_use_to_scope_data(
    data: Ptr<DiscriminatedUnionFrameType>,
    virtual_objects: Ptr<VirtualObjectList>,
) {
    match data.tag() {
        FrameType::InterpretedFrame | FrameType::InlinedArgumentsFrame => {
            // These frames are never created as deopt scope.
            unreachable!();
        }
        FrameType::ConstructInvokeStubFrame => {
            data.get::<ConstructInvokeStubFrameData>().receiver.add_deopt_use(virtual_objects);
            data.get::<ConstructInvokeStubFrameData>().context.add_deopt_use(virtual_objects);
        }
        FrameType::BuiltinContinuationFrame => {
            data.get::<BuiltinContinuationFrameData>().context.add_deopt_use(virtual_objects);
            let range = data.get::<BuiltinContinuationFrameData>().parameters.p();
            for node in rt::values(range.begin(), range.end()) {
                node.add_deopt_use(virtual_objects);
            }
        }
    }
}

pub unsafe fn get_deopt_frame_for_lazy_deopt_helper(
    zone: Ptr<Zone>,
    scope: Ptr<MaglevReducerLazyDeoptFrameScope<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>,
    parent: Ptr<DeoptFrame>,
    virtual_objects: Ptr<VirtualObjectList>,
) -> Ptr<DeoptFrame> {
    if scope.is_null() {
        return parent;
    }
    let new_parent = get_deopt_frame_for_lazy_deopt_helper(zone, scope.parent(), parent, virtual_objects);
    add_deopt_use_to_scope_data(scope.data(), virtual_objects);
    zone.make(DeoptFrame::new(scope.data(), new_parent))
}

impl MaglevGraphOptimizer {
    pub unsafe fn get_deopt_frame_for_lazy_deopt(&self, can_throw: bool) -> tuple<Ptr<DeoptFrame>, Register, i32> {
        check!(self.current_node().properties().can_lazy_deopt(), c"current_node()->properties().can_lazy_deopt()");
        let (mut frame, mut result_location, mut result_size) =
            self.current_node().lazy_deopt_info_mut().get_frame_for_cloning().parts();
        if !self.reducer.current_lazy_deopt_scope().is_null() {
            frame = get_deopt_frame_for_lazy_deopt_helper(
                self.graph().zone(),
                self.reducer.current_lazy_deopt_scope(),
                frame,
                Ptr::to(&mut frame.get_virtual_objects()),
            );
            result_location = Register::virtual_accumulator();
            result_size = 1;
        }
        tuple::with_3_values_0(frame, result_location, result_size)
    }

    pub unsafe fn get_deopt_frame_for_eager_deopt(&self) -> Ptr<DeoptFrame> {
        check!(self.can_eager_deopt(), c"CanEagerDeopt()");
        let mut frame = self.current_node().eager_deopt_info_mut().top_frame_mut();
        let eager_scope = self.reducer.current_eager_deopt_scope();
        if !eager_scope.is_null() {
            let virtual_objects = frame.get_virtual_objects();
            frame = get_deopt_frame_for_lazy_deopt_helper(
                self.graph().zone(),
                eager_scope.parent(),
                frame,
                virtual_objects.p(),
            );
            add_deopt_use_to_scope_data(eager_scope.data(), virtual_objects.p());
            frame = self.graph().zone().make(DeoptFrame::new(eager_scope.data(), frame));
        }
        frame
    }
}

macro_rules! return_if_success {
    ($res:expr) => {
        let _res = $res;
        if _res.to_bool() {
            return *_res.deref_mut();
        }
    };
}
pub(crate) use return_if_success;

pub unsafe fn is_done_with_value(result: MaybeReduceResult) -> bool { result.is_done_with_value() }

pub unsafe fn is_done_with_value_value_node(node: Ptr<ValueNode>) -> bool { !node.is_null() }

pub unsafe fn is_done_with_abort(result: MaybeReduceResult) -> bool { result.is_done_with_abort() }

pub unsafe fn is_done_with_abort_value_node(node: Ptr<ValueNode>) -> bool { false }

pub unsafe fn value(result: MaybeReduceResult) -> Ptr<ValueNode> { result.value() }

macro_rules! replace_and_return_if_done {
    ($this:expr, $result:expr) => {
        let res = $result;
        if crate::src::maglev::maglev_graph_optimizer::is_done_with_value(res) {
            return $this.replace_with(crate::src::maglev::maglev_graph_optimizer::value(res));
        } else if crate::src::maglev::maglev_graph_optimizer::is_done_with_abort(res) {
            return crate::src::maglev::maglev_graph_processor::ProcessResult::TruncateBlock;
            // DCHECK(is_fail(res));
        }
    };
}
pub(crate) use replace_and_return_if_done;

macro_rules! replace_and_return_if_done_2 {
    ($this:expr, $result:expr) => {
        let res = $result;
        if crate::src::maglev::maglev_graph_optimizer::is_done_with_value_value_node(res) {
            return $this.replace_with(res);
        } else if crate::src::maglev::maglev_graph_optimizer::is_done_with_abort_value_node(res) {
            return crate::src::maglev::maglev_graph_processor::ProcessResult::TruncateBlock;
            // DCHECK(is_fail(res));
        }
    };
}
pub(crate) use replace_and_return_if_done_2;

macro_rules! remove_and_return_if_done {
    ($this:expr, $result:expr) => {
        let res = $result;
        if res.is_done_with_abort() {
            return crate::src::maglev::maglev_graph_processor::ProcessResult::TruncateBlock;
        } else if res.is_done() {
            return $this.remove_current_node();
        }
    };
}
pub(crate) use remove_and_return_if_done;

pub unsafe fn assert_condition_from_operation(op: Operation, is_unsigned: bool) -> AssertCondition {
    match op {
        Operation::Equal | Operation::StrictEqual => AssertCondition::Equal,
        Operation::LessThan => {
            if is_unsigned {
                AssertCondition::UnsignedLessThan
            } else {
                AssertCondition::LessThan
            }
        }
        Operation::LessThanOrEqual => {
            if is_unsigned {
                AssertCondition::UnsignedLessThanEqual
            } else {
                AssertCondition::LessThanEqual
            }
        }
        Operation::GreaterThan => {
            if is_unsigned {
                AssertCondition::UnsignedGreaterThan
            } else {
                AssertCondition::GreaterThan
            }
        }
        Operation::GreaterThanOrEqual => {
            if is_unsigned {
                AssertCondition::UnsignedGreaterThanEqual
            } else {
                AssertCondition::GreaterThanEqual
            }
        }
        _ => unreachable!(),
    }
}

pub unsafe fn try_fold_compare_with_ranges(condition: AssertCondition, r1: Range, r2: Range) -> optional_2<bool> {
    match condition {
        AssertCondition::UnsignedLessThan
        | AssertCondition::UnsignedLessThanEqual
        | AssertCondition::UnsignedGreaterThan
        | AssertCondition::UnsignedGreaterThanEqual => {
            if !r1.is_uint32() || !r2.is_uint32() {
                return optional_2::new();
            }
        }
        _ => {}
    }
    match condition {
        AssertCondition::LessThan | AssertCondition::UnsignedLessThan => {
            if r1.lt(r2) {
                return optional_2::from_value(true);
            }
            if r1.ge(r2) {
                return optional_2::from_value(false);
            }
        }
        AssertCondition::LessThanEqual | AssertCondition::UnsignedLessThanEqual => {
            if r1.le(r2) {
                return optional_2::from_value(true);
            }
            if r1.gt(r2) {
                return optional_2::from_value(false);
            }
        }
        AssertCondition::GreaterThan | AssertCondition::UnsignedGreaterThan => {
            if r1.gt(r2) {
                return optional_2::from_value(true);
            }
            if r1.le(r2) {
                return optional_2::from_value(false);
            }
        }
        AssertCondition::GreaterThanEqual | AssertCondition::UnsignedGreaterThanEqual => {
            if r1.ge(r2) {
                return optional_2::from_value(true);
            }
            if r1.lt(r2) {
                return optional_2::from_value(false);
            }
        }
        AssertCondition::Equal => {
            if r1.lt(r2) || r1.gt(r2) {
                return optional_2::from_value(false);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *(*Ptr::to(&mut r1.min())).deref_move() == *(*Ptr::to(&mut r2.min())).deref_move()
            {
                return optional_2::from_value(true);
            }
        }
        AssertCondition::NotEqual => {
            if r1.lt(r2) || r1.gt(r2) {
                return optional_2::from_value(true);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *(*Ptr::to(&mut r1.min())).deref_move() == *(*Ptr::to(&mut r2.min())).deref_move()
            {
                return optional_2::from_value(false);
            }
        }
    }
    optional_2::new()
}

#[inline]
pub unsafe fn value_representation_from_use(repr: UseRepresentation) -> ValueRepresentation {
    match repr {
        UseRepresentation::Tagged | UseRepresentation::TaggedForNumberToString => ValueRepresentation::Tagged,
        UseRepresentation::Int32 | UseRepresentation::TruncatedInt32 => ValueRepresentation::Int32,
        UseRepresentation::Uint32 => ValueRepresentation::Uint32,
        UseRepresentation::Float64 => ValueRepresentation::Float64,
        UseRepresentation::HoleyFloat64 => ValueRepresentation::HoleyFloat64,
        UseRepresentation::NonTruncated => {
            // Hint-only representation, never used as an actual conversion target.
            unreachable!()
        }
    }
}

impl SubgraphMaglevGraphOptimizer {
    pub unsafe fn construct(&self, reducer: Ptr<MaglevReducerMaglevGraphOptimizer>, variable_count: i32) {
        *self.p().cast::<SubgraphBase<Self, MaglevGraphOptimizer, Self>>().m() = SubgraphBase::new(
            reducer,
            MaglevCompilationUnit::new_dummy(
                reducer.zone(),
                reducer.graph().compilation_info().toplevel_compilation_unit(),
                variable_count,
                /* parameter_count= */ 0,
                /* max_arguments= */ 0,
            ),
        );
        self.m().zone = reducer.zone();
        self.m().blocks = ZoneVector::<Ptr<BasicBlock>>::new(self.zone);
        self.m().saved_block = reducer.current_block();
        self.m().saved_position = reducer.current_block_position();
        self.m().saved_kna = reducer.take_known_node_aspects();
        self.m().parent = reducer.active_subgraph;
        self.m().stashed_nodes_at = ZoneVector::<pair<i32, Ptr<Node>>>::new(self.zone);
        self.m().stashed_nodes_at_end = ZoneVector::<Ptr<Node>>::new(self.zone);
        self.reducer.m().active_subgraph = self.p();
        if self.parent.is_null() {
            // DCHECK_IMPLIES(reducer->has_pending_splice(), reducer->new_nodes_at.empty() &&
            //     reducer->new_nodes_at_end.empty());
            swap_mut_zone_vector(self.stashed_nodes_at.p(), self.reducer.new_nodes_at.p());
            swap_mut_zone_vector(self.stashed_nodes_at_end.p(), self.reducer.new_nodes_at_end.p());
        } else {
            self.reducer.flush_nodes_to_block();
        }
        // Create entry block.
        let entry = self.reducer.zone().make(BasicBlock::new(/* state= */ Ptr::null(), self.reducer.zone()));
        self.blocks.push_back_copy(entry.p());
        self.reducer.set_current_block(entry);
        self.reducer.set_new_node_position(BasicBlockPosition::end());
        // Active KNA = clone of parent, so refinements inside the subgraph don't
        // leak back. Restored to parent_kna in the destructor.
        self.reducer.set_known_node_aspects((*self.saved_kna.arrow()).clone());
        // We need to set a context, since this is unconditioned in the frame state.
        // It should never be used, since this will never be executed. Use a DeadValue
        // placeholder: frame-state bookkeeping can inspect it, but any attempt to
        // materialize or use it as a real operand hits UNREACHABLE.
        self.variable_frame
            .set(Register::current_context(), self.reducer.graph().get_dead_value().base.base.base.base.p());
    }

    pub unsafe fn destroy(&self) {
        'body: {
            // Pop self off the active-subgraph stack; parent is the enclosing subgraph.
            self.reducer.m().active_subgraph = self.parent;
            // A null exit block means every path through the subgraph ended abruptly
            // (deopt/throw), so there is no live exit to continue building from. Such a
            // subgraph is spliced in with a null exit and consumed as a truncating
            // splice.
            let exit_block = self.reducer.current_block();
            // DCHECK_GT(blocks.size(), 0);
            let entry_block = *self.blocks.index_mut(0);
            // A live exit block may still hold new nodes the reducer buffered (e.g. a
            // constant-folded Select that emitted its taken arm inline); flush them into
            // the block before we inspect or splice it. An abrupt (null) exit already
            // flushed on its way out.
            if !exit_block.is_null() {
                self.reducer.flush_nodes_to_block();
            }
            let is_empty = entry_block == exit_block && entry_block.nodes().empty();
            // Jumps `from` (which must be live and control-less) into this subgraph's
            // entry block.
            let connect = move |from: Ptr<BasicBlock>| {
                rt::dcheck!(!from.is_null());
                let mut jump_ref = self.zone.make(BasicBlockRef::new());
                let jump = NodeBase::make_usize_with_arg_jump(self.zone, /* input_count= */ 0, jump_ref.p());
                jump_ref.bind(entry_block);
                jump.set_owner(from);
                from.set_control_node(jump.base.base.base.base.base.p());
                entry_block.set_predecessor(from);
            };
            if !is_empty {
                if !self.parent.is_null() {
                    // Nested subgraph: splice directly into the enclosing subgraph, which
                    // continues building from our exit.
                    connect(self.saved_block);
                    self.parent.blocks.insert(
                        self.parent.blocks.end_mut(),
                        self.blocks.begin_mut(),
                        self.blocks.end_mut(),
                    );
                    self.reducer.set_current_block(exit_block);
                    self.reducer.set_new_node_position(BasicBlockPosition::end());
                    // KNA stays as exit_block's merged aspects (set during Bind); our
                    // saved_kna is automatically returned to the pool by ~Subgraph().
                    // DCHECK_NE(saved_kna.get(), parent->saved_kna.get());
                    // DCHECK_NE(saved_kna.get(), &reducer->known_node_aspects());
                    break 'body;
                }
                if OptionalStorageBasePendingSplice_2::has_value(&self.reducer.pending_splice.base) {
                    // Sequential sibling within the same reduced node: chain onto the pending
                    // splice so it remains a single splice with one insertion point.
                    let pending = self.reducer.pending_splice.deref_mut();
                    connect(pending.exit);
                    pending.all_blocks.insert(
                        pending.all_blocks.end_mut(),
                        self.blocks.begin_mut(),
                        self.blocks.end_mut(),
                    );
                    pending.m().exit = exit_block;
                } else {
                    rt::local!(t, ZoneVector<Ptr<BasicBlock>>);
                    self.reducer.record_pending_splice(entry_block, exit_block, {
                        t.construct_copy(self.blocks.p());
                        t
                    });
                }
            }
            self.reducer.set_current_block(self.saved_block);
            self.reducer.set_new_node_position(self.saved_position);
            // DCHECK_NE(&reducer->known_node_aspects(), saved_kna.get());
            self.reducer.set_known_node_aspects(unique_ptr::new_move(self.saved_kna.p()));
            if self.parent.is_null() {
                // DCHECK(reducer->new_nodes_at.empty());
                // DCHECK(reducer->new_nodes_at_end.empty());
                swap_mut_zone_vector(self.stashed_nodes_at.p(), self.reducer.new_nodes_at.p());
                swap_mut_zone_vector(self.stashed_nodes_at_end.p(), self.reducer.new_nodes_at_end.p());
                if !is_empty {
                    self.reducer.flush_nodes_to_block();
                }
            }
        }
        self.saved_kna.destroy::<(), (), (), ()>();
        SubgraphBase::<Self, MaglevGraphOptimizer, Self>::destroy(self);
    }

    pub unsafe fn merge_into_label(
        &self,
        label: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>,
        predecessor: Ptr<BasicBlock>,
    ) {
        // Borrow active KNA into variable_frame so the merge sees it.
        self.variable_frame.set_known_node_aspects(self.reducer.take_known_node_aspects());
        if label.variable_merge_state.is_null() {
            label.m().variable_merge_state = MergePointInterpreterFrameState::make(
                self.dummy_unit,
                self.variable_frame.p(),
                /* merge_offset= */ 0,
                label.predecessor_count(),
                predecessor,
                label.variable_liveness,
                ContextScopeInfo::from_nullopt_t(/* context_scope_info= */ NULLOPT),
            );
        } else {
            label.variable_merge_state.merge(
                self.reducer.graph(),
                self.reducer.is_tracing(),
                self.dummy_unit,
                self.variable_frame.p(),
                predecessor,
                ContextScopeInfo::from_nullopt_t(NULLOPT),
            );
        }
        self.reducer.set_known_node_aspects(self.variable_frame.take_known_node_aspects());
    }

    pub unsafe fn goto(&self, label: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>) {
        // DCHECK_NOT_NULL(reducer->current_block());
        let prev = self.reducer.current_block();
        // inputs=
        rt::check!(
            !self
                .reducer
                .add_new_control_node_with_arg::<Jump, _, BasicBlockRef>(
                    initializer_list::new(),
                    Ptr::to(&mut label.ref_())
                )
                .is_done_with_abort(),
            v8_fatal,
            c"!reducer_->AddNewControlNode<Jump>( {}, label->ref()) .IsDoneWithAbort()"
        );
        self.reducer.flush_nodes_to_block();
        self.merge_into_label(label, prev);
        self.reducer.set_current_block(Ptr::null());
    }

    pub unsafe fn bind(&self, label: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>) {
        // DCHECK_NULL(reducer->current_block());
        check_not_null!(label.variable_merge_state, c"(label->variable_merge_state_) != nullptr");
        rt::dcheck!(label.merge_state.is_null());
        let merge_state = label.variable_merge_state;
        label.m().variable_merge_state = Ptr::null();
        rt::dcheck!(merge_state.predecessors_so_far() as i128 == label.predecessor_count as i128);
        rt::dcheck!(label.predecessor_count > 0);
        // Materialize the merge block and stitch up Phis.
        let block = self.zone.make(BasicBlock::new(merge_state, self.zone));
        label.ref_.bind(block);
        self.blocks.push_back_copy(block.p());
        merge_state.initialize_with_basic_block(block);
        // Pull merged frame state + cloned KNA into variable_frame, then move the
        // cloned KNA onto the reducer as the active aspects while preserving
        // merge_state's unpolluted KNA for RecomputeKnownNodeAspectsProcessor when it
        // later walks the spliced blocks.
        self.variable_frame.copy_from(self.dummy_unit, merge_state, /* preserve_known_node_aspects= */ true);
        // DCHECK_NE(&reducer->known_node_aspects(), saved_kna.get());
        self.reducer.set_known_node_aspects(self.variable_frame.take_known_node_aspects());
        // Set predecessor IDs on the predecessor blocks' control nodes.
        if label.predecessor_count > 1 {
            let mut p: i32 = 0;
            while p < label.predecessor_count {
                merge_state.predecessor_at(p).set_predecessor_id(p);
                p += 1;
            }
        }
        self.reducer.set_current_block(block);
        self.reducer.set_new_node_position(BasicBlockPosition::end());
    }

    pub unsafe fn goto_if_impl<ControlNodeT: Copy, Args0: Copy>(
        &self,
        jump_target: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>,
        jump_on_true: bool,
        control_inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<Operation>,
    ) -> ReduceResult
    where
        NodeBase: AllocateCheckType<
                Operation,
                Ptr<BasicBlockRef>,
                Ptr<BasicBlockRef>,
                ControlNodeT,
                Args0,
                Ptr<Ptr<BasicBlockRef>>,
                Ptr<Ptr<BasicBlockRef>>,
            >,
        ControlNodeT: InputRepresentations_2,
    {
        // DCHECK_NOT_NULL(reducer->current_block());
        let prev = self.reducer.current_block();
        let fallthrough = self.zone.make(BasicBlock::new(/* state= */ Ptr::null(), self.zone));
        let fallthrough_ref = self.zone.make(BasicBlockRef::new());
        let mut true_ref: Ptr<BasicBlockRef> = if jump_on_true { jump_target.ref_() } else { fallthrough_ref };
        let mut false_ref: Ptr<BasicBlockRef> = if jump_on_true { fallthrough_ref } else { jump_target.ref_() };
        let r = self.reducer.add_new_control_node_with_3_args_2::<ControlNodeT, Args0, Ptr<BasicBlockRef>>(
            control_inputs,
            args,
            true_ref.p(),
            false_ref.p(),
        );
        if r.is_done_with_abort() {
            return r;
        }
        self.reducer.flush_nodes_to_block();
        fallthrough_ref.bind(fallthrough);
        fallthrough.set_predecessor(prev);
        self.blocks.push_back_copy(fallthrough.p());
        self.merge_into_label(jump_target, prev);
        self.reducer.set_current_block(fallthrough);
        self.reducer.set_new_node_position(BasicBlockPosition::end());
        ReduceResult::done()
    }

    pub unsafe fn goto_if_true<ControlNodeT: Copy, Args0: Copy>(
        &self,
        true_target: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>,
        control_inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<Operation>,
    ) -> ReduceResult
    where
        NodeBase: AllocateCheckType<
                Operation,
                Ptr<BasicBlockRef>,
                Ptr<BasicBlockRef>,
                ControlNodeT,
                Args0,
                Ptr<Ptr<BasicBlockRef>>,
                Ptr<Ptr<BasicBlockRef>>,
            >,
        ControlNodeT: InputRepresentations_2,
    {
        self.goto_if_impl::<ControlNodeT, Args0>(true_target, /* jump_on_true= */ true, control_inputs, args)
    }

    pub unsafe fn goto_if_false<ControlNodeT: Copy, Args0: Copy>(
        &self,
        false_target: Ptr<SubgraphBaseLabel<Self, MaglevGraphOptimizer>>,
        control_inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<Operation>,
    ) -> ReduceResult
    where
        NodeBase: AllocateCheckType<
                Operation,
                Ptr<BasicBlockRef>,
                Ptr<BasicBlockRef>,
                ControlNodeT,
                Args0,
                Ptr<Ptr<BasicBlockRef>>,
                Ptr<Ptr<BasicBlockRef>>,
            >,
        ControlNodeT: InputRepresentations_2,
    {
        self.goto_if_impl::<ControlNodeT, Args0>(false_target, /* jump_on_true= */ false, control_inputs, args)
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn construct(
        &self,
        graph: Ptr<Graph>,
        kna_processor: Ptr<RecomputeKnownNodeAspectsProcessor>,
        ranges: Ptr<NodeRanges>,
    ) {
        self.reducer.construct(self.p(), graph, Ptr::null());
        self.m().kna_processor = kna_processor;
        self.m().ranges = ranges;
        self.m().loop_depth = 0;
        self.block_range_refinements.construct(graph.zone());
        self.m().removed_identities = ZoneVector::<Ptr<Identity>>::new(graph.zone());
    }

    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        // Only drop the Identity's forwarding use when nothing references it
        // anymore, otherwise the unwrapped node would be left without a use and
        // could be swept by dead node elimination.
        for identity in rt::values(self.removed_identities.begin_mut(), self.removed_identities.end_mut()) {
            if ValueNode::is_used(&*identity) {
                continue;
            }
            NodeBase::input_node_mut(&*identity, 0).remove_use();
        }
        self.removed_identities.clear();
    }

    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        // TODO(olivf): Support allocation folding across control flow.
        self.reducer.clear_current_allocation_block();
        self.reducer.set_current_block(block);
        // TODO(victorgomes): Consider propagating refinements downstream the control
        // flow graph.
        self.block_range_refinements.clear();
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::Yellow).shl_i8::<17>(Ptr::new(rt::literal(b"Entering block b\0"))).shl(block.id());
        }
        if block.is_loop() {
            self.m().loop_depth = self.loop_depth.wrapping_add(1);
        }
        BlockProcessResult::Continue
    }

    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.reducer.flush_nodes_to_block();
        BlockProcessResult::Continue
    }

    /// What takes the place of a node deoptimizes for the same reason, so it has to
    /// turn off the same speculation. Otherwise the same code would come again.
    pub unsafe fn keep_speculation_feedback(&self, node: Ptr<NodeBase>) {
        let mut feedback = FeedbackSource::new();
        if node.properties().has_eager_deopt_info() {
            feedback = *node.eager_deopt_info_mut().feedback_to_update();
        } else if node.properties().can_lazy_deopt() {
            feedback = *node.lazy_deopt_info_mut().feedback_to_update();
        }
        self.reducer.set_current_speculation_feedback(feedback);
    }

    pub unsafe fn pre_process_node(&self, node: Ptr<Node>, state: Ptr<ProcessingState>) {
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkCyan)
                .shl_i8::<12>(Ptr::new(rt::literal(b"Processing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.cast())))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        self.keep_speculation_feedback(node.cast());
        self.reducer.reset_period_throwing_node();
        if self.reducer.has_graph_labeller() {
            self.reducer
                .set_current_provenance(*self.reducer.graph_labeller().get_node_provenance(self.current_node()));
        }
        self.reducer.set_new_node_position(BasicBlockPosition::at(state.node_index()));
    }

    pub unsafe fn post_process_node(&self, node: Ptr<Node>) {
        let allocation_block = node.try_cast_mut::<AllocationBlock, { NodeBase::OPCODE_OF_ALLOCATION_BLOCK as u16 }>();
        if !allocation_block.is_null() {
            // This allocation is now the most recent young allocation, so it is the
            // only block that subsequent allocations may be folded into.
            self.reducer.set_current_allocation_block(allocation_block);
        } else if node.properties().can_allocate() || node.properties().can_deopt() || node.properties().can_throw() {
            self.reducer.clear_current_allocation_block();
        }
    }

    /// Phis are treated differently since they are not stored directly in the
    /// basic block.
    pub unsafe fn pre_process_node_phi(&self, phi: Ptr<Phi>, state: Ptr<ProcessingState>) {
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkCyan)
                .shl_i8::<12>(Ptr::new(rt::literal(b"Processing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(phi.base.base.p())))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(phi.base.base.p(), false, false)));
        }
        self.keep_speculation_feedback(phi.base.base.p());
    }

    pub unsafe fn post_process_node_phi(&self, p1: Ptr<Phi>) {}

    /// Control nodes are singletons in the basic block.
    pub unsafe fn pre_process_node_control_node(&self, node: Ptr<ControlNode>, state: Ptr<ProcessingState>) {
        self.reducer.set_new_node_position(BasicBlockPosition::end());
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkCyan)
                .shl_i8::<12>(Ptr::new(rt::literal(b"Processing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.cast())))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        self.keep_speculation_feedback(node.cast());
    }

    pub unsafe fn post_process_node_control_node(&self, p1: Ptr<ControlNode>) {}

    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.reducer.broker() }

    pub unsafe fn get_range(&self, node: Ptr<ValueNode>) -> optional_3<Range> {
        if self.ranges.is_null() {
            return optional_3::new();
        }
        let range = self.ranges.get(self.reducer.current_block(), node);
        let it = self.block_range_refinements.find_mut(node.p());
        if eq(it, self.block_range_refinements.end_mut()) {
            return optional_3::from_value(range);
        }
        let refined = Range::intersect(range, it.arrow().second);
        optional_3::from_value_2(if refined.is_empty() { range } else { refined })
    }

    pub unsafe fn record_bounds_check_refinement(
        &self,
        condition: AssertCondition,
        index: Ptr<ValueNode>,
        length: Ptr<ValueNode>,
    ) {
        if !matches!(condition, AssertCondition::UnsignedLessThan) {
            return;
        }
        if self.ranges.is_null() {
            return;
        }
        if is_constant_node(index.opcode()) {
            return;
        }
        let length_range = self.ranges.get(self.reducer.current_block(), length);
        if !length_range.is_int32() {
            return;
        }
        let min = length_range.min();
        let max = length_range.max();
        if min.value_or_isize(Ptr::to(&mut -1)) < 0 || max.value_or_isize(Ptr::to(&mut 0)) < 1 {
            return;
        }
        if !min.to_bool() || !max.to_bool() || *min.deref_mut() < 0 || *max.deref_mut() < 1 {
            return;
        }
        let mut refined = Range::with_max(0, (*max.deref_mut()).wrapping_sub(1));
        let it = self.block_range_refinements.find_mut(index.p());
        if ne(it, self.block_range_refinements.end_mut()) {
            let narrower = Range::intersect(it.arrow().second, refined);
            if !narrower.is_empty() {
                refined = narrower;
            }
        }
        self.block_range_refinements.insert_or_assign(index.p(), refined.p());
    }

    pub unsafe fn is_known_less_than(&self, lhs: Ptr<ValueNode>, rhs: Ptr<ValueNode>) -> bool {
        if self.ranges.is_null() {
            return false;
        }
        self.ranges.is_less_than(self.reducer.current_block(), lhs, rhs)
    }

    /// The outcome of a comparison that follows from an earlier one.
    pub unsafe fn try_fold_with_known_less_than(
        &self,
        operation: Operation,
        lhs: Ptr<ValueNode>,
        rhs: Ptr<ValueNode>,
    ) -> optional_2<bool> {
        match operation {
            Operation::LessThan | Operation::LessThanOrEqual => {
                if self.is_known_less_than(lhs, rhs) {
                    return optional_2::from_value(true);
                }
                if self.is_known_less_than(rhs, lhs) {
                    return optional_2::from_value(false);
                }
                optional_2::<bool>::new()
            }
            Operation::GreaterThan | Operation::GreaterThanOrEqual => {
                if self.is_known_less_than(rhs, lhs) {
                    return optional_2::from_value(true);
                }
                if self.is_known_less_than(lhs, rhs) {
                    return optional_2::from_value(false);
                }
                optional_2::<bool>::new()
            }
            _ => optional_2::<bool>::new(),
        }
    }

    pub unsafe fn overwrite_with(&self, opcode: Opcode) -> ProcessResult {
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<13>(Ptr::new(rt::literal(b"Overwriting \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(self.current_node())))
                .shl_i8::<7>(Ptr::new(rt::literal(b" with \0")))
                .shl_2(opcode);
        }
        self.current_node().overwrite_with_with_new_opcode(opcode, OptionalOpProperties::from_nullopt_t(NULLOPT));
        // Since we've changed the type of the node, we need to trigger a revisit,
        // otherwise the next processors would see a stale static type for this node
        // and will thus wrongly treat it as a node of the old type instead of the new
        // one.
        ProcessResult::Revisit
    }

    pub unsafe fn replace_with(&self, node: Ptr<ValueNode>) -> ProcessResult {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!((*self.current_node()).cast_mut::<ValueNode>(), c"current_node()->Cast<ValueNode>()");
        // DCHECK(!node->Is<Identity>());
        if self.reducer.has_pending_splice() {
            if self.is_tracing() {
                rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
                t.shl_2(TraceColor::DarkGreen)
                    .shl_i8::<24>(Ptr::new(rt::literal(b"Splicing subgraph into \0")))
                    .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(self.current_node())));
            }
        }
        if self.current_node().properties().can_throw() {
            // Merge the throwing-edge known-node-aspects into the catch handler, which
            // may still be reachable via other throwing nodes. But only keep it
            // reachable through this reduction if a node emitted while lowering can
            // still throw to it (e.g. lowering to `if (c) { throw } return Bar`).
            // Otherwise it is now dead and must not be force-kept reachable.
            self.kna_processor.process_throwing_node(
                self.current_node(),
                /* mark_handler_reachable= */ self.reducer.period_added_throwing_node(),
            );
        }
        let current_value = (*self.current_node()).cast_mut::<ValueNode>();
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<11>(Ptr::new(rt::literal(b"Replacing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(current_value.base.base.p())))
                .shl_i8::<7>(Ptr::new(rt::literal(b" with \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.p(), false, false)));
        }
        // Automatically convert node to the same representation of current_node.
        let result = self.reducer.convert_input_to::<{ UseReprHintRecording::Record as i32 }>(
            node,
            current_value.properties().value_representation(),
        );
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        current_value.overwrite_with_identity_to(result.value());
        ProcessResult::Remove
    }

    pub unsafe fn remove_current_node(&self) -> ProcessResult {
        self.current_node().clear_inputs();
        ProcessResult::Remove
    }

    pub unsafe fn unwrap_inputs(&self) {
        let mut i: i32 = 0;
        while i < self.current_node().input_count() {
            'next: {
                let input = self.current_node().input_mut(i).node();
                if input.is_null() {
                    break 'next;
                }
                self.current_node().change_input(i, input.unwrap_identities_and_phis());
            }
            i += 1;
        }
    }

    pub unsafe fn get_constant_with_representation(
        &self,
        node: Ptr<ValueNode>,
        use_repr: UseRepresentation,
        assumed_input_type: optional_2<u32>,
    ) -> Ptr<ValueNode> {
        match use_repr {
            UseRepresentation::Int32 | UseRepresentation::TruncatedInt32 => {
                let cst = self.reducer.try_get_int32_constant(node);
                if cst.has_value() {
                    return self.reducer.get_int32_constant(*cst.value_mut()).cast();
                }
                Ptr::null()
            }
            UseRepresentation::Float64 => {
                // DCHECK(assumed_input_type.has_value());
                let cst = self.reducer.try_get_float64_constant(node, *assumed_input_type.deref_mut());
                if cst.base.has_value() {
                    return self.reducer.get_float64_constant_float64(*cst.value_mut()).base.base.base.base.p();
                }
                Ptr::null()
            }
            UseRepresentation::HoleyFloat64 => {
                // DCHECK(assumed_input_type.has_value());
                let cst = self.reducer.try_get_holey_float64_constant(node, *assumed_input_type.deref_mut());
                if cst.base.has_value() {
                    return self.reducer.get_holey_float64_constant(*cst.value_mut()).base.base.base.base.p();
                }
                Ptr::null()
            }
            _ => Ptr::null(),
        }
    }
}

/// Returns the type check that `alt` is guaranteed to have already performed
/// on its tagged input node.
pub unsafe fn guaranteed_input_type(repr: UseRepresentation, alt: Ptr<ValueNode>) -> NodeType {
    match repr {
        UseRepresentation::Int32 | UseRepresentation::Float64 => node_type::NUMBER,
        UseRepresentation::HoleyFloat64 => node_type::NUMBER_OR_UNDEFINED,
        // Unlike Int32/Float64, a Truncate node doesn't have a single fixed check,
        // it depends on its assumed_input_type.
        UseRepresentation::TruncatedInt32 => {
            let t = alt.try_cast_mut::<TruncateCheckedNumberOrOddballToInt32, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>();
            if !t.is_null() {
                return t.assumed_input_type();
            }
            let t = alt.try_cast_mut::<TruncateUnsafeNumberOrOddballToInt32, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>();
            if !t.is_null() {
                return t.assumed_input_type();
            }
            node_type::NUMBER_OR_ODDBALL
        }
        UseRepresentation::Tagged
        | UseRepresentation::TaggedForNumberToString
        | UseRepresentation::Uint32
        | UseRepresentation::NonTruncated => unreachable!(),
    }
}

impl MaglevGraphOptimizer {
    /// Returns true if reusing the cached conversion 'alt' safely preserves all
    /// required type checks for 'node'.
    pub unsafe fn can_reuse_alternative(
        &self,
        node: Ptr<ValueNode>,
        alt: Ptr<ValueNode>,
        repr: UseRepresentation,
        assumed_input_type: optional_2<u32>,
    ) -> bool {
        if !assumed_input_type.has_value() {
            return true;
        }
        // We cannot replace a stricter check with a weaker one, as subsequent
        // operations might rely on this node to deopt invalid inputs.
        self.reducer.check_type(node, *assumed_input_type.deref_mut(), Ptr::null())
            || node_type_is(
                guaranteed_input_type(repr, alt),
                *assumed_input_type.deref_mut(),
                NodeTypeIsVariant::AllowNone,
            )
    }

    /// Returns a variant of the node with the value representation given. It
    /// returns nullptr if we need to emit a tagged conversion.
    pub unsafe fn get_untagged_value_with_representation(
        &self,
        mut node: Ptr<ValueNode>,
        use_repr: UseRepresentation,
        assumed_input_type: optional_2<u32>,
    ) -> MaybeReduceResult {
        rt::dcheck!(!matches!(use_repr, UseRepresentation::Tagged));
        if node.value_representation() == value_representation_from_use(use_repr)
            && self.can_reuse_alternative(node, node, use_repr, assumed_input_type)
        {
            return MaybeReduceResult::from_node(node.cast());
        }
        if node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>() {
            let input = node.input_node_mut(0);
            return self.get_untagged_value_with_representation(input, use_repr, assumed_input_type);
        }
        // We try getting constant before bailing out and/or calling the reducer,
        // since it does not emit a conversion node.
        let cst = self.get_constant_with_representation(node, use_repr, assumed_input_type);
        if !cst.is_null() {
            return MaybeReduceResult::from_node(cst.cast());
        }
        if node.is_tagged() {
            // Check if we already have a canonical conversion.
            let node_info = self.known_node_aspects().get_or_create_info_for(self.broker(), node);
            let alternative = node_info.alternative_mut().get(use_repr);
            if !alternative.is_null() && self.can_reuse_alternative(node, alternative, use_repr, assumed_input_type) {
                return MaybeReduceResult::from_node(alternative.cast());
            }
            // If `node` is itself tagging an untagged value, convert that value
            // directly instead of untagging the tagged result.
            if node.is_conversion() {
                return self.get_untagged_value_with_representation(
                    node.input_node_mut(0),
                    use_repr,
                    assumed_input_type,
                );
            }
            return MaybeReduceResult::new();
        }
        // TODO(victorgomes): The GetXXX functions may emit a conversion node that
        // might eager deopt. We need to find a correct eager deopt frame for them if
        // current_node does not have a deopt info.
        if !self.can_eager_deopt() {
            return MaybeReduceResult::new();
        }
        if node.is_holey_float64()
            && assumed_input_type.has_value()
            && node_type_is(*assumed_input_type.deref_mut(), node_type::NUMBER_OR_BOOLEAN, NodeTypeIsVariant::AllowNone)
        {
            // holey_float64 can hold the hole or undefined, whereas the replaced node
            // checked that the input is a number (or boolean, which cannot occur in
            // holey_float64). Convert to Float64 first so CheckedHoleyFloat64ToFloat64
            // preserves the check that subsequent operations may rely on.
            get_value_or_abort_2!(
                node,
                self.reducer.get_float64_for_to_number(node, *assumed_input_type.deref_mut()),
                ValueNode
            );
        }
        match use_repr {
            UseRepresentation::Int32 => self.reducer.get_int32(node, false).base,
            UseRepresentation::TruncatedInt32 => {
                self.reducer.get_truncated_int32_for_to_number(node, *assumed_input_type.deref_mut()).base
            }
            UseRepresentation::Float64 => {
                self.reducer.get_float64_for_to_number(node, *assumed_input_type.deref_mut()).base
            }
            UseRepresentation::HoleyFloat64 => {
                self.reducer.get_holey_float64_for_to_number(node, *assumed_input_type.deref_mut()).base
            }
            _ => MaybeReduceResult::new(),
        }
    }

    pub unsafe fn try_fold_int32_operation_shift_right_logical(
        &self,
        node: Ptr<ValueNode>,
    ) -> optional_2<ProcessResult> {
        let result = self.reducer.try_fold_int32_binary_operation::<{ Operation::ShiftRightLogical as u8 }>(
            node.input_node_mut(0),
            node.input_node_mut(1),
        );
        if !result.is_done() {
            return optional_2::new();
        }
        if result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(result.is_done_with_value());
        // ShiftRightLogical returns an Uint32 instead of an Int32. We don't have
        // any peephole optimizations for ShiftRightLogical, if we managed to fold
        // it, it must have been because both inputs were constants and we got a
        // Uint32Constant.
        check!(
            result.value().is::<{ NodeBase::OPCODE_OF_UINT32_CONSTANT as u16 }>(),
            c"result.value()->Is<Uint32Constant>()"
        );
        optional_2::from_value(self.replace_with(result.value()))
    }

    pub unsafe fn try_fold_float64_operation_negate(&self, node: Ptr<ValueNode>) -> optional_2<ProcessResult> {
        let result = self.reducer.try_fold_float64_unary_operation_for_to_number::<{ Operation::Negate as u8 }>(
            node_type::NUMBER,
            node.input_node_mut(0),
        );
        if !result.is_done() {
            return optional_2::new();
        }
        if result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(result.is_done_with_value());
        let float64_result = self.reducer.get_float64(result.value());
        if float64_result.is_done_with_abort() {
            return optional_2::from_value(ProcessResult::TruncateBlock);
        }
        // DCHECK(float64_result.is_done_with_value());
        optional_2::from_value(self.replace_with(float64_result.value()))
    }

    pub unsafe fn fold_branch(
        &self,
        current: Ptr<BasicBlock>,
        branch_node: Ptr<BranchControlNode>,
        if_true: bool,
    ) -> Ptr<Jump> {
        let target: Ptr<BasicBlock> = if if_true { branch_node.if_true() } else { branch_node.if_false() };
        let unreachable_block: Ptr<BasicBlock> = if if_true { branch_node.if_false() } else { branch_node.if_true() };
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::Green)
                .shl_i8::<16>(Ptr::new(rt::literal(b"Folding branch \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(branch_node.base.base.base.p())))
                .shl_i8::<6>(Ptr::new(rt::literal(b" to b\0")))
                .shl(target.id())
                .shl_i8::<16>(Ptr::new(rt::literal(b" (unreachable b\0")))
                .shl(unreachable_block.id())
                .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
        }
        // Remove predecessor from unreachable block.
        if !unreachable_block.has_state() {
            unreachable_block.set_predecessor(Ptr::null());
        } else {
            // Split-edge form guarantees that {unreachable_block} has a single
            // predecessor, which is {current}.
            rt::dcheck!(unreachable_block.predecessor_count() == 1);
            rt::dcheck!(unreachable_block.predecessor_at(0) == current);
            unreachable_block.state().remove_predecessor_at(0);
        }
        // Update control node.
        let new_control_node = branch_node.overwrite_with::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }, NodeBase>();
        new_control_node.set_target(target);
        // Cache predecessor id from the target in the unconditional jump.
        let predecessor_id: i32 = 0;
        new_control_node.set_predecessor_id(predecessor_id);
        self.reducer.graph().set_may_have_unreachable_blocks(true);
        new_control_node
    }

    /// If {condition} is a comparison, or the negation of something, branches on
    /// that instead of {node}. {if_condition} is false if {node} goes to its true
    /// target when {condition} is false.
    /// The graph builder does the same when it makes a branch. But inlining and
    /// branch threading bring branches and comparisons together that it couldn't see
    /// at the same time.
    pub unsafe fn try_branch_on_comparison(
        &self,
        node: Ptr<BranchControlNode>,
        mut condition: Ptr<ValueNode>,
        if_condition: bool,
    ) -> optional_2<ProcessResult> {
        let mut if_true = node.if_true();
        let mut if_false = node.if_false();
        if !if_condition {
            swap_mut(if_true.p(), if_false.p());
        }
        let mut negated = false;
        loop {
            let negation = condition.try_cast_mut::<LogicalNot, { NodeBase::OPCODE_OF_LOGICAL_NOT as u16 }>();
            if negation.is_null() {
                break;
            }
            condition = negation.value_input().node().unwrap_identities_mut();
            swap_mut(if_true.p(), if_false.p());
            negated = true;
        }
        match condition.opcode() {
            Opcode::TaggedEqual => {
                let equal = (*condition).cast_mut::<TaggedEqual>();
                optional_2::from_value(self.replace_branch_branch_control_node::<BranchIfReferenceEqual>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[equal.left_input().node(), equal.right_input().node()]),
                ))
            }
            Opcode::TaggedNotEqual => {
                let not_equal = (*condition).cast_mut::<TaggedNotEqual>();
                optional_2::from_value(self.replace_branch_branch_control_node::<BranchIfReferenceEqual>(
                    node,
                    if_false,
                    if_true,
                    initializer_list::of(&[not_equal.left_input().node(), not_equal.right_input().node()]),
                ))
            }
            Opcode::Int32Compare => {
                let compare = (*condition).cast_mut::<Int32Compare>();
                optional_2::from_value(self.replace_branch::<BranchIfInt32Compare, _>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[compare.left_input().node(), compare.right_input().node()]),
                    Ptr::to(&mut compare.operation()),
                ))
            }
            Opcode::Float64Compare => {
                let compare = (*condition).cast_mut::<Float64Compare>();
                optional_2::from_value(self.replace_branch::<BranchIfFloat64Compare, _>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[compare.left_input().node(), compare.right_input().node()]),
                    Ptr::to(&mut compare.operation()),
                ))
            }
            Opcode::Int32ToBoolean => {
                let to_boolean = (*condition).cast_mut::<Int32ToBoolean>();
                if to_boolean.flip() {
                    swap_mut(if_true.p(), if_false.p());
                }
                optional_2::from_value(self.replace_branch_branch_control_node::<BranchIfInt32ToBooleanTrue>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[to_boolean.value_input().node()]),
                ))
            }
            Opcode::TestUndetectable => {
                let test = (*condition).cast_mut::<TestUndetectable>();
                optional_2::from_value(self.replace_branch::<BranchIfUndetectable, _>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[test.value_input().node()]),
                    Ptr::to(&mut test.check_type()),
                ))
            }
            _ => {
                if !negated {
                    return optional_2::new();
                }
                optional_2::from_value(self.replace_branch::<BranchIfRootConstant, _>(
                    node,
                    if_true,
                    if_false,
                    initializer_list::of(&[condition]),
                    Ptr::to(&mut RootIndex::TrueValue),
                ))
            }
        }
    }

    pub unsafe fn abort_block(&self, block: Ptr<BasicBlock>, reason: AbortReason) -> ProcessResult {
        block.overwrite_control_with_abort(reason);
        self.reducer.graph().set_may_have_unreachable_blocks(true);
        ProcessResult::Revisit
    }

    pub unsafe fn attach_exception_handler_info(&self, node: Ptr<NodeBase>) {
        rt::dcheck!(node.properties().can_throw());
        // DCHECK(current_node()->properties().can_throw());
        let info = self.current_node().exception_handler_info_mut();
        if info.should_lazy_deopt() {
            rt::new_at(node.exception_handler_info_mut(), ExceptionHandlerInfo::new(ExceptionHandlerInfo::LAZY_DEOPT));
        } else if !info.has_exception_handler() {
            rt::new_at(
                node.exception_handler_info_mut(),
                ExceptionHandlerInfo::new(ExceptionHandlerInfo::NO_EXCEPTION_HANDLER),
            );
        } else {
            rt::new_at(
                node.exception_handler_info_mut(),
                ExceptionHandlerInfo::with_catch_block_ref(info.catch_block(), info.depth()),
            );
        }
    }

    pub unsafe fn process_load_context_slot_load_context_slot(&self, node: Ptr<LoadContextSlot>) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_get_constant_context_value(
                node.input_node_mut(0),
                (*node).offset(),
                node.maybe_assigned(),
                VariableMode::Var
            )
        );
        replace_and_return_if_done_2!(
            self,
            self.known_node_aspects().try_get_context_cached_value(
                node.input_node_mut(0),
                (*node).offset(),
                node.maybe_assigned()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn process_load_context_slot_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_get_constant_context_value(
                node.input_node_mut(0),
                (*node).offset(),
                node.maybe_assigned(),
                VariableMode::Var
            )
        );
        replace_and_return_if_done_2!(
            self,
            self.known_node_aspects().try_get_context_cached_value(
                node.input_node_mut(0),
                (*node).offset(),
                node.maybe_assigned()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_int32(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_dynamic_value(
        &self,
        node: Ptr<CheckDynamicValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int32_is_smi(
        &self,
        node: Ptr<CheckInt32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            if Smi::is_valid(*cst.value_mut()) {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(DeoptimizeReason::NotASmi);
        }
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if Range::smi().contains_range(*range.deref_mut()) {
                return self.remove_current_node();
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_uint32_is_smi(
        &self,
        node: Ptr<CheckUint32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_uint32_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            if Smi::is_valid_u32(*cst.value_mut()) {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(DeoptimizeReason::NotASmi);
        }
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if Range::smi().contains_range(*range.deref_mut()) {
                return self.remove_current_node();
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int_ptr_is_smi(
        &self,
        node: Ptr<CheckIntPtrIsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int_ptr_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            if Smi::is_valid(*cst.value_mut()) {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_float64_is_smi(
        &self,
        node: Ptr<CheckFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst =
            self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            if is_smi_double(cst.value_mut().get_scalar()) {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_holey_float64_is_smi(
        &self,
        node: Ptr<CheckHoleyFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self
            .reducer
            .try_get_holey_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            if is_smi_double(cst.value_mut().get_scalar()) {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_heap_object(
        &self,
        node: Ptr<CheckHeapObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.ensure_type(
                NodeBase::input_node_mut(&*node, 0),
                node_type::ANY_HEAP_OBJECT,
                DeoptimizeReason::Smi,
                Ptr::null()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int32_condition(
        &self,
        node: Ptr<CheckInt32Condition>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let lhs = NodeBase::input_node_mut(&*node, 0);
        let rhs = NodeBase::input_node_mut(&*node, 1);
        let result = self.reducer.try_fold_int32_condition(node.condition(), lhs, rhs);
        if result.to_bool() {
            return self.remove_check_or_deopt(*result.value_mut(), node.deoptimize_reason());
        }
        let r1 = self.get_range(lhs);
        let r2 = self.get_range(rhs);
        if r1.to_bool_2() && r2.to_bool_2() {
            let result = try_fold_compare_with_ranges(node.condition(), *r1.deref_2(), *r2.deref_2());
            if result.to_bool() {
                return self.remove_check_or_deopt(*result.value(), node.deoptimize_reason());
            }
            if matches!(node.condition(), AssertCondition::UnsignedLessThan)
                && r1.is_uint32()
                && r2.is_uint32()
                && self.is_known_less_than(lhs, rhs)
            {
                return self.remove_current_node();
            }
        }
        self.record_bounds_check_refinement(node.condition(), lhs, rhs);
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_cache_indices_not_cleared(
        &self,
        node: Ptr<CheckCacheIndicesNotCleared>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_js_data_view_bounds(
        &self,
        node: Ptr<CheckJSDataViewBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_typed_array_bounds(
        &self,
        node: Ptr<CheckTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let index = node.index_input().node();
        let length = node.length_input().node();
        let range = self.get_range(index);
        if range.to_bool_2() && range.arrow_mut_2().is_uint32() {
            let constant = length.try_cast_mut::<IntPtrConstant, { NodeBase::OPCODE_OF_INT_PTR_CONSTANT as u16 }>();
            if !constant.is_null() && *(*Ptr::to(&mut range.arrow_mut_2().max())).deref_move() < constant.value() {
                return self.remove_current_node();
            }
            if self.is_known_less_than(index, length) {
                return self.remove_current_node();
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_typed_array_valid(
        &self,
        node: Ptr<CheckTypedArrayValid>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps_check_maps(
        &self,
        node: Ptr<CheckMaps>,
        object_map: Ptr<ValueNode>,
    ) -> ProcessResult {
        let object = NodeBase::input_node_mut(&*node, 0);
        let mut merger = KnownMapsMerger::new(self.broker(), self.reducer.zone(), node.maps());
        let result = self.reducer.try_fold_check_maps_map_ref(object, object_map, node.maps(), merger.p());
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return self.remove_current_node();
        }
        let known_info = self.known_node_aspects().get_or_create_info_for(self.broker(), object);
        node.set_check_type(MaglevReducerMaglevGraphOptimizer::get_check_type(known_info.type_()));
        if !merger.update_known_node_aspects(object, self.known_node_aspects()) {
            return self.deopt_and_truncate(DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps_check_maps_with_already_loaded_map(
        &self,
        node: Ptr<CheckMapsWithAlreadyLoadedMap>,
        object_map: Ptr<ValueNode>,
    ) -> ProcessResult {
        let object = NodeBase::input_node_mut(&*node, 0);
        let mut merger = KnownMapsMerger::new(self.broker(), self.reducer.zone(), node.maps());
        let result = self.reducer.try_fold_check_maps_map_ref(object, object_map, node.maps(), merger.p());
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return self.remove_current_node();
        }
        if !merger.update_known_node_aspects(object, self.known_node_aspects()) {
            return self.deopt_and_truncate(DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        object_map: Ptr<ValueNode>,
    ) -> ProcessResult {
        let object = NodeBase::input_node_mut(&*node, 0);
        let mut merger = KnownMapsMerger::new(self.broker(), self.reducer.zone(), node.maps());
        let result = self.reducer.try_fold_check_maps_map_ref(object, object_map, node.maps(), merger.p());
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return self.remove_current_node();
        }
        let known_info = self.known_node_aspects().get_or_create_info_for(self.broker(), object);
        node.set_check_type(MaglevReducerMaglevGraphOptimizer::get_check_type(known_info.type_()));
        if !merger.update_known_node_aspects(object, self.known_node_aspects()) {
            return self.deopt_and_truncate(DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        object_map: Ptr<ValueNode>,
    ) -> ProcessResult {
        let object = NodeBase::input_node_mut(&*node, 0);
        let mut merger = KnownMapsMerger::new(self.broker(), self.reducer.zone(), node.maps());
        let result = self.reducer.try_fold_check_maps_map_ref(object, object_map, node.maps(), merger.p());
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return self.remove_current_node();
        }
        let known_info = self.known_node_aspects().get_or_create_info_for(self.broker(), object);
        node.set_check_type(MaglevReducerMaglevGraphOptimizer::get_check_type(known_info.type_()));
        if !merger.update_known_node_aspects(object, self.known_node_aspects()) {
            return self.deopt_and_truncate(DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maps(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.process_check_maps_check_maps(node, Ptr::null())
    }

    pub unsafe fn visit_check_homomorphic_map(
        &self,
        node: Ptr<CheckHomomorphicMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration_and_deopt(node, Ptr::null())
    }

    pub unsafe fn visit_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration(node, Ptr::null())
    }

    pub unsafe fn visit_check_maps_with_already_loaded_map(
        &self,
        node: Ptr<CheckMapsWithAlreadyLoadedMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_already_loaded_map(node, node.map_input().node())
    }

    pub unsafe fn visit_check_detectable_callable(
        &self,
        node: Ptr<CheckDetectableCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_js_receiver_or_null_or_undefined(
        &self,
        node: Ptr<CheckJSReceiverOrNullOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = NodeBase::input_node_mut(&*node, 0);
        remove_and_return_if_done!(
            self,
            self.reducer.ensure_type(
                input,
                node_type::JS_RECEIVER_OR_NULL_OR_UNDEFINED,
                DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined,
                Ptr::null()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_not_hole(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult {
        remove_and_return_if_done!(self, self.reducer.try_fold_check_not_hole(node.object_input().node()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_not_undefined(
        &self,
        node: Ptr<CheckNotUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_holey_float64_not_hole_or_undefined(
        &self,
        node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = NodeBase::input_node_mut(&*node, 0);
        let cst = self.reducer.try_get_holey_float64_constant(input, node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            return self
                .remove_check_or_deopt(!cst.arrow_mut().is_undefined_or_hole_nan(), DeoptimizeReason::HoleOrUndefined);
        }
        remove_and_return_if_done!(
            self,
            self.reducer.ensure_type(input, node_type::NUMBER, DeoptimizeReason::HoleOrUndefined, Ptr::null())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_smi(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::SMI,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_number(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::NUMBER,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::STRING,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::STRING_OR_STRING_WRAPPER,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string_or_oddball(
        &self,
        node: Ptr<CheckStringOrOddball>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::STRING_OR_ODDBALL,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_symbol(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node_type_is(
            self.reducer.get_type(NodeBase::input_node_mut(&*node, 0)),
            node_type::SYMBOL,
            NodeTypeIsVariant::AllowNone,
        ) {
            return self.remove_current_node();
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        let input = NodeBase::input_node_mut(&*node, 0);
        let constant = input.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
        if !constant.is_null() {
            return self.remove_check_or_deopt(
                eq_object_ref(constant.object().base, node.value().base),
                node.deoptimize_reason(),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value_equals_int32(
        &self,
        node: Ptr<CheckValueEqualsInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            if *cst.value_mut() == node.value() {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(node.deoptimize_reason());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_float64_same_value(
        &self,
        node: Ptr<CheckFloat64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst =
            self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let left = cst.value_mut().get_scalar();
            let right = node.value().get_scalar();
            let same_value: bool = if isnan_f64(left) && isnan_f64(right) {
                true
            } else {
                bit_cast::<usize, _>(left.p()) == bit_cast::<usize, _>(right.p())
            };
            if same_value {
                return self.remove_current_node();
            }
            return self.deopt_and_truncate(node.deoptimize_reason());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value_equals_string(
        &self,
        node: Ptr<CheckValueEqualsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_instance_type(
        &self,
        node: Ptr<CheckInstanceType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = NodeBase::input_node_mut(&*node, 0);
        if input.is::<{ NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>() {
            if node.first_instance_type() == instance_types::FIRST_JS_FUNCTION_TYPE
                && node.last_instance_type() == instance_types::LAST_JS_FUNCTION_TYPE
            {
                // Don't need to emit this check, we know it is a closure.
                return self.remove_current_node();
            }
        }
        if node.first_instance_type() == instance_types::FIRST_JS_RECEIVER_TYPE
            && node.last_instance_type() == instance_types::LAST_JS_RECEIVER_TYPE
        {
            remove_and_return_if_done!(
                self,
                self.reducer.ensure_type(
                    input,
                    node_type::JS_RECEIVER,
                    DeoptimizeReason::WrongInstanceType,
                    Ptr::null()
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maglev_type(
        &self,
        node: Ptr<CheckMaglevType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_dead(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_assume_map(&self, p1: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assume_type(&self, p1: Ptr<AssumeType>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_retain(&self, p1: Ptr<Retain>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_turbofan_static_assert(
        &self,
        p1: Ptr<TurbofanStaticAssert>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_peeled(&self, p1: Ptr<AssertPeeled>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_escape_analysis_elided(
        &self,
        p1: Ptr<AssertEscapeAnalysisElided>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_major_gc_for_compiler_testing(
        &self,
        p1: Ptr<MajorGCForCompilerTesting>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_debug_break(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_function_entry_stack_check(
        &self,
        node: Ptr<FunctionEntryStackCheck>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generator_store(
        &self,
        node: Ptr<GeneratorStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer
                .abort_if_invalid_fixed_array_index_value_node::<{ FixedArray::MAX_LENGTH }>(node.index_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer
                .abort_if_invalid_fixed_array_index_value_node::<{ FixedArray::MAX_LENGTH }>(node.index_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_holey_double_array_element(
        &self,
        node: Ptr<StoreFixedHoleyDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(node.index_input_mut().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(node.index_input_mut().node())
        );
        // A reduction can have replaced the value with one that carries the hole or
        // undefined NaN since the store chose not to canonicalize.
        let value = node.value_input_mut().node();
        if value.may_be_hole_or_undefined_nan() {
            NodeBase::change_input(
                &*node,
                VALUE_INDEX,
                self.reducer
                    .add_new_node_no_input_conversion_float64_to_silenced_float64(initializer_list::of(&[value]))
                    .cast(),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_double_array_hole(
        &self,
        node: Ptr<StoreFixedDoubleArrayHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(node.index_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_float64(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int_typed_array_element(
        &self,
        node: Ptr<StoreIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_typed_array_element(
        &self,
        node: Ptr<StoreDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int_constant_typed_array_element(
        &self,
        node: Ptr<StoreIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_constant_typed_array_element(
        &self,
        node: Ptr<StoreDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32_data_view_element(
        &self,
        node: Ptr<StoreInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_data_view_element(
        &self,
        node: Ptr<StoreDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32_context_cell(
        &self,
        node: Ptr<StoreInt32ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_float64_context_cell(
        &self,
        node: Ptr<StoreFloat64ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_handle_no_heap_writes_interrupt(
        &self,
        node: Ptr<HandleNoHeapWritesInterrupt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_reduce_interrupt_budget_for_return(
        &self,
        node: Ptr<ReduceInterruptBudgetForReturn>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        match node.value_input().node().is_tdz_hole() {
            Tribool::True => self.throw_and_truncate(
                ThrowFunction::ThrowAccessedUninitializedVariable,
                self.reducer.get_constant(node.name().base.base),
            ),
            Tribool::False => {
                // Not the hole; removing.
                self.remove_current_node()
            }
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(
        &self,
        node: Ptr<ThrowSuperNotCalledIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        match node.value_input().node().is_tdz_hole() {
            Tribool::True => self.throw_and_truncate(ThrowFunction::ThrowSuperNotCalled, Ptr::null()),
            Tribool::False => {
                // Not the hole; removing.
                self.remove_current_node()
            }
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(
        &self,
        node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        match node.value_input().node().is_tdz_hole() {
            Tribool::True => {
                // It is the hole; removing.
                self.remove_current_node()
            }
            Tribool::False => self.throw_and_truncate(ThrowFunction::ThrowSuperAlreadyCalledError, Ptr::null()),
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_if_not_callable(
        &self,
        node: Ptr<ThrowIfNotCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw_if_not_super_constructor(
        &self,
        node: Ptr<ThrowIfNotSuperConstructor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_continuation_preserved_embedder_data(
        &self,
        node: Ptr<SetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_fulfill_promise(
        &self,
        node: Ptr<FulfillPromise>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_and_store_array_element(
        &self,
        node: Ptr<TransitionAndStoreArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_identity(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult {
        // If a non-eager inlined function returns a tagged value, the call is
        // substituted with an Identity. The node is then removed from the graph here.
        // All references to it will be removed in this graph optimizer pass, except
        // frame state uses. The forwarding use can thus only be dropped once it is
        // certain that no frame state references this Identity, which is done lazily
        // at the end of the pass.
        //
        // TODO(b/542023485): This is only needed because use counts are an
        // overapproximation. Once they are exact, this can simply return Continue
        // and let dead node elimination sweep the Identity once its use count reaches
        // zero, which makes the deferral below unnecessary.
        self.removed_identities.push_back_copy(node.p());
        ProcessResult::Remove
    }

    pub unsafe fn visit_allocation_block(
        &self,
        node: Ptr<AllocationBlock>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_arguments_elements(
        &self,
        node: Ptr<ArgumentsElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_arguments_length(
        &self,
        node: Ptr<ArgumentsLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_rest_length(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut target = node.target_input().node();
        let target_function = self.reducer.try_get_constant::<JSFunction, _>(target, Ptr::null());
        if !target_function.has_value() {
            return ProcessResult::Continue;
        }
        // Don't inline call_function stub across native contexts.
        if heap_refs::ne(
            Ptr::to(&mut target_function.arrow()).arrow().native_context(self.broker()).base.base.base,
            self.broker().target_native_context().base.base.base,
        ) {
            return ProcessResult::Continue;
        }
        let mut shared = Ptr::to(&mut target_function.arrow()).arrow().shared(self.broker());
        if is_class_constructor(shared.kind()) {
            // If we have a class constructor, we should raise an exception.
            return self.throw_and_truncate(ThrowFunction::ThrowConstructorNonCallableError, target);
        }
        // Do not reduce calls to functions with break points.
        if shared.has_break_info(self.broker()) {
            return ProcessResult::Continue;
        }
        // Call's varargs slots are [receiver, arg0, arg1, ...]; CallKnownBuiltin
        // pulls receiver into a fixed input slot.
        if node.cast::<VarargsNodeTMixinCall>().num_args() < 1 {
            return ProcessResult::Continue;
        }
        let receiver = node.cast::<VarargsNodeTMixinCall>().arg(0).node();
        let positional_arg_count = node.cast::<VarargsNodeTMixinCall>().num_args().wrapping_sub(1);
        // Receiver conversion: CallKnownBuiltin expects a pre-converted receiver.
        // For native or strict callees, no conversion is needed. For sloppy
        // callees, kNullOrUndefined receivers are replaced by the global proxy;
        // otherwise we emit a runtime ConvertReceiver. Already-known JSReceivers
        // pass through unchanged.
        if receiver.is_any_hole_constant() {
            return self.abort_and_truncate(AbortReason::Unreachable);
        }
        let receiver_mode = node.receiver_mode();
        let converted_receiver_result = self.reducer.get_convert_receiver(shared, receiver, receiver_mode);
        if converted_receiver_result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if !converted_receiver_result.is_done_with_value() {
            return ProcessResult::Continue;
        }
        let mut converted_receiver = converted_receiver_result.value();
        let mut context =
            self.reducer.get_constant(Ptr::to(&mut target_function.arrow()).arrow().context(self.broker()).base.base);
        let mut new_target = self.reducer.get_root_constant(RootIndex::UndefinedValue).cast::<ValueNode>();
        if shared.has_builtin_id() {
            let mut builtin_id = shared.builtin_id();
            if MaglevGraphBuilder::is_reducible_builtin(builtin_id) {
                rt::object!(args = CallArguments::construct_from_call(node));
                let reduction = self.reducer.try_reduce_builtin(
                    builtin_id,
                    node.context_input().node(),
                    target_function.deref(),
                    args,
                    node.feedback(),
                );
                if reduction.is_done_with_abort() {
                    return ProcessResult::TruncateBlock;
                }
                if reduction.is_done_with_value() {
                    if self.is_tracing() {
                        rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
                        t.shl_2(TraceColor::DarkGreen)
                            .shl_i8::<10>(Ptr::new(rt::literal(b"Reducing \0")))
                            .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())))
                            .shl_i8::<5>(Ptr::new(rt::literal(b" to \0")))
                            .shl_3(Builtins::name(builtin_id));
                    }
                    return self.replace_with(reduction.value());
                }
                let input_count = (positional_arg_count as usize).wrapping_add(FIXED_INPUT_COUNT_4);
                let new_call = self
                    .reducer
                    .add_new_node_usize_value_node::<CallKnownBuiltin, Ptr<Builtin>, JSDispatchHandle, _, _, _, _, _>(
                        input_count,
                        move |call: Ptr<CallKnownBuiltin>| -> ReduceResult {
                            for i in 0..positional_arg_count {
                                call.cast::<VarargsNodeTMixinCallKnownBuiltin>().set_arg::<{ FIXED_INPUT_COUNT_4 }>(
                                    i,
                                    node.cast::<VarargsNodeTMixinCall>().arg(i + 1).node(),
                                );
                            }
                            ReduceResult::done()
                        },
                        builtin_id.p(),
                        Ptr::to(&mut Ptr::to(&mut target_function.arrow()).arrow().dispatch_handle()),
                        shared.p(),
                        target.p(),
                        context.p(),
                        converted_receiver.p(),
                        new_target.p(),
                        node.feedback(),
                    );
                rt::dcheck!(new_call.base.is_done_with_value());
                if self.is_tracing() {
                    rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
                    t.shl_2(TraceColor::DarkGreen)
                        .shl_i8::<11>(Ptr::new(rt::literal(b"Promoting \0")))
                        .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())))
                        .shl_i8::<22>(Ptr::new(rt::literal(b" to CallKnownBuiltin(\0")))
                        .shl_3(Builtins::name(builtin_id))
                        .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
                }
                return self.replace_with(new_call.value());
            }
        }
        // Promote to CallKnownJSFunction.
        let new_call = self.reducer.build_call_known_js_function(
            Ptr::to(&mut target_function.arrow()).arrow().dispatch_handle(),
            shared,
            target,
            context,
            converted_receiver,
            new_target,
            positional_arg_count,
            rt::function_ref!(move |i: i32| ReduceResult::done_with_node(
                node.cast::<VarargsNodeTMixinCall>().arg(i.wrapping_add(1)).node().cast()
            )),
            node.feedback(),
        );
        rt::dcheck!(new_call.base.is_done_with_value());
        let mut new_call_node = (*new_call.value()).cast_mut::<CallKnownJSFunction>();
        let mut feedback_cell = Ptr::to(&mut target_function.arrow()).arrow().raw_feedback_cell(self.broker());
        if !feedback_cell.feedback_vector(self.broker()).to_bool() {
            return self.replace_with(new_call_node.cast());
        }
        // TODO(victorgomes): Should we propagate call frequency from feedback?
        let call_frequency: f32 = 1.0;
        let mut current_unit: Ptr<MaglevCompilationUnit> = Ptr::null();
        if new_call_node
            .cast::<NodeTMixin<NodeTMixin<ValueNode, CallKnownJSFunction>, CallKnownJSFunction>>()
            .properties::<CallKnownJSFunction>()
            .can_lazy_deopt()
        {
            current_unit = new_call_node.lazy_deopt_info_mut().top_frame_mut().get_compilation_unit();
        }
        // Create and push MaglevCallSiteInfo
        // TODO(victorgomes): Investigate if we can avoid this copy.
        let arguments = self
            .reducer
            .zone()
            .allocate_vector::<Ptr<ValueNode>>(node.cast::<VarargsNodeTMixinCall>().num_args() as usize);
        *arguments.index(0).m() = converted_receiver;
        let mut i: i32 = 1;
        while i < node.cast::<VarargsNodeTMixinCall>().num_args() {
            *arguments.index(i as usize).m() = node.cast::<VarargsNodeTMixinCall>().arg(i).node();
            i += 1;
        }
        if !self.reducer.can_inline_call(
            current_unit,
            shared,
            feedback_cell,
            call_frequency,
            arguments,
            new_call_node.use_repr_hints(),
        ) {
            return self.replace_with(new_call_node.cast());
        }
        let mut catch_details = CatchBlockDetails::new();
        if node.exception_handler_info_mut().has_exception_handler() {
            let depth: i32 = if node.exception_handler_info_mut().should_lazy_deopt() {
                0
            } else {
                node.exception_handler_info_mut().depth().wrapping_add(1)
            };
            catch_details = CatchBlockDetails {
                ref_: node.exception_handler_info_mut().catch_block_ref_address(),
                handler_builder: Ptr::null(),
                exception_handler_was_used: !node.exception_handler_info_mut().should_lazy_deopt(),
                block_already_exists: true,
                deopt_frame_distance: depth,
            };
        }
        let mut bytecode_length = shared.get_bytecode_array(self.broker()).length();
        let mut score =
            ((call_frequency / bytecode_length as f32) as f64 * if self.loop_depth > 0 { 1.5 } else { 1.0 }) as f32;
        let is_small_function =
            bytecode_length < self.reducer.graph().compilation_info().flags().max_eager_inlined_bytecode;
        rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, call_aspects = (*self.known_node_aspects()).clone());
        *call_aspects.virtual_objects_mut().m() =
            new_call_node.lazy_deopt_info_mut().top_frame_mut().get_virtual_objects();
        // loop_effects
        // unobserved_context_slot_stores
        // peeled_iteration_count
        // is_eager_inline
        let call_site: Ptr<MaglevCallSiteInfo> = {
            rt::temp!(t, MaglevCallerDetails);
            self.reducer.zone().make_with_args_maglev_call_site_info(
                {
                    let v = t.p();
                    v.m().arguments = vector_of_vector(arguments);
                    v.m().deopt_frame = new_call_node.lazy_deopt_info_mut().top_frame_mut();
                    v.m().known_node_aspects = unique_ptr::new_move(call_aspects.p());
                    v.m().loop_effects = Ptr::null();
                    v.unobserved_context_slot_stores.construct(self.reducer.zone(), 0);
                    v.m().catch_block = catch_details;
                    v.m().loop_depth = self.loop_depth;
                    v.m().peeled_iteration_count = 0;
                    v.m().is_eager_inline = false;
                    v.m().is_small_function = is_small_function;
                    v.m().call_frequency = call_frequency;
                    v.m().parent_inlining_tree_debug_info = self.reducer.graph().inlining_tree_debug_info();
                    t.live()
                },
                new_call_node.p(),
                feedback_cell.p(),
                score.p(),
                bytecode_length.p(),
            )
        };
        self.reducer.push_inline_candidate(call_site);
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<11>(Ptr::new(rt::literal(b"Promoting \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())))
                .shl_i8::<24>(Ptr::new(rt::literal(b" to CallKnownJSFunction\0")));
        }
        self.replace_with(new_call_node.cast())
    }

    pub unsafe fn visit_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        match node.builtin() {
            builtin::InstanceOf => {
                // DCHECK_EQ(node->input_count(), 3);
                let object = node.input_node_mut(0);
                let callable = node.input_node_mut(1);
                let context = node.input_node_mut(2);
                let callable_cst =
                    callable.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                if !callable_cst.is_null() {
                    if callable_cst.object().is_js_object() {
                        replace_and_return_if_done!(
                            self,
                            self.reducer.try_build_fast_instance_of(
                                context,
                                object,
                                callable_cst.object().as_js_object(),
                                Ptr::null(),
                                MAX_BOUND_FUNCTION_DEPTH
                            )
                        );
                    }
                }
            }
            builtin::OrdinaryHasInstance => {
                // DCHECK_EQ(node->input_count(), 3);
                let callable = node.input_node_mut(0);
                let object = node.input_node_mut(1);
                let context = node.input_node_mut(2);
                let callable_cst =
                    callable.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                if !callable_cst.is_null() {
                    if callable_cst.object().is_js_object() {
                        replace_and_return_if_done!(
                            self,
                            self.reducer.try_build_fast_ordinary_has_instance(
                                context,
                                object,
                                callable_cst.object().as_js_object(),
                                Ptr::null(),
                                MAX_BOUND_FUNCTION_DEPTH
                            )
                        );
                    }
                }
            }
            _ => {}
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_forward_varargs(
        &self,
        node: Ptr<CallForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct_forward_varargs(
        &self,
        node: Ptr<ConstructForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_runtime(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_with_spread(
        &self,
        node: Ptr<CallWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_api_function(
        &self,
        node: Ptr<CallKnownApiFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if !node.new_target_input().node().is_undefined_value()
            && node.shared_function_info().object().construct_as_builtin()
        {
            // The invariant of such builtin targets is that the return value is a
            // JSReceiver. Set the type accordingly here.
            let _cmp = !matches!(
                self.known_node_aspects().ensure_type(self.broker(), node.cast(), node_type::JS_RECEIVER, Ptr::null()),
                EnsureTypeResult::Contradiction
            );
            rt::check!(_cmp, v8_fatal, c"known_node_aspects().EnsureType(broker(), node, NodeType::kJSReceiver) != EnsureTypeResult::kContradiction");
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let target = node.target_input().node();
        let target_function = self.reducer.try_get_constant::<JSFunction, _>(target, Ptr::null());
        if !target_function.has_value() {
            return ProcessResult::Continue;
        }
        rt::object!(args = CallArguments::construct_from_call_known_builtin(node));
        let reduction = self.reducer.try_reduce_builtin(
            node.builtin_id(),
            node.context_input().node(),
            target_function.deref(),
            args,
            node.feedback_source(),
        );
        if !reduction.is_done() {
            return ProcessResult::Continue;
        }
        if reduction.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        rt::dcheck!(reduction.is_done_with_value());
        if self.is_tracing() {
            rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
            t.shl_2(TraceColor::DarkGreen)
                .shl_i8::<10>(Ptr::new(rt::literal(b"Reducing \0")))
                .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())))
                .shl_i8::<10>(Ptr::new(rt::literal(b" builtin \0")))
                .shl_3(Builtins::name(node.builtin_id()));
        }
        self.replace_with(reduction.value())
    }

    pub unsafe fn visit_returned_value(&self, node: Ptr<ReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_self(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_construct_result(
        &self,
        node: Ptr<CheckConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Consider optimizing other cases, too.
        if node.construct_result_input().node().is_undefined_value() {
            return self.replace_with(node.implicit_receiver_input().node());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_derived_construct_result(
        &self,
        node: Ptr<CheckDerivedConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct_with_spread(
        &self,
        node: Ptr<ConstructWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_convert_receiver(
        &self,
        node: Ptr<ConvertReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_convert_hole_to_undefined(
        &self,
        node: Ptr<ConvertHoleToUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_array_literal(
        &self,
        node: Ptr<CreateArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_shallow_array_literal(
        &self,
        node: Ptr<CreateShallowArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_object_literal(
        &self,
        node: Ptr<CreateObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_shallow_object_literal(
        &self,
        node: Ptr<CreateShallowObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_function_context(
        &self,
        node: Ptr<CreateFunctionContext>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_closure(&self, node: Ptr<CreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_fast_create_closure(
        &self,
        node: Ptr<FastCreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_regexp_literal(
        &self,
        node: Ptr<CreateRegExpLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_delete_property(
        &self,
        node: Ptr<DeleteProperty>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_extend_properties_backing_store(
        &self,
        node: Ptr<ExtendPropertiesBackingStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_inlined_allocation(
        &self,
        node: Ptr<InlinedAllocation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_for_in_prepare(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_for_in_next(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generator_restore_register(
        &self,
        node: Ptr<GeneratorRestoreRegister>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_iterator(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_second_returned_value(
        &self,
        node: Ptr<GetSecondReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_template_object(
        &self,
        node: Ptr<GetTemplateObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_has_in_prototype_chain(
        &self,
        node: Ptr<HasInPrototypeChain>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let prototype = self.reducer.try_get_constant_heap_object(
            NodeBase::input_node_mut(&*node, HasInPrototypeChain::PROTOTYPE_INDEX),
            Ptr::null(),
        );
        if prototype.to_bool() {
            replace_and_return_if_done!(
                self,
                self.reducer.try_build_fast_has_in_prototype_chain(
                    NodeBase::input_node_mut(&*node, HasInPrototypeChain::OBJECT_INDEX),
                    prototype.deref()
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_initial_value(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        // Set the type for the `this` register in sloppy mode.
        let unit = self.reducer.graph().compilation_info().toplevel_compilation_unit();
        if node.source().eq(Register::from_parameter_index(0)) && is_sloppy(unit.shared_function_info().language_mode())
        {
            rt::dcheck!(unit.shared_function_info().is_user_java_script());
            let node_info = self.known_node_aspects().get_or_create_info_for(self.broker(), node.cast());
            node_info.intersect_type(node_type::JS_RECEIVER);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if (*node).offset() as usize == offset_of!(HeapObject, map) {
            let constant = self.reducer.try_get_constant_heap_object(node.input_node_mut(0), Ptr::null());
            if constant.to_bool() {
                let map = Ptr::to(&mut constant.arrow()).arrow().map(self.broker());
                if map.is_stable() {
                    self.broker().dependencies().depend_on_stable_map(map);
                    return self.replace_with(self.reducer.get_constant(map.base.base));
                }
            }
        }
        if (*node).offset() as usize == offset_of!(JSFunction, feedback_cell) {
            let input = node
                .input_node_mut(0)
                .try_cast_mut::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>();
            if !input.is_null() {
                return self.replace_with(self.reducer.get_constant(input.feedback_cell().base.base));
            }
            let input =
                node.input_node_mut(0).try_cast_mut::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>();
            if !input.is_null() {
                return self.replace_with(self.reducer.get_constant(input.feedback_cell().base.base));
            }
        }
        if (*node).offset() as usize == offset_of!(JSFunction, context) {
            let input = node
                .input_node_mut(0)
                .try_cast_mut::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>();
            if !input.is_null() {
                return self.replace_with(input.context_input().node());
            }
            let input =
                node.input_node_mut(0).try_cast_mut::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>();
            if !input.is_null() {
                return self.replace_with(input.context_input().node());
            }
        }
        if !node.property_key().is_none() {
            replace_and_return_if_done_2!(
                self,
                self.known_node_aspects().try_find_loaded_property_with_constness(
                    node.value_input().node(),
                    node.property_key(),
                    node.constness()
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_load_context_slot_load_context_slot_no_cells(node)
    }

    pub unsafe fn visit_load_context_slot(
        &self,
        node: Ptr<LoadContextSlot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_load_context_slot_load_context_slot(node)
    }

    pub unsafe fn visit_load_float64(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_int32(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(node.index_input().node());
        if cst.to_bool() {
            replace_and_return_if_done!(
                self,
                self.reducer.try_build_load_fixed_array_element_constant_index(
                    node.elements_input().node(),
                    *cst.value_mut(),
                    node.load_type()
                )
            );
        }
        let cached = self
            .known_node_aspects()
            .try_find_tagged_keyed_property(node.elements_input().node(), node.index_input().node());
        if !cached.is_null() {
            if cached != node && cached.load_type() == node.load_type() {
                return self.replace_with(cached.base.base.base.base.p());
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(node.index_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_holey_fixed_double_array_element(
        &self,
        node: Ptr<LoadHoleyFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            self,
            self.reducer.abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(node.index_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_int32_data_view_element(
        &self,
        node: Ptr<LoadInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_uint32_data_view_element(
        &self,
        node: Ptr<LoadUint32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_data_view_element(
        &self,
        node: Ptr<LoadDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_typed_array_length(
        &self,
        node: Ptr<LoadTypedArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if !is_rab_gsab_typed_array_elements_kind(node.elements_kind()) {
            let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
                PropertyConstness::Mutable
            } else {
                PropertyConstness::Const
            };
            replace_and_return_if_done_2!(
                self,
                self.known_node_aspects().try_find_loaded_property_with_constness(
                    node.value_input().node(),
                    PropertyKey::typed_array_length(),
                    constness
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_data_view_byte_length(
        &self,
        node: Ptr<LoadDataViewByteLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        replace_and_return_if_done_2!(
            self,
            self.known_node_aspects().try_find_loaded_property_with_constness(
                node.value_input().node(),
                PropertyKey::array_buffer_view_byte_length(),
                constness
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_data_view_data_pointer(
        &self,
        node: Ptr<LoadDataViewDataPointer>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let constness: PropertyConstness = if V8_FLAGS.track_array_buffer_views.to_value() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        replace_and_return_if_done_2!(
            self,
            self.known_node_aspects().try_find_loaded_property_with_constness(
                node.value_input().node(),
                PropertyKey::array_buffer_view_data_pointer(),
                constness
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_signed_int_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_unsigned_int_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_typed_array_element(
        &self,
        node: Ptr<LoadDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_signed_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_unsigned_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_constant_typed_array_element(
        &self,
        node: Ptr<LoadDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_enum_cache_length(
        &self,
        node: Ptr<LoadEnumCacheLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_global(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_named_generic(
        &self,
        node: Ptr<LoadNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_dictionary_field(
        &self,
        node: Ptr<LoadDictionaryField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_named_from_super_generic(
        &self,
        node: Ptr<LoadNamedFromSuperGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_named_generic(
        &self,
        node: Ptr<SetNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_define_named_own_generic(
        &self,
        node: Ptr<DefineNamedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_in_array_literal_generic(
        &self,
        node: Ptr<StoreInArrayLiteralGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_global(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_keyed_generic(
        &self,
        node: Ptr<GetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_keyed_generic(
        &self,
        node: Ptr<SetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_define_keyed_own_generic(
        &self,
        node: Ptr<DefineKeyedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_register_input(&self, node: Ptr<RegisterInput>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            if Smi::is_valid(*cst.value_mut()) {
                return self.replace_with(self.reducer.get_int32_constant(*cst.value_mut()).cast());
            }
        }
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if Range::smi().contains_range(*range.deref_mut()) {
                return self.replace_with(NodeBase::input_node_mut(&*node, 0));
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_int32(
        &self,
        node: Ptr<CheckedSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if Range::smi().contains_range(*range.deref_mut()) {
                return self.replace_with_initializer_list::<UnsafeSmiTagInt32, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }, UnsafeSmiTagInt32>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0)]));
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_uint32(
        &self,
        node: Ptr<CheckedSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_int_ptr(
        &self,
        node: Ptr<CheckedSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_int32(
        &self,
        node: Ptr<UnsafeSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_float64(
        &self,
        node: Ptr<UnsafeSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_holey_float64(
        &self,
        node: Ptr<UnsafeSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_uint32(
        &self,
        node: Ptr<UnsafeSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_int_ptr(
        &self,
        node: Ptr<UnsafeSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_internalized_string(
        &self,
        node: Ptr<CheckedInternalizedString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_object_to_index(
        &self,
        node: Ptr<CheckedObjectToIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.get_untagged_value_with_representation(
                NodeBase::input_node_mut(&*node, 0),
                UseRepresentation::Int32,
                optional_2::new()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int32_to_uint32(
        &self,
        node: Ptr<CheckedInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let constant = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if constant.to_bool() {
            return if *constant.deref_mut() >= 0 {
                self.replace_with(self.reducer.get_uint32_constant(*constant.deref_mut()).cast())
            } else {
                self.deopt_and_truncate(DeoptimizeReason::NotUint32)
            };
        }
        // A non-negative int32 value converts to uint32 without deopting.
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if range.arrow_mut_2().min().has_value() && *(*Ptr::to(&mut range.arrow_mut_2().min())).deref_move() >= 0 {
                let source = Self::try_get_uint32_source(NodeBase::input_node_mut(&*node, 0));
                if !source.is_null() {
                    return self.replace_with(source);
                }
                return self.replace_with_initializer_list::<UnsafeInt32ToUint32, { NodeBase::OPCODE_OF_UNSAFE_INT32_TO_UINT32 as u16 }, UnsafeInt32ToUint32>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0)]));
            }
        }
        if NodeBase::input_node_mut(&*node, 0).is::<{ NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32 as u16 }>() {
            return self.replace_with(NodeBase::input_node_mut(&*node, 0).input_node_mut(0));
        }
        ProcessResult::Continue
    }

    /// If {node}, which isn't negative, is a conversion of a uint32, returns the
    /// latter.
    pub unsafe fn try_get_uint32_source(node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        if node.is::<{ NodeBase::OPCODE_OF_CHECKED_UINT32_TO_INT32 as u16 }>()
            || node.is::<{ NodeBase::OPCODE_OF_TRUNCATE_UINT32_TO_INT32 as u16 }>()
        {
            return node.input_node_mut(0);
        }
        Ptr::null()
    }

    pub unsafe fn visit_unsafe_int32_to_uint32(
        &self,
        node: Ptr<UnsafeInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let constant = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if constant.to_bool() {
            return self.replace_with(self.reducer.get_uint32_constant(*constant.deref_mut()).cast());
        }
        let source = Self::try_get_uint32_source(NodeBase::input_node_mut(&*node, 0));
        if !source.is_null() {
            return self.replace_with(source);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_uint32_to_int32(
        &self,
        node: Ptr<CheckedUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = NodeBase::input_node_mut(&*node, 0);
        if input.is::<{ NodeBase::OPCODE_OF_CHECKED_INT32_TO_UINT32 as u16 }>() {
            return self.replace_with(input.input_node_mut(0));
        }
        // A uint32 value that provably fits in int32 converts without deopting.
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            if range.arrow_mut_2().is_int32() {
                return self.replace_with_initializer_list::<TruncateUint32ToInt32, { NodeBase::OPCODE_OF_TRUNCATE_UINT32_TO_INT32 as u16 }, TruncateUint32ToInt32>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0)]));
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int_ptr_to_int32(
        &self,
        node: Ptr<CheckedIntPtrToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int_ptr_to_uint32(
        &self,
        node: Ptr<CheckedIntPtrToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int32_to_float64(
        &self,
        node: Ptr<ChangeInt32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int32_to_holey_float64(
        &self,
        node: Ptr<ChangeInt32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_uint32_to_float64(
        &self,
        node: Ptr<ChangeUint32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_uint32_to_holey_float64(
        &self,
        node: Ptr<ChangeUint32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int_ptr_to_float64(
        &self,
        node: Ptr<ChangeIntPtrToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_int32(
        &self,
        node: Ptr<CheckedFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_uint32(
        &self,
        node: Ptr<CheckedFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_uint32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_uint32_to_int32(
        &self,
        node: Ptr<TruncateUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_float64_to_int32(
        &self,
        node: Ptr<TruncateFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_float64_to_int32(
        &self,
        node: Ptr<UnsafeFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_uint8_clamped(
        &self,
        node: Ptr<Int32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_to_uint8_clamped(
        &self,
        node: Ptr<Uint32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_uint8_clamped(
        &self,
        node: Ptr<Float64ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_uint8_clamped(
        &self,
        node: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_number(&self, node: Ptr<Int32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult {
        if !matches!(node.conversion_mode(), NumberConversionMode::ForceHeapNumber) {
            replace_and_return_if_done_2!(self, self.try_smi_tag::<UnsafeSmiTagInt32, { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32 as u16 }>(node.value_input()));
        }
        self.register_untagged_alternative::<{ ValueRepresentation::Int32 as u8 }>(node.base.base.base.base.p());
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_to_number(
        &self,
        node: Ptr<Uint32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // No untagged alternative slot for uint32, so nothing to register.
        replace_and_return_if_done_2!(self, self.try_smi_tag::<UnsafeSmiTagUint32, { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_UINT32 as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32 as u16 }>(node.value_input()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_to_number(
        &self,
        node: Ptr<IntPtrToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // No untagged alternative slot for intptr, so nothing to register.
        replace_and_return_if_done_2!(self, self.try_smi_tag::<UnsafeSmiTagIntPtr, { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT_PTR as u16 }, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT_PTR as u16 }, { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR as u16 }>(node.value_input()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_count_leading_zeros(
        &self,
        node: Ptr<Int32CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_int32_count_leading_zeros(NodeBase::input_node_mut(&*node, 0))
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_count_leading_zeros(
        &self,
        node: Ptr<TaggedCountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_count_leading_zeros(
        &self,
        node: Ptr<Float64CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_float64_count_leading_zeros(NodeBase::input_node_mut(&*node, 0))
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_to_boolean(
        &self,
        node: Ptr<IntPtrToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_tagged(
        &self,
        node: Ptr<Float64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.register_untagged_alternative::<{ ValueRepresentation::Float64 as u8 }>(node.base.base.base.base.p());
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_to_tagged(
        &self,
        node: Ptr<HoleyFloat64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.register_untagged_alternative::<{ ValueRepresentation::HoleyFloat64 as u8 }>(node.base.base.base.base.p());
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_float64(
        &self,
        node: Ptr<CheckedSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_holey_float64(
        &self,
        node: Ptr<CheckedSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_untag(
        &self,
        node: Ptr<UnsafeSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            NodeBase::input_node_mut(&*node, 0),
            UseRepresentation::Int32,
            optional_2::<u32>::new(),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_to_int32(
        &self,
        node: Ptr<CheckedNumberToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            NodeBase::input_node_mut(&*node, 0),
            UseRepresentation::Int32,
            optional_2::<u32>::new(),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::TruncatedInt32,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::Float64,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_to_float64(
        &self,
        node: Ptr<UnsafeNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            NodeBase::input_node_mut(&*node, 0),
            UseRepresentation::Float64,
            optional_2::from_value(node_type::NUMBER),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::HoleyFloat64,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::TruncatedInt32,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        if self.reducer.check_type(node.input_node_mut(0), node.assumed_input_type(), Ptr::null()) {
            return self.overwrite_with(Opcode::TruncateUnsafeNumberOrOddballToInt32);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::Float64,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        if self.reducer.check_type(node.input_node_mut(0), node.assumed_input_type(), Ptr::null()) {
            return self.overwrite_with(Opcode::UnsafeNumberOrOddballToFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let res = self.get_untagged_value_with_representation(
            node.input_node_mut(0),
            UseRepresentation::HoleyFloat64,
            optional_2::from_value(node.assumed_input_type()),
        );
        if is_done_with_value(res) {
            return self.replace_with(value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        // DCHECK(is_fail(res));
        if self.reducer.check_type(node.input_node_mut(0), node.assumed_input_type(), Ptr::null()) {
            return self.overwrite_with(Opcode::UnsafeNumberOrOddballToHoleyFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_untag(
        &self,
        node: Ptr<CheckedSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let constant = NodeBase::input_node_mut(&*node, 0)
            .try_cast_mut::<SmiConstant, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>();
        if !constant.is_null() {
            return self.replace_with(self.reducer.get_int32_constant(constant.value().value()).cast());
        }
        // TODO(b/496266449): The current optimization is unsound, since the input of
        // this node could flow to a StoreTaggedFieldNoWriteBarrier, which expects a
        // Smi, not a Smi-sized number, which could be a HeapNumber.
        // Re-enable this optimization once we add a Smi value representation.

        // MaybeReduceResult maybe_input = get_untagged_value_with_representation(
        //     node->input_node(0), UseRepresentation::kInt32, {});
        // if (maybe_input.is_done_with_value()) {
        //   ValueNode* input = maybe_input.value();
        //   if (smi_values_are31_bits()) {
        //     // When the graph builder introduced the CheckedSmiUntag, it also
        //     recorded
        //     // in the alternatives that its input was a known Smi from this point
        //     on.
        //     // This information could have been later used to avoid Smi checks when
        //     // using this input in contexts that require Smis (like storing the
        //     length
        //     // of an array for instance). We can thus bypass the CheckedSmiUntag,
        //     but
        //     // still need to keep a CheckSmi.
        //     // TODO(dmercadier): during graph building, record whether the
        //     "CheckSmi"
        //     // part of CheckSmiUntag is useful or not.
        //     ReduceResult result = reducer.BuildCheckedSmiSizedInt32(input);
        //     CHECK(result.is_done());
        //   }
        //   return replace_with(input);
        // } else if (maybe_input.is_done_with_abort()) {
        //   return ProcessResult::TruncateBlock;
        // }
        // DCHECK(maybe_input.is_fail());
        if self.reducer.check_type(NodeBase::input_node_mut(&*node, 0), node_type::SMI, Ptr::null()) {
            return self.overwrite_with(Opcode::UnsafeSmiUntag);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_to_float64(
        &self,
        node: Ptr<CheckedNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let maybe_alt = self.get_untagged_value_with_representation(
            NodeBase::input_node_mut(&*node, 0),
            UseRepresentation::Float64,
            optional_2::from_value(node_type::NUMBER),
        );
        if maybe_alt.is_done_with_value() {
            let alt = maybe_alt.value();
            // If the alternative check is weaker then the current node, then
            // we should not elide it.
            // TODO(victorgomes): consider having a to_number alternative?
            if !alt.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>()
                && !alt.is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>()
            {
                return self.replace_with(alt);
            }
        } else if maybe_alt.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if self.reducer.check_type(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER, Ptr::null()) {
            return self.overwrite_with(Opcode::UnsafeNumberToFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_float64(
        &self,
        node: Ptr<CheckedHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_holey_float64_to_float64(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_float64_to_holey_float64(
        &self,
        node: Ptr<UnsafeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        // A reduction can have replaced the input with one that carries the hole or
        // undefined NaN since the widen was chosen, and widening those would give
        // them back their meaning.
        if node.value_input().node().may_be_hole_or_undefined_nan() {
            return self.overwrite_with(Opcode::ChangeFloat64ToHoleyFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_silenced_float64(
        &self,
        node: Ptr<Float64ToSilencedFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_float64_to_holey_float64(
        &self,
        node: Ptr<ChangeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_is_undefined_or_hole(
        &self,
        node: Ptr<HoleyFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_logical_not(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_logical_not(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_pending_message(
        &self,
        node: Ptr<SetPendingMessage>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_at(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_equal(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_length(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_reduce_string_length(node.string_input().node()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_index_of(&self, node: Ptr<StringIndexOf>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_locale_compare_intl(
        &self,
        node: Ptr<StringLocaleCompareIntl>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Lowered to an inline ASCII fast path by Turboshaft (see
        // MachineLoweringReducer::REDUCE(StringLocaleCompareIntl)).
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_concat(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_cons_string_map(&self, node: Ptr<ConsStringMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unwrap_string_wrapper(
        &self,
        node: Ptr<UnwrapStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_boolean(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_to_boolean(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_to_boolean_flip(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_allocate_elements_array(
        &self,
        node: Ptr<AllocateElementsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_equal(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_not_equal(
        &self,
        node: Ptr<TaggedNotEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_instance_of(
        &self,
        node: Ptr<TestInstanceOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_build_fast_instance_of_with_feedback(
                node.context_input().node(),
                node.object_input().node(),
                node.callable_input().node(),
                *node.feedback()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_undetectable(
        &self,
        node: Ptr<TestUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_test_undetectable(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_type_of(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_test_type_of(node.input_node_mut(0), node.literal()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_name(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_number_or_numeric(
        &self,
        node: Ptr<ToNumberOrNumeric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_object(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_string(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_string(&self, node: Ptr<Int32ToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_number_to_string(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_string(
        &self,
        node: Ptr<Float64ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_number_to_string(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_smi_to_string(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_number_to_string(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_number_to_string(
        &self,
        node: Ptr<NumberToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(self, self.reducer.try_fold_number_to_string(NodeBase::input_node_mut(&*node, 0)));
        ProcessResult::Continue
    }

    pub unsafe fn visit_update_js_array_length(
        &self,
        node: Ptr<UpdateJSArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let length = node.length_input().node();
        let index = node.index_input().node();
        let result = self.reducer.try_fold_int32_condition(AssertCondition::UnsignedLessThan, index, length);
        if result.to_bool() {
            if *result.value_mut() {
                return self.replace_with(length);
            }
        }
        let r_index = self.get_range(index);
        let r_length = self.get_range(length);
        if r_index.to_bool_2() && r_length.to_bool_2() {
            let result = try_fold_compare_with_ranges(
                AssertCondition::UnsignedLessThan,
                *r_index.deref_2(),
                *r_length.deref_2(),
            );
            if result.to_bool() {
                if *result.value() {
                    return self.replace_with(length);
                }
            }
            if r_index.is_uint32() && r_length.is_uint32() && self.is_known_less_than(index, length) {
                return self.replace_with(length);
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_continuation_preserved_embedder_data(
        &self,
        node: Ptr<GetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_constant(
        &self,
        node: Ptr<Float64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_heap_constant(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_constant(
        &self,
        node: Ptr<HoleyFloat64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_constant(&self, node: Ptr<Int32Constant>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_constant(
        &self,
        node: Ptr<IntPtrConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_root_constant(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_smi_constant(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_index_constant(
        &self,
        node: Ptr<TaggedIndexConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_trusted_constant(
        &self,
        node: Ptr<TrustedConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_constant(
        &self,
        node: Ptr<Uint32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_abs_with_overflow(
        &self,
        node: Ptr<Int32AbsWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_increment(
        &self,
        node: Ptr<Int32Increment>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_decrement(
        &self,
        node: Ptr<Int32Decrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_add(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_subtract(&self, node: Ptr<Int32Subtract>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply(&self, node: Ptr<Int32Multiply>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a CheckInt32Condition
        // which needs an eager deopt point. We need to propagate this information.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply_overflown_bits(
        &self,
        node: Ptr<Int32MultiplyOverflownBits>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::Add as u8 }>(node.base.base.base.base.base.p())
        );
        let lhs_range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if lhs_range.to_bool_2() {
            let rhs_range = self.get_range(NodeBase::input_node_mut(&*node, 1));
            if rhs_range.to_bool_2() {
                if Range::add(*lhs_range.deref_mut(), *rhs_range.deref_mut()).is_int32() {
                    return self.replace_with_initializer_list_2::<Int32Add, { NodeBase::OPCODE_OF_INT32_ADD as u16 }, { Operation::Add as u8 }>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0), NodeBase::input_node_mut(&*node, 1)]));
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::Subtract as u8 }>(node.base.base.base.base.base.p())
        );
        let lhs_range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if lhs_range.to_bool_2() {
            let rhs_range = self.get_range(NodeBase::input_node_mut(&*node, 1));
            if rhs_range.to_bool_2() {
                if Range::sub(*lhs_range.deref_mut(), *rhs_range.deref_mut()).is_int32() {
                    return self.replace_with_initializer_list_2::<Int32Subtract, { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 }, { Operation::Subtract as u8 }>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0), NodeBase::input_node_mut(&*node, 1)]));
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply_with_overflow(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::Multiply as u8 }>(node.base.base.base.base.base.p())
        );
        let lhs_range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if lhs_range.to_bool_2() {
            let rhs_range = self.get_range(NodeBase::input_node_mut(&*node, 1));
            if rhs_range.to_bool_2() {
                if Range::mul(*lhs_range.deref_mut(), *rhs_range.deref_mut()).is_int32() {
                    let lhs_can_be_zero = le(Ptr::to(&mut lhs_range.arrow_mut_2().min()), Ptr::to(&mut 0))
                        && ge_isize(Ptr::to(&mut lhs_range.arrow_mut_2().max()), Ptr::to(&mut 0));
                    let rhs_can_be_zero = le(Ptr::to(&mut rhs_range.arrow_mut_2().min()), Ptr::to(&mut 0))
                        && ge_isize(Ptr::to(&mut rhs_range.arrow_mut_2().max()), Ptr::to(&mut 0));
                    let lhs_can_be_neg = lt_isize(Ptr::to(&mut lhs_range.arrow_mut_2().min()), Ptr::to(&mut 0));
                    let rhs_can_be_neg = lt_isize(Ptr::to(&mut rhs_range.arrow_mut_2().min()), Ptr::to(&mut 0));
                    let can_be_neg_zero = (lhs_can_be_zero && rhs_can_be_neg) || (rhs_can_be_zero && lhs_can_be_neg);
                    if !can_be_neg_zero {
                        return self.replace_with_initializer_list_2::<Int32Multiply, { NodeBase::OPCODE_OF_INT32_MULTIPLY as u16 }, { Operation::Multiply as u8 }>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0), NodeBase::input_node_mut(&*node, 1)]));
                    }
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_divide_with_overflow(
        &self,
        node: Ptr<Int32DivideWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::Divide as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_modulus_with_overflow(
        &self,
        node: Ptr<Int32ModulusWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::Modulus as u8 }>(node.base.base.base.base.base.p())
        );
        // x % (2^k) == x & (2^k - 1) for x >= 0, and neither the minus-zero nor
        // the zero-divisor deopt can fire. The result of % follows the sign of the
        // dividend, so a negative divisor of the same magnitude reduces the same way.
        let rhs_cst = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 1));
        if rhs_cst.to_bool() {
            let abs_rhs: isize =
                if *rhs_cst.deref_mut() < 0 { -(*rhs_cst.deref_mut() as isize) } else { *rhs_cst.deref_mut() as isize };
            if is_power_of_two_isize(abs_rhs) {
                let lhs_range = self.get_range(NodeBase::input_node_mut(&*node, 0));
                if lhs_range.to_bool_2() {
                    if lhs_range.arrow_mut_2().is_int32()
                        && *(*Ptr::to(&mut lhs_range.arrow_mut_2().min())).deref_move() >= 0
                    {
                        return self.replace_with_initializer_list_2::<Int32BitwiseAnd, { NodeBase::OPCODE_OF_INT32_BITWISE_AND as u16 }, { Operation::BitwiseAnd as u8 }>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0), self.reducer.get_int32_constant((abs_rhs - 1) as i32).cast()]));
                    }
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::BitwiseAnd as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::BitwiseOr as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::BitwiseXor as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::ShiftLeft as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation::<{ Operation::ShiftRight as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(self.try_fold_int32_operation_shift_right_logical(node.base.base.base.base.p()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_not(
        &self,
        node: Ptr<Int32BitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation_2::<{ Operation::BitwiseNot as u8 }>(node.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_negate_with_overflow(
        &self,
        node: Ptr<Int32NegateWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation_2::<{ Operation::Negate as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_increment_with_overflow(
        &self,
        node: Ptr<Int32IncrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation_2::<{ Operation::Increment as u8 }>(node.base.base.base.base.base.p())
        );
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            // TODO(victorgomes): We should actually DCHECK(is_int32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if range.arrow_mut_2().is_int32() && *(*Ptr::to(&mut range.arrow_mut_2().max())).deref_move() != 2147483647
            {
                return self.replace_with_initializer_list::<Int32Increment, { NodeBase::OPCODE_OF_INT32_INCREMENT as u16 }, Int32Unary<Int32Increment, { Operation::Increment as u8 }>>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0)]));
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_decrement_with_overflow(
        &self,
        node: Ptr<Int32DecrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_int32_operation_2::<{ Operation::Decrement as u8 }>(node.base.base.base.base.base.p())
        );
        let range = self.get_range(NodeBase::input_node_mut(&*node, 0));
        if range.to_bool_2() {
            // TODO(victorgomes): We should actually DCHECK(is_int32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if range.arrow_mut_2().is_int32()
                && *(*Ptr::to(&mut range.arrow_mut_2().min())).deref_move() != (-2147483647i32 - 1) as isize
            {
                return self.replace_with_initializer_list::<Int32Decrement, { NodeBase::OPCODE_OF_INT32_DECREMENT as u16 }, Int32Unary<Int32Decrement, { Operation::Decrement as u8 }>>(initializer_list::of(&[NodeBase::input_node_mut(&*node, 0)]));
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_compare(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let result = self.reducer.try_fold_int32_compare_operation(
            node.operation(),
            NodeBase::input_node_mut(&*node, 0),
            NodeBase::input_node_mut(&*node, 1),
        );
        if result.to_bool() {
            return self.replace_with(self.reducer.get_boolean_constant(*result.value_mut()).cast());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_boolean(
        &self,
        node: Ptr<Int32ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(NodeBase::input_node_mut(&*node, 0));
        if cst.to_bool() {
            let value = *cst.value_mut() != 0;
            return self
                .replace_with(self.reducer.get_boolean_constant(if node.flip() { !value } else { value }).cast());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_abs(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult {
        let cst =
            self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            return self.replace_with(
                self.reducer.get_float64_constant(abs_f64(cst.value_mut().get_scalar())).base.base.base.base.p(),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_add(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Add as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Subtract as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Multiply as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_divide(&self, node: Ptr<Float64Divide>, state: Ptr<ProcessingState>) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Divide as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_exponentiate(
        &self,
        node: Ptr<Float64Exponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Exponentiate as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_modulus(
        &self,
        node: Ptr<Float64Modulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        return_if_success!(
            self.try_fold_float64_operation::<{ Operation::Modulus as u8 }>(node.base.base.base.base.base.p())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_negate(&self, node: Ptr<Float64Negate>, state: Ptr<ProcessingState>) -> ProcessResult {
        return_if_success!(self.try_fold_float64_operation_negate(node.base.base.base.base.p()));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_round_to_float32(
        &self,
        node: Ptr<Float64RoundToFloat32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_float64_constant(node.value_input().node(), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let value = cst.value_mut().get_scalar() as f32;
            return self.replace_with(self.reducer.get_float64_constant(value as f64).base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_round(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult {
        let cst = self.reducer.try_get_float64_constant(node.input_node_mut(0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let mut value = cst.value_mut().get_scalar();
            match node.kind() {
                Float64RoundKind::Floor => {
                    value = rt::math::floor(value);
                }
                Float64RoundKind::Ceil => {
                    value = rt::math::ceil(value);
                }
                Float64RoundKind::Trunc => {
                    value = rt::math::trunc(value);
                }
                Float64RoundKind::Nearest => return ProcessResult::Continue,
            }
            return self.replace_with(self.reducer.get_float64_constant(value).base.base.base.base.p());
        }
        ProcessResult::Continue
    }

    /// If the doubles {lhs} and {rhs} are both conversions of an int32, or a constant
    /// with such a value, then comparing the int32s has the same result.
    pub unsafe fn try_get_compared_int32s(
        &self,
        lhs: Ptr<ValueNode>,
        rhs: Ptr<ValueNode>,
    ) -> optional<pair<Ptr<ValueNode>, Ptr<ValueNode>>, OptionalMoveBaseValueNodePair> {
        let get_int32 = move |node: Ptr<ValueNode>| -> Ptr<ValueNode> {
            let conversion =
                node.try_cast_mut::<ChangeInt32ToFloat64, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>();
            if !conversion.is_null() {
                return NodeBase::input_node_mut(&*conversion, 0);
            }
            let constant = self.reducer.try_get_float64_constant(node, node_type::NUMBER);
            if constant.to_bool() {
                let value = constant.arrow_mut().get_scalar();
                // This is also true for -0, which is equal to 0 in all comparisons.
                if value == fast_i2_d(double_to_int32(value)) {
                    return self.reducer.get_int32_constant(double_to_int32(value)).cast();
                }
            }
            Ptr::null()
        };
        let left: Ptr<ValueNode> = get_int32(lhs);
        if left.is_null() {
            return optional::new();
        }
        let right: Ptr<ValueNode> = get_int32(rhs);
        if right.is_null() {
            return optional::new();
        }
        optional::<pair<Ptr<ValueNode>, Ptr<ValueNode>>, OptionalMoveBaseValueNodePair>::from_value(pair::with_u1(
            left, right,
        ))
    }

    pub unsafe fn visit_float64_compare(
        &self,
        node: Ptr<Float64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let result = self.reducer.try_fold_float64_compare_operation(
            node.operation(),
            NodeBase::input_node_mut(&*node, 0),
            NodeBase::input_node_mut(&*node, 1),
        );
        if result.to_bool() {
            return self.replace_with(self.reducer.get_boolean_constant(*result.value_mut()).cast());
        }
        let int32s =
            self.try_get_compared_int32s(NodeBase::input_node_mut(&*node, 0), NodeBase::input_node_mut(&*node, 1));
        if int32s.to_bool() {
            return self.replace_with(self.reducer.add_new_node_no_input_conversion_operation::<Int32Compare, { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_INT32_COMPARE as u16 }, { NodeBase::OPCODE_OF_INT32_COMPARE as u16 }, { ADD_EXPRESSION_OP_INT32_COMPARE as u16 }>(initializer_list::of(&[int32s.arrow_mut().first, int32s.arrow_mut().second]), Ptr::to(&mut node.operation())).cast());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_same_value(
        &self,
        node: Ptr<Float64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let left = self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER);
        if !left.to_bool() {
            return ProcessResult::Continue;
        }
        let right = self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 1), node_type::NUMBER);
        if !right.to_bool() {
            return ProcessResult::Continue;
        }
        self.replace_with(
            self.reducer
                .get_boolean_constant(Object::same_number_value(
                    left.arrow_mut().get_scalar(),
                    right.arrow_mut().get_scalar(),
                ))
                .cast(),
        )
    }

    pub unsafe fn visit_float64_to_boolean(
        &self,
        node: Ptr<Float64ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst =
            self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let value = cst.value_mut().get_scalar();
            let boolean_value = value != 0.0 && !isnan_f64(value);
            return self.replace_with(
                self.reducer.get_boolean_constant(if node.flip() { !boolean_value } else { boolean_value }).cast(),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_min(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_float64_min(node.left_input().node(), node.right_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_max(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_float64_max(node.left_input().node(), node.right_input().node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_ieee754_unary(
        &self,
        node: Ptr<Float64Ieee754Unary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_float64_ieee754_unary(node.ieee_function(), node.input_node_mut(0))
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_ieee754_binary(
        &self,
        node: Ptr<Float64Ieee754Binary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            self,
            self.reducer.try_fold_float64_ieee754_binary(
                node.ieee_function(),
                node.input_node_mut(0),
                node.input_node_mut(1)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_sqrt(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let cst =
            self.reducer.try_get_float64_constant(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            return self.replace_with(
                self.reducer.get_float64_constant(rt::math::sqrt(cst.value_mut().get_scalar())).base.base.base.base.p(),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_increment(
        &self,
        node: Ptr<CheckedSmiIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_decrement(
        &self,
        node: Ptr<CheckedSmiDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_add(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_binary_operation(
        &self,
        node: Ptr<BigIntBinaryOperation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_compare(&self, node: Ptr<BigIntCompare>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_negate(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_subtract(
        &self,
        node: Ptr<GenericSubtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_multiply(
        &self,
        node: Ptr<GenericMultiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_divide(&self, node: Ptr<GenericDivide>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_modulus(
        &self,
        node: Ptr<GenericModulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_exponentiate(
        &self,
        node: Ptr<GenericExponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_and(
        &self,
        node: Ptr<GenericBitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_or(
        &self,
        node: Ptr<GenericBitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_xor(
        &self,
        node: Ptr<GenericBitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_left(
        &self,
        node: Ptr<GenericShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_right(
        &self,
        node: Ptr<GenericShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_right_logical(
        &self,
        node: Ptr<GenericShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_not(
        &self,
        node: Ptr<GenericBitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_negate(&self, node: Ptr<GenericNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_increment(
        &self,
        node: Ptr<GenericIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_decrement(
        &self,
        node: Ptr<GenericDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_equal(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_strict_equal(
        &self,
        node: Ptr<GenericStrictEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_less_than(
        &self,
        node: Ptr<GenericLessThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_less_than_or_equal(
        &self,
        node: Ptr<GenericLessThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_greater_than(
        &self,
        node: Ptr<GenericGreaterThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_greater_than_or_equal(
        &self,
        node: Ptr<GenericGreaterThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_builtin_string_from_char_code(
        &self,
        node: Ptr<BuiltinStringFromCharCode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_fast_array_elements(
        &self,
        node: Ptr<CreateFastArrayElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_new_cons_string(&self, node: Ptr<NewConsString>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_map_prototype_get(
        &self,
        node: Ptr<MapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_map_prototype_get_int32_key(
        &self,
        node: Ptr<MapPrototypeGetInt32Key>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_prototype_has(
        &self,
        node: Ptr<SetPrototypeHas>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_weak_map_prototype_get(
        &self,
        node: Ptr<WeakMapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_slice(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_substring(
        &self,
        node: Ptr<StringSubstring>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_object_is_array(&self, node: Ptr<ObjectIsArray>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_process_wasm_argument(
        &self,
        p1: Ptr<ProcessWasmArgument>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Identity node used to carry an eager deopt frame state for JS-to-Wasm
        // wrapper inlining (crbug.com/493307329). No optimization needed.
        ProcessResult::Continue
    }

    pub unsafe fn visit_abort(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_trap(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_return(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_deopt(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_switch(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_smi(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        let input = node.input_node_mut(0);
        if input.is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), true);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_root_constant(
        &self,
        node: Ptr<BranchIfRootConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = node.input_node_mut(0);
        if input.is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>() {
            let match_ = (*input).cast_mut::<RootConstant>().index() == node.root_index();
            self.fold_branch(state.block(), node.base.base.base.base.p(), match_);
            return ProcessResult::Revisit;
        }
        if matches!(node.root_index(), RootIndex::TrueValue) || matches!(node.root_index(), RootIndex::FalseValue) {
            let result = self.try_branch_on_comparison(
                node.base.base.base.base.p(),
                input,
                matches!(node.root_index(), RootIndex::TrueValue),
            );
            if result.to_bool() {
                return *result.deref_mut();
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_to_boolean_true(
        &self,
        node: Ptr<BranchIfToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = node.input_node_mut(0);
        if is_constant_node(input.opcode()) {
            if input.is_any_hole_constant() {
                return self.abort_block(state.block(), AbortReason::Unreachable);
            }
            let condition = from_constant_to_bool(self.reducer.local_isolate(), input);
            self.fold_branch(state.block(), node.base.base.base.base.p(), condition);
            return ProcessResult::Revisit;
        }
        if node_type_is(self.reducer.get_type(input), node_type::BOOLEAN, NodeTypeIsVariant::AllowNone) {
            return self.replace_branch::<BranchIfRootConstant, _>(
                node.base.base.base.base.p(),
                node.if_true(),
                node.if_false(),
                initializer_list::of(&[input]),
                Ptr::to(&mut RootIndex::TrueValue),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_to_boolean_true(
        &self,
        node: Ptr<BranchIfInt32ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(node.condition_input().node());
        if cst.to_bool() {
            let condition_value = *cst.value_mut() != 0;
            self.fold_branch(state.block(), node.base.base.base.base.p(), condition_value);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_bitwise_and_non_zero(
        &self,
        node: Ptr<BranchIfInt32BitwiseAndNonZero>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int32_constant(node.value_input().node());
        if cst.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), (*cst.value_mut() & node.mask()) != 0);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int_ptr_to_boolean_true(
        &self,
        node: Ptr<BranchIfIntPtrToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_int_ptr_constant(node.input_node_mut(0));
        if cst.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *cst.value_mut() != 0);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_float64_constant(node.condition_input().node(), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let value = cst.value_mut().get_scalar();
            let condition_value = value != 0.0 && !isnan_f64(value);
            self.fold_branch(state.block(), node.base.base.base.base.p(), condition_value);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_holey_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst =
            self.reducer.try_get_holey_float64_constant(node.condition_input().node(), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            let result: bool = if cst.value_mut().is_undefined_or_hole_nan() {
                false
            } else {
                let value = cst.value_mut().get_scalar();
                value != 0.0 && !isnan_f64(value)
            };
            self.fold_branch(state.block(), node.base.base.base.base.p(), result);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_is_undefined_or_hole(
        &self,
        node: Ptr<BranchIfFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_holey_float64_constant(node.input_node_mut(0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), cst.value_mut().is_undefined_or_hole_nan());
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_is_hole(
        &self,
        node: Ptr<BranchIfFloat64IsHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst = self.reducer.try_get_holey_float64_constant(node.input_node_mut(0), node_type::NUMBER_OR_ODDBALL);
        if cst.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), cst.value_mut().is_undefined_or_hole_nan());
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_reference_equal(
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let left = node.input_node_mut(0);
        let right = node.input_node_mut(1);
        if left == right {
            self.fold_branch(state.block(), node.base.base.base.base.p(), true);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_typed_array_bounds(
        &self,
        node: Ptr<BranchIfTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(mrcvtl): We could try to fold this if index and length are constant.
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_compare(
        &self,
        node: Ptr<BranchIfInt32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let result = self.reducer.try_fold_int32_compare_operation(
            node.operation(),
            node.input_node_mut(0),
            node.input_node_mut(1),
        );
        if result.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
            return ProcessResult::Revisit;
        }
        let r1 = self.get_range(node.input_node_mut(0));
        let r2 = self.get_range(node.input_node_mut(1));
        if r1.to_bool_2() && r2.to_bool_2() {
            let condition = assert_condition_from_operation(node.operation(), /* is_unsigned= */ false);
            let result = try_fold_compare_with_ranges(condition, *r1.deref_mut(), *r2.deref_mut());
            if result.to_bool() {
                self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
                return ProcessResult::Revisit;
            }
        }
        let result =
            self.try_fold_with_known_less_than(node.operation(), node.input_node_mut(0), node.input_node_mut(1));
        if result.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let result = self.reducer.try_fold_uint32_compare_operation(
            node.operation(),
            node.input_node_mut(0),
            node.input_node_mut(1),
        );
        if result.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
            return ProcessResult::Revisit;
        }
        let r1 = self.get_range(node.input_node_mut(0));
        let r2 = self.get_range(node.input_node_mut(1));
        if r1.to_bool_2() && r2.to_bool_2() {
            let condition = assert_condition_from_operation(node.operation(), /* is_unsigned= */ true);
            let result = try_fold_compare_with_ranges(condition, *r1.deref_mut(), *r2.deref_mut());
            if result.to_bool() {
                self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
                return ProcessResult::Revisit;
            }
        }
        let result =
            self.try_fold_with_known_less_than(node.operation(), node.input_node_mut(0), node.input_node_mut(1));
        if result.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_compare(
        &self,
        node: Ptr<BranchIfFloat64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let result = self.reducer.try_fold_float64_compare_operation(
            node.operation(),
            node.input_node_mut(0),
            node.input_node_mut(1),
        );
        if result.to_bool() {
            self.fold_branch(state.block(), node.base.base.base.base.p(), *result.value_mut());
            return ProcessResult::Revisit;
        }
        let int32s = self.try_get_compared_int32s(node.input_node_mut(0), node.input_node_mut(1));
        if int32s.to_bool() {
            return self.replace_branch::<BranchIfInt32Compare, _>(
                node.base.base.base.base.p(),
                node.if_true(),
                node.if_false(),
                initializer_list::of(&[int32s.arrow_mut().first, int32s.arrow_mut().second]),
                Ptr::to(&mut node.operation()),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_undefined_or_null(
        &self,
        node: Ptr<BranchIfUndefinedOrNull>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = node.input_node_mut(0);
        let cst = self.reducer.try_get_constant_heap_object(input, Ptr::null());
        if cst.to_bool() {
            let match_ =
                Ptr::to(&mut cst.arrow()).arrow().is_undefined() || (*Ptr::to(&mut cst.arrow()).arrow()).is_null();
            self.fold_branch(state.block(), node.base.base.base.base.p(), match_);
            return ProcessResult::Revisit;
        }
        if input.is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>() {
            let index = (*input).cast_mut::<RootConstant>().index();
            let match_ = matches!(index, RootIndex::UndefinedValue | RootIndex::NullValue);
            self.fold_branch(state.block(), node.base.base.base.base.p(), match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_undetectable(
        &self,
        node: Ptr<BranchIfUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = node.input_node_mut(0);
        let cst = self.reducer.try_get_constant_heap_object(input, Ptr::null());
        if cst.to_bool() {
            let match_ = Ptr::to(&mut cst.arrow()).arrow().map(self.broker()).is_undetectable();
            self.fold_branch(state.block(), node.base.base.base.base.p(), match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_js_receiver(
        &self,
        node: Ptr<BranchIfJSReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let input = node.input_node_mut(0);
        let cst = self.reducer.try_get_constant_heap_object(input, Ptr::null());
        if cst.to_bool() {
            let match_ = Ptr::to(&mut cst.arrow()).arrow().map(self.broker()).is_js_receiver_map();
            self.fold_branch(state.block(), node.base.base.base.base.p(), match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checkpointed_jump(
        &self,
        node: Ptr<CheckpointedJump>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_range_int32(
        &self,
        p1: Ptr<AssertRangeInt32>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_range_float64(
        &self,
        p1: Ptr<AssertRangeFloat64>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Don't do anything.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::input_node_mut(&*node, 0).is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>() {
            return self.replace_with(NodeBase::input_node_mut(&*node, 0).input_node_mut(0));
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_holey_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::input_node_mut(&*node, 0).is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>() {
            return self.replace_with(NodeBase::input_node_mut(&*node, 0).input_node_mut(0));
        }
        ProcessResult::Continue
    }

    /// TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    /// input as not been unwrapped.
    pub unsafe fn visit_truncate_checked_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::input_node_mut(&*node, 0).is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>() {
            return self.replace_with(NodeBase::input_node_mut(&*node, 0).input_node_mut(0));
        }
        if self.reducer.check_type(NodeBase::input_node_mut(&*node, 0), node_type::NUMBER, Ptr::null()) {
            return self.overwrite_with(Opcode::TruncateUnsafeNumberAsSafeIntToInt32);
        }
        ProcessResult::Continue
    }

    /// TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    /// input as not been unwrapped.
    pub unsafe fn visit_truncate_unsafe_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::input_node_mut(&*node, 0).is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>() {
            return self.replace_with(NodeBase::input_node_mut(&*node, 0).input_node_mut(0));
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        // We need to unwrap backedges of loop phis (since it's possible that they
        // weren't identities when the loop header was visited initially, but they
        // later became Identities while visiting the loop's body).
        let loop_header = node.target();
        if loop_header.has_phi() {
            let range = loop_header.phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                let mut i: i32 = 0;
                while i < phi.input_count() {
                    'next: {
                        let input = phi.input_mut(i).node();
                        if input.is_null() {
                            break 'next;
                        }
                        phi.change_input(i, input.unwrap_identities_mut());
                    }
                    i += 1;
                }
                begin.inc();
            }
        }
        self.m().loop_depth = self.loop_depth.wrapping_sub(1);
        ProcessResult::Continue
    }

    pub unsafe fn visit_dead_value(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DeadValues are unreachable, so we truncate the block now.
        self.abort_and_truncate(AbortReason::Unreachable)
    }

    pub unsafe fn visit_constant_gap_move(
        &self,
        node: Ptr<ConstantGapMove>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_gap_move(&self, node: Ptr<GapMove>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_int32_divide(&self, node: Ptr<Int32Divide>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_virtual_object(&self, node: Ptr<VirtualObject>, p2: Ptr<ProcessingState>) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }
}
