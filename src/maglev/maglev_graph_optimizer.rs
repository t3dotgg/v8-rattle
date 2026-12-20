// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-optimizer.cc, src/maglev/maglev-graph-optimizer.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapRange, __map_iterator, eq, ne};
use crate::lib::math::{abs_f64, isnan_f64};
use crate::lib::memory::unique_ptr;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseOpProperties, OptionalPendingSplice_2, OptionalStorageBasePendingSplice_2, optional,
    optional_2,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::tree::{TreeIteratorRange, TreeNodeRange};
use crate::lib::tuple::TupleRegisterDeoptFrame;
use crate::lib::utility::swap_ref_6;
use crate::src::base::discriminated_union::DiscriminatedUnionFrameType;
use crate::src::base::functional::function_ref::FunctionRef_7;
use crate::src::base::logging::{check, check_2, check_not_null, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::vector_of_value_node;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{VariableMode, is_sloppy};
use crate::src::common::operation::Operation;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::heap_refs;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, BytecodeArrayRef, FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef,
    SharedFunctionInfoRef, eq_object_ref,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::bits::is_power_of_two_isize;
use crate::src::copies::base::logging::cmp_ne_impl_ensure_type_result;
use crate::src::copies::lib::optional::{ge_isize, le, lt_isize};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_graph_builder;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{
    AttachExceptionHandlerInfo, Bind, CanEagerDeopt, CatchBlockDetails, GetDeoptFrameForEagerDeopt,
    GetDeoptFrameForLazyDeopt, Goto, IsTracing, MaglevCallSiteInfo, MaglevCallerDetails, MaglevGraphBuilder,
    MarkPossibleSideEffect,
};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_interpreter_frame_state::{
    InterpreterFrameState, LoopEffects, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    Abort, Allocate, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertCondition,
    AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType,
    BasicBlockRef, BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode, BranchIfFloat64Compare,
    BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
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
    ConstructForwardVarargs, ConstructInvokeStubFrameData, ConstructWithSpread, Construct_3, ControlNode,
    ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure, CreateFastArrayElements,
    CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral,
    CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric, DefineNamedOwnGeneric,
    DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EnsureWritableFastElements, ExceptionHandlerInfo,
    ExtendPropertiesBackingStore, FIXED_INPUT_COUNT_2, FIXED_INPUT_COUNT_4, FastCreateClosure, Float64Abs, Float64Add,
    Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate,
    Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate,
    Float64Round, Float64RoundKind, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt,
    Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged,
    Float64ToUint8Clamped, ForInNext, ForInPrepare, FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation, Input,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BinaryNode, Int32BitwiseAnd, Int32BitwiseNot,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement,
    Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, Int32Unary,
    IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, KInputRepresentations, KInputRepresentations_2,
    LazyDeoptInfo, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer,
    LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement,
    LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal,
    LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, Maps, MaybeAssigned, MaybeGrowFastElements, MigrateMapIfNeeded,
    NewConsString, Node, NodeBase, NodeTMixinCallKnownJSFunction, NumberConversionMode, NumberToString, ObjectIsArray,
    Offset, OpProperties, Opcode, OverwriteWith, Phi, ProcessWasmArgument, PropertyKey, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetCheckType, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage,
    SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayElementT,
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
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, UseRepresentation, VALUE_INDEX, ValueNode, ValueRepresentation,
    VarargsNodeTMixinCall, VarargsNodeTMixinCallKnownBuiltin, VirtualObject, VirtualObjectList, WeakMapPrototypeGet,
    from_constant_to_bool, is_constant_node,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32, ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR,
    ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32, AlternativeNodes, EnsureTypeResult, KnownMapsMerger, KnownNodeAspects,
    KnownNodeAspectsDeleter, NodeInfo,
};
use crate::src::maglev::maglev_node_type::{NodeType, NodeTypeIsVariant, node_type, node_type_is};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT32, ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT_PTR,
    ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_UINT32, BasicBlockPosition, CallArguments,
    MAX_BOUND_FUNCTION_DEPTH, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope,
    MaglevReducerMaglevGraphOptimizer, MaybeReduceResult, PendingSplice, ReduceResult, SubgraphBaseLabel,
    SubgraphBaseMaglevGraphOptimizer, UseReprHintRecording, get_value_or_abort_2,
};
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, Tracer};
use crate::src::numbers::conversions::is_smi_double;
use crate::src::objects::elements_kind::is_rab_gsab_typed_array_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::MAX_LENGTH;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{ZoneMap, ZoneUnorderedMapNodePtrValueNode, ZoneVector, ZoneVectorI32PairNode};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizer {
    pub reducer: MaglevReducerMaglevGraphOptimizer,
    pub kna_processor: *mut RecomputeKnownNodeAspectsProcessor,
    pub ranges: *mut NodeRanges,
    pub loop_depth: i32,
    /// Range analysis doesn't support changing/updating a range in the middle of
    /// the block, it only records entry/exit block ranges. We use a separate map
    /// for refinements done in the middle of the block.
    pub block_range_refinements: ZoneMap<*mut ValueNode, Range>,
    /// Identities removed from the graph, whose forwarding use is dropped in
    /// PostProcessGraph. See visit_identity.
    pub removed_identities: ZoneVector<*mut Identity>,
    pub current_node: *mut NodeBase,
}

impl MaglevGraphOptimizer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <ZoneMap<*mut ValueNode, Range>>::destroy(&raw mut (*this).block_range_refinements);
        MaglevReducerMaglevGraphOptimizer::destroy(&raw mut (*this).reducer);
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_transition_elements_kind_or_check_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_compare(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_add(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_add(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_already_loaded_map(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_maps_with_already_loaded_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_tag_int_ptr(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_maybe_grow_fast_elements(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_divide_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_bigint_binary_operation(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_set_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_set_continuation_preserved_embedder_data(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_get_iterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_get_iterator(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_less_than_or_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_float64_is_hole(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_to_boolean_true(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_tagged_field(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_assert_int32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assert_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assume_map(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assume_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_uint32_constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_uint32_constant(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_int32_compare(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_unsigned_int_typed_array_element(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_float64_ieee754_unary(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_load_global(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_global(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_strict_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_unsigned_int_constant_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_abs_with_overflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_abs_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_uint8_clamped(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_number_or_oddball_to_uint8_clamped(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_construct_forward_varargs(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_holey_float64_as_safe_int_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_js_receiver_or_null_or_undefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_js_receiver_or_null_or_undefined(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_dead(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_symbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_symbol(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_not_hole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_not_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_tagged_equal(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_tagged_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_float64_is_undefined_or_hole(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_context_slot_(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_context_slot(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_generator_store(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_generator_store(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_change_int_ptr_to_float64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_int_ptr_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_value_equals_int32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_value_equals_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_tag_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_maps_with_migration_and_deopt(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_known_js_function(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_check_derived_construct_result(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_constant_gap_move(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_constant_gap_move(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_throw_reference_error_if_tdz_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_untag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_untag(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_int32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_int32(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_uint32_to_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_handle_no_heap_writes_interrupt(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_number_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_double_constant_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_int_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_int_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_trap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_trap(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_smi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_closure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_closure(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_object_is_array(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_allocation_block(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_float64_to_smi_sized_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_to_object(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_to_object(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_sqrt(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_value_equals_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_deopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_deopt(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_dynamic_value(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_dynamic_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_for_in_next(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_for_in_next(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_greater_than_or_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_heap_object(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_heap_object(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_homomorphic_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_function_context(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_to_silenced_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_root_constant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_root_constant(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_dead_value(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_dead_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_add_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_add(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_holey_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_store_fixed_holey_double_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_fast_array_elements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_fast_array_elements(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_bigint_negate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_bigint_negate(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_builtin_string_prototype_char_code_or_code_point_at(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_undetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_undetectable(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_call_with_spread(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_get_keyed_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_uint32_is_smi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_uint32_is_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_shift_right_logical(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_add(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_enum_cache_length(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_multiply_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_phi(this, node, state);
        let result = Self::visit_phi(this, node, state);
        Self::post_process_node_phi(this, node);
        result
    }

    #[inline]
    pub unsafe fn process_returned_value(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base, state);
        let result = Self::visit_returned_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_substring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_substring(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_extend_properties_backing_store(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_typed_array_bounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_typed_array_bounds(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_bitwise_and(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_named_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_boolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_to_boolean(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_subtract(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_update_js_array_length(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_convert_receiver(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_holey_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_decrement(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_migrate_map_if_needed(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_signed_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_signed_int_constant_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_holey_float64_to_tagged(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_change_int32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_int32_to_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_shift_right(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_string(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_concat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_concat(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_double_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_double_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_less_than(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_bitwise_or(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_convert_hole_to_undefined(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_builtin_string_from_char_code(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_throw(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_major_gc_for_compiler_testing(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_decrement(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_switch(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_set_keyed_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_get_second_returned_value(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_get_second_returned_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_register_input(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_register_input(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_shallow_array_literal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_greater_than(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_rest_length(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_rest_length(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_cons_string_map(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_cons_string_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_define_keyed_own_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_retain(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_retain(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_construct(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_maps(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_arguments_length(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_arguments_length(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_known_builtin(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_test_undetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_test_undetectable(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_modulus_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_count_leading_zeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_count_leading_zeros(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_bitwise_and(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_number_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unwrap_string_wrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unwrap_string_wrapper(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assert_range_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_int32_condition(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_to_tagged(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_float64_to_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_divide(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int_ptr_to_number(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_checked_number_as_safe_int_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_initial_value(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_initial_value(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_string_at(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_at(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_map(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_uint32_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_typed_array_bounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_typed_array_bounds(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_count_leading_zeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_count_leading_zeros(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_uint32_to_number(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_bitwise_or(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_int_ptr_is_smi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_int_ptr_is_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_call_known_api_function(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_context_slot_with_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_holey_float64_is_undefined_or_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_increment(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assert_peeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assert_peeled(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_checked_number_or_oddball_to_holey_float64(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_heap_constant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_heap_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_to_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_float64_context_cell(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_define_named_own_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_bitwise_not(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_dictionary_field(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_abort(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_weak_map_prototype_get(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_checked_number_or_oddball_to_float64(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_tag_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_uint32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_uint32_to_uint8_clamped(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_instance_type(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_slice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_slice(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_tag_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_shift_left(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_float64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_holey_float64_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_constant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int_ptr_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_subtract(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_unsafe_number_or_oddball_to_float64(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_uint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_int_ptr_to_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_internalized_string(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_internalized_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_value(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_negate_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_uint32_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_store_fixed_double_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_locale_compare_intl(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_holey_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_holey_fixed_double_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_fixed_double_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_construct_result(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_check_construct_result(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_function_entry_stack_check(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_sized_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_delete_property(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_delete_property(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_bitwise_xor(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_to_number(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_shift_right(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_change_float64_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_float64_to_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_float64_as_safe_int_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base, state);
        let result = Self::visit_assume_type(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_runtime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_runtime(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_to_string(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_to_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_typed_array_valid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_typed_array_valid(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_turbofan_static_assert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_turbofan_static_assert(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_float64_is_smi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_float64_is_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_speculate_safe_add(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_to_boolean_logical_not(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_to_boolean_logical_not(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_object_literal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_not_hole_or_undefined(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_holey_float64_not_hole_or_undefined(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_fixed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_smi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_smi(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_to_uint8_clamped(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_cache_indices_not_cleared(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_equal(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_holey_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_holey_float64_to_boolean_true(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_int32_to_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_get_template_object(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_uint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_tag_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_number_to_int32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_number_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_trusted_pointer_field_with_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_multiply(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_tagged_count_leading_zeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_tagged_count_leading_zeros(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_bitwise_xor(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_shift_left(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_arguments_elements(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_float64_to_boolean_true(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_tag_int_ptr(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_set_prototype_has(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_tag_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_named_from_super_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_transition_elements_kind(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_ensure_writable_fast_elements(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_gap_move(
        this: *mut Self,
        node: *mut GapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_gap_move(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_smi_context_cell(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_int32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_int_ptr_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_not_undefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_not_undefined(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_int32_to_boolean_true(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_fast_create_closure(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_increment(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_test_type_of(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_test_type_of(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_jump_loop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_jump_loop(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_unsafe_number_as_safe_int_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_self(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_self(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_allocate_elements_array(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_construct_with_spread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_construct_with_spread(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_subtract_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_double_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_double_typed_array_element(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_debug_break(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_debug_break(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_holey_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_truncate_uint32_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_unsafe_number_or_oddball_to_holey_float64(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_store_int32_data_view_element(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_int32_data_view_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_tagged_not_equal(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_tagged_not_equal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_smi_constant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_smi_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply_overflown_bits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_multiply_overflown_bits(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_for_in_prepare(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_data_view_data_pointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_data_view_data_pointer(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_negate(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_abs(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_round_to_float32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_round_to_float32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_float64_same_value(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_float64_same_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_uint32_data_view_element(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_uint32_data_view_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_to_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_has_in_prototype_chain(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_decrement_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_forward_varargs(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_throw_super_not_called_if_tdz_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_trusted_constant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_trusted_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checkpointed_jump(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_increment_with_overflow(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_multiply(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_int_constant_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_logical_not(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_logical_not(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_to_number_or_numeric(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_load_context_slot_no_cells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_context_slot_no_cells(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_call_builtin(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_jump(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_holey_float64_to_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_string_or_oddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_string_or_oddball(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::<*mut NodeBase>::new(&raw mut (*this).current_node, node as *mut NodeBase));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_virtual_object(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_tagged_field_with_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_float64_compare(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_to_name(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_to_name(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_bigint_compare(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_double_constant_typed_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_is_smi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_holey_float64_is_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_reduce_interrupt_budget_for_loop(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_array_literal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_process_wasm_argument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_process_wasm_argument(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_holey_float64_constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_holey_float64_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_bitwise_and_non_zero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_int32_bitwise_and_non_zero(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_double_data_view_element(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_double_data_view_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_string_or_string_wrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_string_or_string_wrapper(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_data_view_byte_length(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_data_view_byte_length(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assert_escape_analysis_elided(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_divide(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_float64_ieee754_binary(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_check_detectable_callable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_detectable_callable(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_assert_range_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_subtract(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_to_uint8_clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_to_uint8_clamped(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_tag_holey_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_tagged_field_by_field_index(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_index_of(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_test_instance_of(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_uint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_tag_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_untag(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_throw_if_not_super_constructor(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_shallow_object_literal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_int_ptr_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_int_ptr_to_boolean_true(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_modulus(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_inlined_allocation(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_modulus(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_float64_round(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_tagged_field_no_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_max(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_equal(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_string_equal(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_float64_exponentiate(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_smi_tag_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_same_value(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_same_value(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_to_boolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_to_boolean(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_generator_restore_register(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_int32_context_cell(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_number_to_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_js_data_view_bounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_js_data_view_bounds(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_double_data_view_element(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_double_data_view_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_float64_to_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_call_with_array_like(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_int32_data_view_element(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_load_int32_data_view_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_holey_float64_to_smi_sized_int32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_fixed_array_element_no_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_multiply(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_map_prototype_get(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_identity(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_identity(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_truncate_checked_number_or_oddball_to_int32(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_int32_constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_int32_constant(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_maglev_type(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_exponentiate(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_compare(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_int32_divide(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_get_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_get_continuation_preserved_embedder_data(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_hole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_fixed_double_array_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_float64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_holey_float64_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_throw_super_already_called_if_not_tdz_hole(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_undefined_or_null(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_undefined_or_null(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_int32_is_smi(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_object_to_index(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_to_boolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_to_boolean(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_smi_increment(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_maps_with_migration(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_reference_equal(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_float64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_float64(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_new_cons_string(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_new_cons_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_truncate_unsafe_number_or_oddball_to_int32(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_return(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_return(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_root_constant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_root_constant(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_fulfill_promise(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_check_number(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_check_number(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_global(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_store_global(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_js_receiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_js_receiver(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_change_int32_to_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_change_int32_to_float64(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_map_prototype_get_int32_key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_map_prototype_get_int32_key(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_negate(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_set_named_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_unsafe_int32_to_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_shift_right_logical(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_generic_decrement(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_smi_to_string(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_smi_to_string(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_reduce_interrupt_budget_for_return(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_store_in_array_literal_generic(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_string_length(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_string_length(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_throw_if_not_callable(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_signed_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_signed_int_typed_array_element(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_create_regexp_literal(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_boolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int_ptr_to_boolean(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_set_pending_message(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_set_pending_message(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_transition_and_store_array_element(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_float64_min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_float64_min(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::visit_store_fixed_array_element_with_write_barrier(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, node as *mut Node, state);
        let result = Self::visit_load_typed_array_length(this, node, state);
        Self::post_process_node(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn process_tagged_index_constant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_tagged_index_constant(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_not(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_int32_bitwise_not(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_branch_if_uint32_compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::visit_branch_if_uint32_compare(this, node, state);
        Self::post_process_node_control_node(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification::<*mut NodeBase>::new(
            &raw mut (*this).current_node,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::unwrap_inputs(this);
        Self::pre_process_node(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::visit_checked_holey_float64_to_uint32(this, node, state);
        Self::post_process_node(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn is_tracing(this: *const Self) -> bool {
        (*V8_FLAGS.p()).trace_maglev_graph_optimizer.to_bool()
            && MaglevCompilationInfo::is_tracing_enabled(Graph::compilation_info(
                MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer),
            ))
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        RecomputeKnownNodeAspectsProcessor::known_node_aspects((*this).kna_processor)
    }

    #[inline]
    pub unsafe fn take_known_node_aspects(this: *mut Self) -> unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
        RecomputeKnownNodeAspectsProcessor::take_known_node_aspects((*this).kna_processor)
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        this: *mut Self,
        mut known_node_aspects: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        RecomputeKnownNodeAspectsProcessor::set_known_node_aspects(
            (*this).kna_processor,
            unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(&raw mut known_node_aspects),
        );
    }

    /// GetDeoptFrameForEagerDeopt can only clone an existing eager deopt frame, so
    /// reductions of nodes that don't have one must not emit eager deopting nodes.
    #[inline]
    pub unsafe fn can_eager_deopt(this: *const Self) -> bool {
        NodeBase::properties((*this).current_node).has_eager_deopt_info()
    }

    /// Called by the reducer for every node emitted while lowering. Such nodes
    /// (e.g. the specific call a generic call is reduced to) bypass
    /// PostProcessNode, so mirror its allocation-folding barrier here: a
    /// side-effecting node must stop folding into the current allocation block.
    #[inline]
    pub unsafe fn mark_possible_side_effect<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        MaglevReducerMaglevGraphOptimizer::clear_current_allocation_block(&raw mut (*this).reducer);
    }

    pub unsafe fn replace_with_initializer_list_2<NodeT: Copy, const N: u16, const M: u8>(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> ProcessResult
    where
        Int32BinaryNode<NodeT, M>: KInputRepresentations_2,
    {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!(NodeBase::cast::<ValueNode>(Self::current_node(this)), c"current_node()->Cast<ValueNode>()");
        let current_value = NodeBase::cast::<ValueNode>(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_i8::<17>(
                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                        TraceLogger::shl_i8::<11>(
                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                            rt::literal(b"Replacing \0"),
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    rt::literal(b" with a new node\0"),
                );
            }
        }
        NodeBase::clear_inputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::overwrite_with_2::<NodeT, N>(&raw mut (*current_value).base.base);
        let result = MaglevReducerMaglevGraphOptimizer::set_node_inputs_3::<NodeT, Int32BinaryNode<NodeT, M>>(
            &raw mut (*this).reducer,
            new_node,
            inputs,
        );
        if result.base.is_done_with_abort() {
            return Self::deopt_and_truncate(this, DeoptimizeReason::Unknown);
        }
        ProcessResult::Revisit
    }

    pub unsafe fn replace_with_initializer_list<NodeT: Copy, T: Copy>(
        this: *mut Self,
        inputs: initializer_list<*mut ValueNode>,
    ) -> ProcessResult
    where
        NodeBase: OverwriteWith<NodeT>,
        T: KInputRepresentations,
    {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!(NodeBase::cast::<ValueNode>(Self::current_node(this)), c"current_node()->Cast<ValueNode>()");
        let current_value = NodeBase::cast::<ValueNode>(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_i8::<17>(
                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                        TraceLogger::shl_i8::<11>(
                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                            rt::literal(b"Replacing \0"),
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    rt::literal(b" with a new node\0"),
                );
            }
        }
        NodeBase::clear_inputs(&raw mut (*current_value).base.base);
        let new_node = <NodeBase as OverwriteWith<NodeT>>::overwrite_with(&raw mut (*current_value).base.base);
        let result = MaglevReducerMaglevGraphOptimizer::set_node_inputs::<
            NodeT,
            { UseReprHintRecording::Record as i32 },
            T,
        >(&raw mut (*this).reducer, new_node, inputs);
        if result.base.is_done_with_abort() {
            return Self::deopt_and_truncate(this, DeoptimizeReason::Unknown);
        }
        ProcessResult::Revisit
    }

    pub unsafe fn try_smi_tag<NodeT: Copy, const N: u16, const M: u16, const K: u16>(
        this: *mut Self,
        input: Input,
    ) -> *mut ValueNode
    where
        NodeT: KInputRepresentations,
        NodeBase: Allocate<NodeT>,
    {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(&raw mut (*this).reducer, input.node());
        if cst.base.base.base.base.base.has_value() && Smi::is_valid::<i32>(*optional::<i32>::value_mut(&raw mut cst)) {
            return &raw mut (*MaglevReducerMaglevGraphOptimizer::get_smi_constant(
                &raw const (*this).reducer,
                *optional::<i32>::value_mut(&raw mut cst),
            ))
            .base
            .base
            .base
            .base;
        }
        let mut range = Self::get_range(this, input.node());
        if optional::<Range>::to_bool_2(&raw const range) {
            if (*optional::<Range>::arrow_mut(&raw mut range)).is_smi() {
                return MaglevReducerMaglevGraphOptimizer::add_new_node_no_input_conversion_5::<NodeT, N, M, K>(
                    &raw mut (*this).reducer,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[input.node()] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode;
            }
        }
        std::ptr::null_mut::<ValueNode>()
    }

    pub unsafe fn try_fold_int32_operation<const OPERATION: u8>(
        this: *mut Self,
        node: *mut ValueNode,
    ) -> optional<ProcessResult> {
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_binary_operation::<OPERATION>(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.is_done() {
            return optional::<ProcessResult>::new_process_result();
        }
        if result.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        let int32_result =
            MaglevReducerMaglevGraphOptimizer::get_int32(&raw mut (*this).reducer, result.value(), false);
        if int32_result.base.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        optional::from_v(Self::replace_with(this, int32_result.base.value()))
    }

    pub unsafe fn try_fold_int32_operation_2<const OPERATION: u8>(
        this: *mut Self,
        node: *mut ValueNode,
    ) -> optional<ProcessResult> {
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_unary_operation::<OPERATION>(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.is_done() {
            return optional::<ProcessResult>::new_process_result();
        }
        if result.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        let int32_result =
            MaglevReducerMaglevGraphOptimizer::get_int32(&raw mut (*this).reducer, result.value(), false);
        if int32_result.base.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        optional::from_v(Self::replace_with(this, int32_result.base.value()))
    }

    pub unsafe fn try_fold_float64_operation<const OPERATION: u8>(
        this: *mut Self,
        node: *mut ValueNode,
    ) -> optional<ProcessResult> {
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_float64_binary_operation_for_to_number::<OPERATION>(
            &raw mut (*this).reducer,
            node_type::NUMBER,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.is_done() {
            return optional::<ProcessResult>::new_process_result();
        }
        if result.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        let float64_result = MaglevReducerMaglevGraphOptimizer::get_float64(&raw mut (*this).reducer, result.value());
        if float64_result.base.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        optional::from_v(Self::replace_with(this, float64_result.base.value()))
    }

    pub unsafe fn process_load_context_slot<NodeT: Copy>(this: *mut Self, node: *mut NodeT) -> ProcessResult
    where
        NodeT: Offset + MaybeAssigned,
    {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_get_constant_context_value(
                &raw mut (*this).reducer,
                NodeBase::input_node(node as *mut NodeBase, 0),
                <NodeT as Offset>::offset(node),
                <NodeT as MaybeAssigned>::maybe_assigned(node),
                VariableMode::Var
            )
        );
        replace_and_return_if_done_2!(
            this,
            KnownNodeAspects::try_get_context_cached_value(
                Self::known_node_aspects(this),
                NodeBase::input_node(node as *mut NodeBase, 0),
                <NodeT as Offset>::offset(node),
                <NodeT as MaybeAssigned>::maybe_assigned(node)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        object_map: *mut ValueNode,
    ) -> ProcessResult
    where
        NodeT: Maps + SetCheckType,
    {
        let object = NodeBase::input_node(node as *mut NodeBase, 0);
        let mut merger = KnownMapsMerger::<ZoneCompactSet<MapRef>>::new(
            Self::broker(this),
            MaglevReducerMaglevGraphOptimizer::zone(&raw const (*this).reducer),
            <NodeT as Maps>::maps(node),
        );
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_check_maps_map_ref(
            &raw mut (*this).reducer,
            object,
            object_map,
            <NodeT as Maps>::maps(node),
            &raw mut merger,
        );
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return Self::remove_current_node(this);
        }
        let known_info =
            KnownNodeAspects::get_or_create_info_for(Self::known_node_aspects(this), Self::broker(this), object);
        <NodeT as SetCheckType>::set_check_type(
            node,
            MaglevReducerMaglevGraphOptimizer::get_check_type(NodeInfo::type_(known_info)),
        );
        if !KnownMapsMerger::<ZoneCompactSet<MapRef>>::update_known_node_aspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::deopt_and_truncate(this, DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    /// Records the untagged input of a tagging conversion as the matching
    /// untagged alternative of `tagged`, so a later untagging use can reuse it.
    pub unsafe fn register_untagged_alternative<const REPRESENTATION: u8>(this: *mut Self, tagged: *mut ValueNode) {
        let input = NodeBase::input_node(&raw mut (*tagged).base.base, 0);
        let alternative = NodeInfo::alternative_mut(KnownNodeAspects::get_or_create_info_for(
            Self::known_node_aspects(this),
            Self::broker(this),
            tagged,
        ));
        match ValueRepresentation::value_representation(REPRESENTATION) {
            ValueRepresentation::Int32 => {
                if AlternativeNodes::int32(alternative).is_null() {
                    AlternativeNodes::set_int32(alternative, input);
                }
            }
            ValueRepresentation::Float64 => {
                if AlternativeNodes::float64(alternative).is_null() {
                    AlternativeNodes::set_float64(alternative, input);
                }
            }
            ValueRepresentation::HoleyFloat64 => {
                if AlternativeNodes::holey_float64(alternative).is_null() {
                    AlternativeNodes::set_holey_float64(alternative, input);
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
    pub unsafe fn deopt_and_truncate(this: *mut Self, reason: DeoptimizeReason) -> ProcessResult {
        let result = MaglevReducerMaglevGraphOptimizer::emit_unconditional_deopt(&raw mut (*this).reducer, reason);
        check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn remove_check_or_deopt(this: *mut Self, passed: bool, reason: DeoptimizeReason) -> ProcessResult {
        if passed { Self::remove_current_node(this) } else { Self::deopt_and_truncate(this, reason) }
    }

    #[inline]
    pub unsafe fn throw_and_truncate(this: *mut Self, function: ThrowFunction, input: *mut ValueNode) -> ProcessResult {
        let result = MaglevReducerMaglevGraphOptimizer::emit_throw(&raw mut (*this).reducer, function, input);
        check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn abort_and_truncate(this: *mut Self, reason: AbortReason) -> ProcessResult {
        let result = MaglevReducerMaglevGraphOptimizer::build_abort(&raw mut (*this).reducer, reason);
        check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    #[inline]
    pub unsafe fn has_pending_splice(this: *const Self) -> bool {
        MaglevReducerMaglevGraphOptimizer::has_pending_splice(&raw const (*this).reducer)
    }

    #[inline]
    pub unsafe fn take_pending_splice(ret: *mut PendingSplice<Self>, this: *mut Self) {
        MaglevReducerMaglevGraphOptimizer::take_pending_splice(ret, &raw mut (*this).reducer);
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph {
        MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer)
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase {
        check_not_null!((*this).current_node, c"(current_node_) != nullptr");
        (*this).current_node
    }
}

impl rt::Destroy for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevGraphOptimizer) { MaglevGraphOptimizer::destroy(this) }
}

pub trait Process_12<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_2<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_3<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_7<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_4<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_11<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_5<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_6<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_10<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_9<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

pub trait Process_8<T>: Sized {
    unsafe fn process(this: *mut MaglevGraphOptimizer, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

impl Process_12<TransitionElementsKindOrCheckMap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_transition_elements_kind_or_check_map(this, node, state)
    }
}

impl Process<Float64Compare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Compare, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_compare(this, node, state)
    }
}

impl Process_2<GenericAdd> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericAdd, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_add(this, node, state)
    }
}

impl Process<CheckMapsWithAlreadyLoadedMap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_maps_with_already_loaded_map(this, node, state)
    }
}

impl Process_3<UnsafeSmiTagIntPtr> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagIntPtr, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_tag_int_ptr(this, node, state)
    }
}

impl Process<Int32DivideWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_divide_with_overflow(this, node, state)
    }
}

impl Process<BigIntBinaryOperation> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_bigint_binary_operation(this, node, state)
    }
}

impl Process_7<SetContinuationPreservedEmbedderData> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_set_continuation_preserved_embedder_data(this, node, state)
    }
}

impl Process_2<GetIterator> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetIterator, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_get_iterator(this, node, state)
    }
}

impl Process_2<GenericLessThanOrEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_less_than_or_equal(this, node, state)
    }
}

impl Process_4<BranchIfFloat64IsHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_float64_is_hole(this, node, state)
    }
}

impl Process_4<BranchIfToBooleanTrue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_to_boolean_true(this, node, state)
    }
}

impl Process_3<LoadTaggedField> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadTaggedField, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_tagged_field(this, node, state)
    }
}

impl Process<AssertInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assert_int32(this, node, state)
    }
}

impl Process_3<AssumeMap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeMap, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assume_map(this, node, state)
    }
}

impl Process<Uint32Constant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Uint32Constant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_uint32_constant(this, node, state)
    }
}

impl Process_4<BranchIfInt32Compare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_int32_compare(this, node, state)
    }
}

impl Process<LoadUnsignedIntTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_unsigned_int_typed_array_element(this, node, state)
    }
}

impl Process<Float64Ieee754Unary> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Ieee754Unary, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_ieee754_unary(this, node, state)
    }
}

impl Process_2<LoadGlobal> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadGlobal, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_global(this, node, state)
    }
}

impl Process_2<GenericStrictEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericStrictEqual, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_strict_equal(this, node, state)
    }
}

impl Process<LoadUnsignedIntConstantTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_unsigned_int_constant_typed_array_element(this, node, state)
    }
}

impl Process<Int32AbsWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_abs_with_overflow(this, node, state)
    }
}

impl Process<CheckedNumberOrOddballToUint8Clamped> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_number_or_oddball_to_uint8_clamped(this, node, state)
    }
}

impl Process_2<ConstructForwardVarargs> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_construct_forward_varargs(this, node, state)
    }
}

impl Process<TruncateHoleyFloat64AsSafeIntToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_holey_float64_as_safe_int_to_int32(this, node, state)
    }
}

impl Process<CheckJSReceiverOrNullOrUndefined> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_js_receiver_or_null_or_undefined(this, node, state)
    }
}

impl Process<Dead> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_dead(this, node, state)
    }
}

impl Process_3<CheckSymbol> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckSymbol, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_symbol(this, node, state)
    }
}

impl Process<CheckNotHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNotHole, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_not_hole(this, node, state)
    }
}

impl Process<TaggedEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedEqual, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_tagged_equal(this, node, state)
    }
}

impl Process_4<BranchIfFloat64IsUndefinedOrHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_float64_is_undefined_or_hole(this, node, state)
    }
}

impl Process_3<LoadContextSlot> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadContextSlot, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_context_slot_(this, node, state)
    }
}

impl Process_7<GeneratorStore> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GeneratorStore, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generator_store(this, node, state)
    }
}

impl Process_3<ChangeIntPtrToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_int_ptr_to_float64(this, node, state)
    }
}

impl Process<CheckValueEqualsInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_value_equals_int32(this, node, state)
    }
}

impl Process_3<CheckedSmiTagInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_tag_int32(this, node, state)
    }
}

impl Process_11<CheckMapsWithMigrationAndDeopt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_maps_with_migration_and_deopt(this, node, state)
    }
}

impl Process_2<CallKnownJSFunction> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallKnownJSFunction, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_known_js_function(this, node, state)
    }
}

impl Process_5<CheckDerivedConstructResult> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_derived_construct_result(this, node, state)
    }
}

impl Process<ConstantGapMove> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConstantGapMove, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_constant_gap_move(this, node, state)
    }
}

impl Process_5<ThrowReferenceErrorIfTdzHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_throw_reference_error_if_tdz_hole(this, node, state)
    }
}

impl Process_3<UnsafeSmiUntag> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiUntag, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_untag(this, node, state)
    }
}

impl Process<LoadInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_int32(this, node, state)
    }
}

impl Process<ChangeUint32ToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_uint32_to_holey_float64(this, node, state)
    }
}

impl Process<HandleNoHeapWritesInterrupt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_handle_no_heap_writes_interrupt(this, node, state)
    }
}

impl Process_3<UnsafeNumberToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_number_to_float64(this, node, state)
    }
}

impl Process<LoadDoubleConstantTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_double_constant_typed_array_element(this, node, state)
    }
}

impl Process_6<StoreIntTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_int_typed_array_element(this, node, state)
    }
}

impl Process<Trap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_trap(this, node, state)
    }
}

impl Process_3<CheckSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_smi(this, node, state)
    }
}

impl Process<CreateClosure> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateClosure, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_create_closure(this, node, state)
    }
}

impl Process_5<ObjectIsArray> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ObjectIsArray, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_object_is_array(this, node, state)
    }
}

impl Process<AllocationBlock> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AllocationBlock, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_allocation_block(this, node, state)
    }
}

impl Process<CheckedFloat64ToSmiSizedInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_float64_to_smi_sized_int32(this, node, state)
    }
}

impl Process_2<ToObject> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToObject, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_object(this, node, state)
    }
}

impl Process<Float64Sqrt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Sqrt, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_sqrt(this, node, state)
    }
}

impl Process<CheckValueEqualsString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_value_equals_string(this, node, state)
    }
}

impl Process_4<Deopt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_deopt(this, node, state)
    }
}

impl Process<CheckDynamicValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckDynamicValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_dynamic_value(this, node, state)
    }
}

impl Process_2<ForInNext> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ForInNext, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_for_in_next(this, node, state)
    }
}

impl Process_2<GenericGreaterThanOrEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_greater_than_or_equal(this, node, state)
    }
}

impl Process<CheckHeapObject> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckHeapObject, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_heap_object(this, node, state)
    }
}

impl Process<CheckHomomorphicMap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckHomomorphicMap, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_homomorphic_map(this, node, state)
    }
}

impl Process<CreateFunctionContext> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_create_function_context(this, node, state)
    }
}

impl Process<Float64ToSilencedFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_to_silenced_float64(this, node, state)
    }
}

impl Process<RootConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RootConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_root_constant(this, node, state)
    }
}

impl Process<DeadValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DeadValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_dead_value(this, node, state)
    }
}

impl Process<Int32AddWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_add_with_overflow(this, node, state)
    }
}

impl Process<Int32Add> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Add, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_add(this, node, state)
    }
}

impl Process_10<StoreFixedHoleyDoubleArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_fixed_holey_double_array_element(this, node, state)
    }
}

impl Process<CreateFastArrayElements> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_create_fast_array_elements(this, node, state)
    }
}

impl Process<BigIntNegate> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BigIntNegate, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_bigint_negate(this, node, state)
    }
}

impl Process<BuiltinStringPrototypeCharCodeOrCodePointAt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_builtin_string_prototype_char_code_or_code_point_at(this, node, state)
    }
}

impl Process_6<StoreInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_store_int32(this, node, state)
    }
}

impl Process_4<BranchIfUndetectable> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_undetectable(this, node, state)
    }
}

impl Process_2<CallWithSpread> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallWithSpread, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_with_spread(this, node, state)
    }
}

impl Process_2<GetKeyedGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetKeyedGeneric, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_get_keyed_generic(this, node, state)
    }
}

impl Process<CheckUint32IsSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckUint32IsSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_uint32_is_smi(this, node, state)
    }
}

impl Process_2<GenericShiftRightLogical> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_shift_right_logical(this, node, state)
    }
}

impl Process<Float64Add> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Add, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_add(this, node, state)
    }
}

impl Process<LoadEnumCacheLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadEnumCacheLength, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_enum_cache_length(this, node, state)
    }
}

impl Process<Int32MultiplyWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_multiply_with_overflow(this, node, state)
    }
}

impl Process<Phi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process(this, node, state)
    }
}

impl Process<ReturnedValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ReturnedValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_returned_value(this, node, state)
    }
}

impl Process<StringSubstring> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringSubstring, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_substring(this, node, state)
    }
}

impl Process_7<ExtendPropertiesBackingStore> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_extend_properties_backing_store(this, node, state)
    }
}

impl Process<CheckTypedArrayBounds> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_typed_array_bounds(this, node, state)
    }
}

impl Process<Int32BitwiseAnd> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseAnd, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_bitwise_and(this, node, state)
    }
}

impl Process_2<LoadNamedGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadNamedGeneric, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_named_generic(this, node, state)
    }
}

impl Process<Float64ToBoolean> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToBoolean, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_to_boolean(this, node, state)
    }
}

impl Process<Float64Subtract> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Subtract, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_subtract(this, node, state)
    }
}

impl Process_6<UpdateJSArrayLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UpdateJSArrayLength, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_update_js_array_length(this, node, state)
    }
}

impl Process<ConvertReceiver> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConvertReceiver, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_convert_receiver(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_holey_float64_to_int32(this, node, state)
    }
}

impl Process<Int32Decrement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Decrement, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_decrement(this, node, state)
    }
}

impl Process<LoadSignedIntConstantTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_signed_int_constant_typed_array_element(this, node, state)
    }
}

impl Process<HoleyFloat64ToTagged> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_holey_float64_to_tagged(this, node, state)
    }
}

impl Process_3<ChangeInt32ToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_int32_to_holey_float64(this, node, state)
    }
}

impl Process_2<GenericShiftRight> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericShiftRight, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_shift_right(this, node, state)
    }
}

impl Process_3<CheckString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_string(this, node, state)
    }
}

impl Process_5<StringConcat> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringConcat, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_concat(this, node, state)
    }
}

impl Process_6<StoreDoubleTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_double_typed_array_element(this, node, state)
    }
}

impl Process_2<GenericLessThan> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericLessThan, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_less_than(this, node, state)
    }
}

impl Process<TruncateFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_float64_to_int32(this, node, state)
    }
}

impl Process_2<GenericBitwiseOr> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseOr, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_bitwise_or(this, node, state)
    }
}

impl Process<ConvertHoleToUndefined> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_convert_hole_to_undefined(this, node, state)
    }
}

impl Process<BuiltinStringFromCharCode> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_builtin_string_from_char_code(this, node, state)
    }
}

impl Process<MajorGCForCompilerTesting> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_major_gc_for_compiler_testing(this, node, state)
    }
}

impl Process<CheckedSmiDecrement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiDecrement, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_decrement(this, node, state)
    }
}

impl Process_9<Switch> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_switch(this, node, state)
    }
}

impl Process_2<SetKeyedGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetKeyedGeneric, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_set_keyed_generic(this, node, state)
    }
}

impl Process<GetSecondReturnedValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_get_second_returned_value(this, node, state)
    }
}

impl Process<RegisterInput> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RegisterInput, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_register_input(this, node, state)
    }
}

impl Process_2<CreateShallowArrayLiteral> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_create_shallow_array_literal(this, node, state)
    }
}

impl Process_2<GenericGreaterThan> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericGreaterThan, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_greater_than(this, node, state)
    }
}

impl Process<RestLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RestLength, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_rest_length(this, node, state)
    }
}

impl Process<ConsStringMap> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConsStringMap, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_cons_string_map(this, node, state)
    }
}

impl Process<Float64Constant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Constant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_constant(this, node, state)
    }
}

impl Process_2<DefineKeyedOwnGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_define_keyed_own_generic(this, node, state)
    }
}

impl Process<Retain> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_retain(this, node, state)
    }
}

impl Process_2<Construct> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Construct, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_construct(this, node, state)
    }
}

impl Process_3<CheckMaps> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaps, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_maps_(this, node, state)
    }
}

impl Process<ArgumentsLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ArgumentsLength, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_arguments_length(this, node, state)
    }
}

impl Process_2<CallKnownBuiltin> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallKnownBuiltin, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_known_builtin(this, node, state)
    }
}

impl Process<TestUndetectable> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestUndetectable, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_test_undetectable(this, node, state)
    }
}

impl Process<Int32ModulusWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_modulus_with_overflow(this, node, state)
    }
}

impl Process<Float64CountLeadingZeros> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_count_leading_zeros(this, node, state)
    }
}

impl Process_2<GenericBitwiseAnd> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseAnd, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_bitwise_and(this, node, state)
    }
}

impl Process_3<CheckedNumberToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_number_to_float64(this, node, state)
    }
}

impl Process<UnwrapStringWrapper> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnwrapStringWrapper, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unwrap_string_wrapper(this, node, state)
    }
}

impl Process<AssertRangeInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertRangeInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assert_range_int32(this, node, state)
    }
}

impl Process<CheckInt32Condition> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32Condition, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_int32_condition(this, node, state)
    }
}

impl Process<Float64ToTagged> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToTagged, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_to_tagged(this, node, state)
    }
}

impl Process<UnsafeFloat64ToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_float64_to_holey_float64(this, node, state)
    }
}

impl Process_2<GenericDivide> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericDivide, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_divide(this, node, state)
    }
}

impl Process<IntPtrToNumber> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrToNumber, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int_ptr_to_number(this, node, state)
    }
}

impl Process<TruncateCheckedNumberAsSafeIntToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_checked_number_as_safe_int_to_int32(this, node, state)
    }
}

impl Process<InitialValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut InitialValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_initial_value(this, node, state)
    }
}

impl Process<StringAt> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringAt, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_at(this, node, state)
    }
}

impl Process<ChangeUint32ToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_uint32_to_float64(this, node, state)
    }
}

impl Process_4<BranchIfTypedArrayBounds> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_typed_array_bounds(this, node, state)
    }
}

impl Process<Int32CountLeadingZeros> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_count_leading_zeros(this, node, state)
    }
}

impl Process<Uint32ToNumber> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Uint32ToNumber, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_uint32_to_number(this, node, state)
    }
}

impl Process<Int32BitwiseOr> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseOr, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_bitwise_or(this, node, state)
    }
}

impl Process<CheckIntPtrIsSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckIntPtrIsSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_int_ptr_is_smi(this, node, state)
    }
}

impl Process_2<CallKnownApiFunction> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_call_known_api_function(this, node, state)
    }
}

impl Process_8<StoreContextSlotWithWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_context_slot_with_write_barrier(this, node, state)
    }
}

impl Process<HoleyFloat64IsUndefinedOrHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_holey_float64_is_undefined_or_hole(this, node, state)
    }
}

impl Process_2<GenericIncrement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericIncrement, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_increment(this, node, state)
    }
}

impl Process<AssertPeeled> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertPeeled, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assert_peeled(this, node, state)
    }
}

impl Process<CheckedNumberOrOddballToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_number_or_oddball_to_holey_float64(this, node, state)
    }
}

impl Process<HeapConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut HeapConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_heap_constant(this, node, state)
    }
}

impl Process<Int32ToString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_to_string(this, node, state)
    }
}

impl Process_8<StoreFloat64ContextCell> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_float64_context_cell(this, node, state)
    }
}

impl Process_2<DefineNamedOwnGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_define_named_own_generic(this, node, state)
    }
}

impl Process_2<GenericBitwiseNot> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseNot, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_bitwise_not(this, node, state)
    }
}

impl Process_2<LoadDictionaryField> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadDictionaryField, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_dictionary_field(this, node, state)
    }
}

impl Process_4<Abort> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_abort(this, node, state)
    }
}

impl Process<WeakMapPrototypeGet> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut WeakMapPrototypeGet, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_weak_map_prototype_get(this, node, state)
    }
}

impl Process_3<CheckedNumberOrOddballToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_number_or_oddball_to_float64(this, node, state)
    }
}

impl Process<CheckedSmiTagHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_tag_holey_float64(this, node, state)
    }
}

impl Process<Uint32ToUint8Clamped> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_uint32_to_uint8_clamped(this, node, state)
    }
}

impl Process<CheckInstanceType> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInstanceType, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_instance_type(this, node, state)
    }
}

impl Process<StringSlice> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringSlice, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_slice(this, node, state)
    }
}

impl Process_3<CheckedSmiTagFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_tag_float64(this, node, state)
    }
}

impl Process<Int32ShiftLeft> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ShiftLeft, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_shift_left(this, node, state)
    }
}

impl Process_3<UnsafeHoleyFloat64ToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_holey_float64_to_float64(this, node, state)
    }
}

impl Process<IntPtrConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int_ptr_constant(this, node, state)
    }
}

impl Process<Int32Subtract> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Subtract, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_subtract(this, node, state)
    }
}

impl Process_2<Call> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call(this, node, state)
    }
}

impl Process_3<UnsafeNumberOrOddballToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_number_or_oddball_to_float64(this, node, state)
    }
}

impl Process<CheckedIntPtrToUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_int_ptr_to_uint32(this, node, state)
    }
}

impl Process<CheckedInternalizedString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_internalized_string(this, node, state)
    }
}

impl Process<CheckValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_value(this, node, state)
    }
}

impl Process<Int32NegateWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_negate_with_overflow(this, node, state)
    }
}

impl Process_3<CheckedUint32ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_uint32_to_int32(this, node, state)
    }
}

impl Process_10<StoreFixedDoubleArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_fixed_double_array_element(this, node, state)
    }
}

impl Process_2<StringLocaleCompareIntl> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_string_locale_compare_intl(this, node, state)
    }
}

impl Process<LoadHoleyFixedDoubleArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_holey_fixed_double_array_element(this, node, state)
    }
}

impl Process<LoadFixedDoubleArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_fixed_double_array_element(this, node, state)
    }
}

impl Process<CheckConstructResult> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_construct_result(this, node, state)
    }
}

impl Process<FunctionEntryStackCheck> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_function_entry_stack_check(this, node, state)
    }
}

impl Process<CheckedSmiSizedInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_sized_int32(this, node, state)
    }
}

impl Process_2<DeleteProperty> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DeleteProperty, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_delete_property(this, node, state)
    }
}

impl Process<Int32BitwiseXor> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseXor, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_bitwise_xor(this, node, state)
    }
}

impl Process<Int32ToNumber> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToNumber, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_to_number(this, node, state)
    }
}

impl Process<Int32ShiftRight> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ShiftRight, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_shift_right(this, node, state)
    }
}

impl Process<ChangeFloat64ToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_float64_to_holey_float64(this, node, state)
    }
}

impl Process<TruncateFloat64AsSafeIntToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_float64_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_3<AssumeType> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeType, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assume_type(this, node, state)
    }
}

impl Process_2<CallRuntime> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallRuntime, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_runtime(this, node, state)
    }
}

impl Process_2<ToString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_string(this, node, state)
    }
}

impl Process<CheckTypedArrayValid> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_typed_array_valid(this, node, state)
    }
}

impl Process<TurbofanStaticAssert> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_turbofan_static_assert(this, node, state)
    }
}

impl Process<CheckFloat64IsSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckFloat64IsSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_float64_is_smi(this, node, state)
    }
}

impl Process<Float64SpeculateSafeAdd> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_speculate_safe_add(this, node, state)
    }
}

impl Process_3<UnsafeFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_float64_to_int32(this, node, state)
    }
}

impl Process<ToBooleanLogicalNot> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToBooleanLogicalNot, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_boolean_logical_not(this, node, state)
    }
}

impl Process_2<CreateObjectLiteral> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateObjectLiteral, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_create_object_literal(this, node, state)
    }
}

impl Process_3<CheckHoleyFloat64NotHoleOrUndefined> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_holey_float64_not_hole_or_undefined(this, node, state)
    }
}

impl Process_3<LoadFixedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_fixed_array_element(this, node, state)
    }
}

impl Process_4<BranchIfSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_smi(this, node, state)
    }
}

impl Process<Int32ToUint8Clamped> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToUint8Clamped, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_to_uint8_clamped(this, node, state)
    }
}

impl Process<CheckCacheIndicesNotCleared> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_cache_indices_not_cleared(this, node, state)
    }
}

impl Process_2<GenericEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericEqual, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_equal(this, node, state)
    }
}

impl Process_4<BranchIfHoleyFloat64ToBooleanTrue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_holey_float64_to_boolean_true(this, node, state)
    }
}

impl Process<CheckedInt32ToUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_int32_to_uint32(this, node, state)
    }
}

impl Process_2<GetTemplateObject> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetTemplateObject, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_get_template_object(this, node, state)
    }
}

impl Process_3<UnsafeSmiTagUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagUint32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_tag_uint32(this, node, state)
    }
}

impl Process_3<CheckedNumberToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_number_to_int32(this, node, state)
    }
}

impl Process_6<StoreTrustedPointerFieldWithWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_trusted_pointer_field_with_write_barrier(this, node, state)
    }
}

impl Process_2<GenericMultiply> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericMultiply, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_multiply(this, node, state)
    }
}

impl Process<TaggedCountLeadingZeros> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_tagged_count_leading_zeros(this, node, state)
    }
}

impl Process_2<GenericBitwiseXor> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseXor, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_bitwise_xor(this, node, state)
    }
}

impl Process_2<GenericShiftLeft> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericShiftLeft, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_shift_left(this, node, state)
    }
}

impl Process<ArgumentsElements> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ArgumentsElements, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_arguments_elements(this, node, state)
    }
}

impl Process_4<BranchIfFloat64ToBooleanTrue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_float64_to_boolean_true(this, node, state)
    }
}

impl Process_3<CheckedSmiTagIntPtr> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagIntPtr, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_tag_int_ptr(this, node, state)
    }
}

impl Process_7<SetPrototypeHas> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetPrototypeHas, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_set_prototype_has(this, node, state)
    }
}

impl Process_3<UnsafeSmiTagFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagFloat64, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_tag_float64(this, node, state)
    }
}

impl Process_2<LoadNamedFromSuperGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_named_from_super_generic(this, node, state)
    }
}

impl Process_12<TransitionElementsKind> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_transition_elements_kind(this, node, state)
    }
}

impl Process<GapMove> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GapMove, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_gap_move(this, node, state)
    }
}

impl Process_8<StoreSmiContextCell> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreSmiContextCell, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_store_smi_context_cell(this, node, state)
    }
}

impl Process_3<CheckedIntPtrToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_int_ptr_to_int32(this, node, state)
    }
}

impl Process<CheckNotUndefined> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNotUndefined, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_not_undefined(this, node, state)
    }
}

impl Process_4<BranchIfInt32ToBooleanTrue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_int32_to_boolean_true(this, node, state)
    }
}

impl Process<FastCreateClosure> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut FastCreateClosure, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_fast_create_closure(this, node, state)
    }
}

impl Process<Int32Increment> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Increment, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_increment(this, node, state)
    }
}

impl Process<TestTypeOf> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestTypeOf, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_test_type_of(this, node, state)
    }
}

impl Process_9<JumpLoop> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_jump_loop(this, node, state)
    }
}

impl Process<TruncateUnsafeNumberAsSafeIntToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_unsafe_number_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_2<CallSelf> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallSelf, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_self(this, node, state)
    }
}

impl Process<AllocateElementsArray> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_allocate_elements_array(this, node, state)
    }
}

impl Process_2<ConstructWithSpread> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConstructWithSpread, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_construct_with_spread(this, node, state)
    }
}

impl Process<Int32SubtractWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_subtract_with_overflow(this, node, state)
    }
}

impl Process_3<CheckedFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_float64_to_int32(this, node, state)
    }
}

impl Process<LoadDoubleTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_double_typed_array_element(this, node, state)
    }
}

impl Process<DebugBreak> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DebugBreak, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_debug_break(this, node, state)
    }
}

impl Process<TruncateHoleyFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_holey_float64_to_int32(this, node, state)
    }
}

impl Process<TruncateUint32ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_uint32_to_int32(this, node, state)
    }
}

impl Process<UnsafeNumberOrOddballToHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_number_or_oddball_to_holey_float64(this, node, state)
    }
}

impl Process_6<StoreInt32DataViewElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_int32_data_view_element(this, node, state)
    }
}

impl Process<TaggedNotEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedNotEqual, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_tagged_not_equal(this, node, state)
    }
}

impl Process<SmiConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SmiConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_smi_constant(this, node, state)
    }
}

impl Process<Int32MultiplyOverflownBits> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_multiply_overflown_bits(this, node, state)
    }
}

impl Process<ForInPrepare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ForInPrepare, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_for_in_prepare(this, node, state)
    }
}

impl Process_3<LoadDataViewDataPointer> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_data_view_data_pointer(this, node, state)
    }
}

impl Process<Float64Negate> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Negate, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_negate(this, node, state)
    }
}

impl Process<Float64Abs> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Abs, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_abs(this, node, state)
    }
}

impl Process<Float64RoundToFloat32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_round_to_float32(this, node, state)
    }
}

impl Process<CheckFloat64SameValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_float64_same_value(this, node, state)
    }
}

impl Process<LoadUint32DataViewElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_uint32_data_view_element(this, node, state)
    }
}

impl Process<Float64ToString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_to_string(this, node, state)
    }
}

impl Process_2<HasInPrototypeChain> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut HasInPrototypeChain, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_has_in_prototype_chain(this, node, state)
    }
}

impl Process<Int32DecrementWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_decrement_with_overflow(this, node, state)
    }
}

impl Process_2<CallForwardVarargs> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallForwardVarargs, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_forward_varargs(this, node, state)
    }
}

impl Process_6<StoreFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreFloat64, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_store_float64(this, node, state)
    }
}

impl Process_5<ThrowSuperNotCalledIfTdzHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_throw_super_not_called_if_tdz_hole(this, node, state)
    }
}

impl Process<TrustedConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TrustedConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_trusted_constant(this, node, state)
    }
}

impl Process_9<CheckpointedJump> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckpointedJump, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checkpointed_jump(this, node, state)
    }
}

impl Process<Int32IncrementWithOverflow> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_increment_with_overflow(this, node, state)
    }
}

impl Process<Float64Multiply> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Multiply, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_multiply(this, node, state)
    }
}

impl Process_6<StoreIntConstantTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_int_constant_typed_array_element(this, node, state)
    }
}

impl Process<LogicalNot> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LogicalNot, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_logical_not(this, node, state)
    }
}

impl Process_2<ToNumberOrNumeric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToNumberOrNumeric, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_number_or_numeric(this, node, state)
    }
}

impl Process_3<LoadContextSlotNoCells> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_context_slot_no_cells(this, node, state)
    }
}

impl Process_9<Jump> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_jump(this, node, state)
    }
}

impl Process_3<UnsafeHoleyFloat64ToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_holey_float64_to_int32(this, node, state)
    }
}

impl Process_3<CheckStringOrOddball> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_string_or_oddball(this, node, state)
    }
}

impl Process<VirtualObject> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut VirtualObject, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_virtual_object(this, node, state)
    }
}

impl Process_8<StoreTaggedFieldWithWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_tagged_field_with_write_barrier(this, node, state)
    }
}

impl Process_4<BranchIfFloat64Compare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_float64_compare(this, node, state)
    }
}

impl Process_2<ToName> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_name(this, node, state)
    }
}

impl Process<BigIntCompare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BigIntCompare, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_bigint_compare(this, node, state)
    }
}

impl Process_6<StoreDoubleConstantTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_double_constant_typed_array_element(this, node, state)
    }
}

impl Process<CheckHoleyFloat64IsSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_holey_float64_is_smi(this, node, state)
    }
}

impl Process<ReduceInterruptBudgetForLoop> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_reduce_interrupt_budget_for_loop(this, node, state)
    }
}

impl Process_2<CreateArrayLiteral> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateArrayLiteral, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_create_array_literal(this, node, state)
    }
}

impl Process<ProcessWasmArgument> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ProcessWasmArgument, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_process_wasm_argument(this, node, state)
    }
}

impl Process<HoleyFloat64Constant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_holey_float64_constant(this, node, state)
    }
}

impl Process_4<BranchIfInt32BitwiseAndNonZero> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_int32_bitwise_and_non_zero(this, node, state)
    }
}

impl Process<LoadDoubleDataViewElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_double_data_view_element(this, node, state)
    }
}

impl Process_3<CheckStringOrStringWrapper> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_string_or_string_wrapper(this, node, state)
    }
}

impl Process_3<LoadDataViewByteLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_data_view_byte_length(this, node, state)
    }
}

impl Process<AssertEscapeAnalysisElided> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_assert_escape_analysis_elided(this, node, state)
    }
}

impl Process<Float64Divide> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Divide, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_divide(this, node, state)
    }
}

impl Process<Float64Ieee754Binary> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_ieee754_binary(this, node, state)
    }
}

impl Process<CheckDetectableCallable> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_detectable_callable(this, node, state)
    }
}

impl Process<AssertRangeFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertRangeFloat64, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_assert_range_float64(this, node, state)
    }
}

impl Process_2<GenericSubtract> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericSubtract, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_subtract(this, node, state)
    }
}

impl Process<Float64ToUint8Clamped> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_to_uint8_clamped(this, node, state)
    }
}

impl Process_3<UnsafeSmiTagHoleyFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_tag_holey_float64(this, node, state)
    }
}

impl Process<LoadTaggedFieldByFieldIndex> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_tagged_field_by_field_index(this, node, state)
    }
}

impl Process<StringIndexOf> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringIndexOf, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_index_of(this, node, state)
    }
}

impl Process_2<TestInstanceOf> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestInstanceOf, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_test_instance_of(this, node, state)
    }
}

impl Process_3<CheckedSmiTagUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagUint32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_tag_uint32(this, node, state)
    }
}

impl Process_3<CheckedSmiUntag> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiUntag, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_untag(this, node, state)
    }
}

impl Process_5<ThrowIfNotSuperConstructor> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_throw_if_not_super_constructor(this, node, state)
    }
}

impl Process_2<CreateShallowObjectLiteral> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_create_shallow_object_literal(this, node, state)
    }
}

impl Process_4<BranchIfIntPtrToBooleanTrue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_int_ptr_to_boolean_true(this, node, state)
    }
}

impl Process_2<GenericModulus> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericModulus, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_modulus(this, node, state)
    }
}

impl Process<InlinedAllocation> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut InlinedAllocation, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_inlined_allocation(this, node, state)
    }
}

impl Process<Float64Modulus> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Modulus, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_modulus(this, node, state)
    }
}

impl Process<Float64Round> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Round, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_round(this, node, state)
    }
}

impl Process_8<StoreTaggedFieldNoWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_tagged_field_no_write_barrier(this, node, state)
    }
}

impl Process<Float64Max> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Max, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_max(this, node, state)
    }
}

impl Process<StringEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringEqual, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_equal(this, node, state)
    }
}

impl Process<Float64Exponentiate> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Exponentiate, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_exponentiate(this, node, state)
    }
}

impl Process_3<UnsafeSmiTagInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagInt32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_smi_tag_int32(this, node, state)
    }
}

impl Process<Float64SameValue> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64SameValue, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_same_value(this, node, state)
    }
}

impl Process<Int32ToBoolean> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToBoolean, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_to_boolean(this, node, state)
    }
}

impl Process<GeneratorRestoreRegister> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_generator_restore_register(this, node, state)
    }
}

impl Process_8<StoreInt32ContextCell> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_int32_context_cell(this, node, state)
    }
}

impl Process<NumberToString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NumberToString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_number_to_string(this, node, state)
    }
}

impl Process<CheckJSDataViewBounds> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_js_data_view_bounds(this, node, state)
    }
}

impl Process_6<StoreDoubleDataViewElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_double_data_view_element(this, node, state)
    }
}

impl Process<CheckedFloat64ToUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_float64_to_uint32(this, node, state)
    }
}

impl Process_2<CallWithArrayLike> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallWithArrayLike, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_call_with_array_like(this, node, state)
    }
}

impl Process<LoadInt32DataViewElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_int32_data_view_element(this, node, state)
    }
}

impl Process<CheckedHoleyFloat64ToSmiSizedInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_holey_float64_to_smi_sized_int32(this, node, state)
    }
}

impl Process_6<StoreFixedArrayElementNoWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_fixed_array_element_no_write_barrier(this, node, state)
    }
}

impl Process<Int32Multiply> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Multiply, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_multiply(this, node, state)
    }
}

impl Process_7<MapPrototypeGet> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut MapPrototypeGet, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_map_prototype_get(this, node, state)
    }
}

impl Process<Identity> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Identity, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_identity(this, node, state)
    }
}

impl Process_3<TruncateCheckedNumberOrOddballToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_checked_number_or_oddball_to_int32(this, node, state)
    }
}

impl Process<Int32Constant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Constant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_constant(this, node, state)
    }
}

impl Process<CheckMaglevType> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaglevType, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_maglev_type(this, node, state)
    }
}

impl Process_2<GenericExponentiate> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericExponentiate, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_exponentiate(this, node, state)
    }
}

impl Process<Int32Compare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Compare, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_compare(this, node, state)
    }
}

impl Process<Int32Divide> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Divide, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_divide(this, node, state)
    }
}

impl Process<GetContinuationPreservedEmbedderData> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_get_continuation_preserved_embedder_data(this, node, state)
    }
}

impl Process_10<StoreFixedDoubleArrayHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_fixed_double_array_hole(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_holey_float64_to_float64(this, node, state)
    }
}

impl Process_5<ThrowSuperAlreadyCalledIfNotTdzHole> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_throw_super_already_called_if_not_tdz_hole(this, node, state)
    }
}

impl Process_4<BranchIfUndefinedOrNull> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_undefined_or_null(this, node, state)
    }
}

impl Process_3<CheckInt32IsSmi> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32IsSmi, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_int32_is_smi(this, node, state)
    }
}

impl Process<CheckedObjectToIndex> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_object_to_index(this, node, state)
    }
}

impl Process<ToBoolean> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToBoolean, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_to_boolean(this, node, state)
    }
}

impl Process<CheckedSmiIncrement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiIncrement, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_smi_increment(this, node, state)
    }
}

impl Process_11<CheckMapsWithMigration> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_check_maps_with_migration(this, node, state)
    }
}

impl Process_4<BranchIfReferenceEqual> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_reference_equal(this, node, state)
    }
}

impl Process<LoadFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadFloat64, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_load_float64(this, node, state)
    }
}

impl Process<NewConsString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NewConsString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_new_cons_string(this, node, state)
    }
}

impl Process_3<TruncateUnsafeNumberOrOddballToInt32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_truncate_unsafe_number_or_oddball_to_int32(this, node, state)
    }
}

impl Process_4<Return> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_return(this, node, state)
    }
}

impl Process_4<BranchIfRootConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_root_constant(this, node, state)
    }
}

impl Process_7<FulfillPromise> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut FulfillPromise, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_fulfill_promise(this, node, state)
    }
}

impl Process_3<CheckNumber> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNumber, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_check_number(this, node, state)
    }
}

impl Process_2<StoreGlobal> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreGlobal, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_store_global(this, node, state)
    }
}

impl Process_4<BranchIfJSReceiver> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfJSReceiver, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_js_receiver(this, node, state)
    }
}

impl Process_3<ChangeInt32ToFloat64> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_change_int32_to_float64(this, node, state)
    }
}

impl Process<MapPrototypeGetInt32Key> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_map_prototype_get_int32_key(this, node, state)
    }
}

impl Process_2<GenericNegate> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericNegate, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_negate(this, node, state)
    }
}

impl Process_2<SetNamedGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetNamedGeneric, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_set_named_generic(this, node, state)
    }
}

impl Process<UnsafeInt32ToUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeInt32ToUint32, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_unsafe_int32_to_uint32(this, node, state)
    }
}

impl Process<Int32ShiftRightLogical> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_shift_right_logical(this, node, state)
    }
}

impl Process_2<GenericDecrement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericDecrement, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_generic_decrement(this, node, state)
    }
}

impl Process<SmiToString> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SmiToString, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_smi_to_string(this, node, state)
    }
}

impl Process<ReduceInterruptBudgetForReturn> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_reduce_interrupt_budget_for_return(this, node, state)
    }
}

impl Process_2<StoreInArrayLiteralGeneric> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_in_array_literal_generic(this, node, state)
    }
}

impl Process<StringLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringLength, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_string_length(this, node, state)
    }
}

impl Process_5<ThrowIfNotCallable> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ThrowIfNotCallable, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_throw_if_not_callable(this, node, state)
    }
}

impl Process<LoadSignedIntTypedArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_signed_int_typed_array_element(this, node, state)
    }
}

impl Process_5<CreateRegExpLiteral> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateRegExpLiteral, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_create_regexp_literal(this, node, state)
    }
}

impl Process<IntPtrToBoolean> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrToBoolean, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int_ptr_to_boolean(this, node, state)
    }
}

impl Process_7<SetPendingMessage> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetPendingMessage, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_set_pending_message(this, node, state)
    }
}

impl Process_7<TransitionAndStoreArrayElement> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_transition_and_store_array_element(this, node, state)
    }
}

impl Process<Float64Min> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Min, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_float64_min(this, node, state)
    }
}

impl Process_6<StoreFixedArrayElementWithWriteBarrier> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_store_fixed_array_element_with_write_barrier(this, node, state)
    }
}

impl Process_3<LoadTypedArrayLength> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_load_typed_array_length(this, node, state)
    }
}

impl Process<TaggedIndexConstant> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedIndexConstant, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_tagged_index_constant(this, node, state)
    }
}

impl Process<Int32BitwiseNot> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseNot, state: *const ProcessingState) -> ProcessResult {
        MaglevGraphOptimizer::process_int32_bitwise_not(this, node, state)
    }
}

impl Process_4<BranchIfUint32Compare> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_branch_if_uint32_compare(this, node, state)
    }
}

impl Process<CheckedHoleyFloat64ToUint32> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevGraphOptimizer::process_checked_holey_float64_to_uint32(this, node, state)
    }
}

impl IsTracing for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn is_tracing(this: *const Self) -> bool { MaglevGraphOptimizer::is_tracing(this) }
}

impl maglev_graph_builder::KnownNodeAspects for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        MaglevGraphOptimizer::known_node_aspects(this)
    }
}

impl CanEagerDeopt for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn can_eager_deopt(this: *const Self) -> bool { MaglevGraphOptimizer::can_eager_deopt(this) }
}

impl<NodeT: Copy> MarkPossibleSideEffect<NodeT> for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn mark_possible_side_effect(this: *mut Self, node: *mut NodeT) {
        MaglevGraphOptimizer::mark_possible_side_effect::<NodeT>(this, node)
    }
}

/// Optimizer-side Subgraph: synthesises an off-graph CFG (entry / branches /
/// labels / join) and records a pending splice when it goes out of scope, so
/// the GraphProcessor can stitch the new blocks into the live graph at the
/// node currently being visited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubgraphMaglevGraphOptimizer {
    pub base: SubgraphBaseMaglevGraphOptimizer,
    pub zone: *mut Zone,
    pub blocks: ZoneVector<*mut BasicBlock>,
    pub saved_block: *mut BasicBlock,
    pub saved_position: BasicBlockPosition,
    pub saved_kna: unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
    /// Enclosing subgraph, or nullptr if this is a top-level subgraph.
    pub parent: *mut SubgraphMaglevGraphOptimizer,
    pub stashed_nodes_at: ZoneVectorI32PairNode,
    pub stashed_nodes_at_end: ZoneVector<*mut Node>,
}

impl rt::Destroy for SubgraphMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubgraphMaglevGraphOptimizer) { SubgraphMaglevGraphOptimizer::destroy(this) }
}

/// The scope's captured nodes become inputs of the cloned deopt frame, so they
/// need a deopt use each. Without it, reducing the current node can drop their
/// last regular use, letting dead node sweeping remove a node that the frame
/// still references.
pub unsafe fn add_deopt_use_to_scope_data(
    data: *const DiscriminatedUnionFrameType,
    virtual_objects: *const VirtualObjectList,
) {
    match DiscriminatedUnionFrameType::tag(data) {
        FrameType::InterpretedFrame | FrameType::InlinedArgumentsFrame => {
            // These frames are never created as deopt scope.
            unreachable!();
        }
        FrameType::ConstructInvokeStubFrame => {
            ValueNode::add_deopt_use(
                (*DiscriminatedUnionFrameType::get::<ConstructInvokeStubFrameData>(data)).receiver,
                virtual_objects,
            );
            ValueNode::add_deopt_use(
                (*DiscriminatedUnionFrameType::get::<ConstructInvokeStubFrameData>(data)).context,
                virtual_objects,
            );
        }
        FrameType::BuiltinContinuationFrame => {
            ValueNode::add_deopt_use(
                (*DiscriminatedUnionFrameType::get::<BuiltinContinuationFrameData>(data)).context,
                virtual_objects,
            );
            let range = &raw const (*DiscriminatedUnionFrameType::get::<BuiltinContinuationFrameData>(data)).parameters;
            for node in rt::values((*range).begin(), (*range).end()) {
                ValueNode::add_deopt_use(node, virtual_objects);
            }
        }
    }
}

pub unsafe fn get_deopt_frame_for_lazy_deopt_helper(
    zone: *mut Zone,
    scope: *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    parent: *mut DeoptFrame,
    virtual_objects: *const VirtualObjectList,
) -> *mut DeoptFrame {
    if scope.is_null() {
        return parent;
    }
    let new_parent = get_deopt_frame_for_lazy_deopt_helper(
        zone,
        MaglevReducerLazyDeoptFrameScope::<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>::parent(scope),
        parent,
        virtual_objects,
    );
    add_deopt_use_to_scope_data(
        MaglevReducerLazyDeoptFrameScope::<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>::data(scope),
        virtual_objects,
    );
    Zone::make::<DeoptFrame>(
        zone,
        DeoptFrame::new(
            MaglevReducerLazyDeoptFrameScope::<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>::data(scope),
            new_parent,
        ),
    )
}

impl MaglevGraphOptimizer {
    pub unsafe fn get_deopt_frame_for_lazy_deopt(this: *mut Self, can_throw: bool) -> TupleRegisterDeoptFrame {
        check!(
            NodeBase::properties(Self::current_node(this)).can_lazy_deopt(),
            c"current_node()->properties().can_lazy_deopt()"
        );
        let (mut frame, mut result_location, mut result_size) =
            LazyDeoptInfo::get_frame_for_cloning(NodeBase::lazy_deopt_info(Self::current_node(this))).parts();
        if !MaglevReducerMaglevGraphOptimizer::current_lazy_deopt_scope(&raw const (*this).reducer).is_null() {
            frame = get_deopt_frame_for_lazy_deopt_helper(
                Graph::zone(Self::graph(this)),
                MaglevReducerMaglevGraphOptimizer::current_lazy_deopt_scope(&raw const (*this).reducer),
                frame,
                &DeoptFrame::get_virtual_objects(frame),
            );
            result_location = Register::virtual_accumulator();
            result_size = 1;
        }
        TupleRegisterDeoptFrame::with_u(frame, result_location, result_size)
    }
}

impl GetDeoptFrameForLazyDeopt for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn get_deopt_frame_for_lazy_deopt(this: *mut Self, can_throw: bool) -> TupleRegisterDeoptFrame {
        MaglevGraphOptimizer::get_deopt_frame_for_lazy_deopt(this, can_throw)
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        check!(Self::can_eager_deopt(this), c"CanEagerDeopt()");
        let mut frame = DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo);
        let eager_scope = MaglevReducerMaglevGraphOptimizer::current_eager_deopt_scope(&raw const (*this).reducer);
        if !eager_scope.is_null() {
            let virtual_objects = DeoptFrame::get_virtual_objects(frame);
            frame = get_deopt_frame_for_lazy_deopt_helper(
                Graph::zone(Self::graph(this)),
                MaglevReducerEagerDeoptFrameScope::<Self, SubgraphMaglevGraphOptimizer>::parent(eager_scope),
                frame,
                &raw const virtual_objects,
            );
            add_deopt_use_to_scope_data(
                MaglevReducerEagerDeoptFrameScope::<Self, SubgraphMaglevGraphOptimizer>::data(eager_scope),
                &raw const virtual_objects,
            );
            frame = Zone::make::<DeoptFrame>(
                Graph::zone(Self::graph(this)),
                DeoptFrame::new(
                    MaglevReducerEagerDeoptFrameScope::<Self, SubgraphMaglevGraphOptimizer>::data(eager_scope),
                    frame,
                ),
            );
        }
        frame
    }
}

impl GetDeoptFrameForEagerDeopt for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        MaglevGraphOptimizer::get_deopt_frame_for_eager_deopt(this)
    }
}

macro_rules! return_if_success {
    ($res:expr) => {
        let mut _res = $res;
        if _res.to_bool() {
            return *crate::lib::optional::optional::<crate::src::maglev::maglev_graph_processor::ProcessResult>::deref_mut(&raw mut _res);
        }
    };
}
pub(crate) use return_if_success;

pub unsafe fn is_done_with_value(result: MaybeReduceResult) -> bool { result.is_done_with_value() }

pub unsafe fn is_done_with_value_value_node(node: *mut ValueNode) -> bool { !node.is_null() }

pub unsafe fn is_done_with_abort(result: MaybeReduceResult) -> bool { result.is_done_with_abort() }

pub unsafe fn is_done_with_abort_value_node(node: *mut ValueNode) -> bool { false }

pub unsafe fn value(result: MaybeReduceResult) -> *mut ValueNode { result.value() }

macro_rules! replace_and_return_if_done {
    ($this:expr, $result:expr) => {
        let res = $result;
        if crate::src::maglev::maglev_graph_optimizer::is_done_with_value(res) {
            return crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer::replace_with(
                $this,
                crate::src::maglev::maglev_graph_optimizer::value(res),
            );
        } else if crate::src::maglev::maglev_graph_optimizer::is_done_with_abort(res) {
            return crate::src::maglev::maglev_graph_processor::ProcessResult::TruncateBlock;
        }
    };
}
pub(crate) use replace_and_return_if_done;

macro_rules! replace_and_return_if_done_2 {
    ($this:expr, $result:expr) => {
        let res = $result;
        if crate::src::maglev::maglev_graph_optimizer::is_done_with_value_value_node(res) {
            return crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer::replace_with($this, res);
        } else if crate::src::maglev::maglev_graph_optimizer::is_done_with_abort_value_node(res) {
            return crate::src::maglev::maglev_graph_processor::ProcessResult::TruncateBlock;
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
            return crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer::remove_current_node($this);
        }
    };
}
pub(crate) use remove_and_return_if_done;

macro_rules! trace {
    ($this:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $a_5:expr) => {
        if crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer::is_tracing($this) {
            {
                rt::temp!(t, crate::src::maglev::maglev_tracer::Tracer);
                rt::temp!(t_2, crate::src::maglev::maglev_tracer::TraceLogger);
                crate::src::maglev::maglev_tracer::TraceLogger::construct(t_2.p(), {
                    crate::src::maglev::maglev_reducer::MaglevReducerMaglevGraphOptimizer::tracer(
                        t.p(),
                        &raw const (*$this).reducer,
                    );
                    t.live()
                });
                crate::src::maglev::maglev_tracer::TraceLogger::shl_4::<
                    *const crate::src::maglev::maglev_graph_labeller::PrintNode,
                >(
                    crate::src::maglev::maglev_tracer::TraceLogger::shl_i8::<3>(
                        crate::src::maglev::maglev_tracer::TraceLogger::shl_4::<
                            *const crate::src::maglev::maglev_graph_labeller::PrintNodeLabel,
                        >(
                            crate::src::maglev::maglev_tracer::TraceLogger::shl_i8::<12>(
                                crate::src::maglev::maglev_tracer::TraceLogger::shl_4::<
                                    crate::src::maglev::maglev_tracer::TraceColor,
                                >(t_2.live(), $a),
                                $a_2,
                            ),
                            $a_3,
                        ),
                        $a_4,
                    ),
                    $a_5,
                );
            }
        }
    };
}
pub(crate) use trace;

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

pub unsafe fn try_fold_compare_with_ranges(condition: AssertCondition, r1: Range, r2: Range) -> optional<bool> {
    match condition {
        AssertCondition::UnsignedLessThan
        | AssertCondition::UnsignedLessThanEqual
        | AssertCondition::UnsignedGreaterThan
        | AssertCondition::UnsignedGreaterThanEqual => {
            if !r1.is_uint32() || !r2.is_uint32() {
                return optional::<bool>::new_bool();
            }
        }
        _ => {}
    }
    match condition {
        AssertCondition::LessThan | AssertCondition::UnsignedLessThan => {
            if r1.lt(r2) {
                return optional::from_v(true);
            }
            if r1.ge(r2) {
                return optional::from_v(false);
            }
        }
        AssertCondition::LessThanEqual | AssertCondition::UnsignedLessThanEqual => {
            if r1.le(r2) {
                return optional::from_v(true);
            }
            if r1.gt(r2) {
                return optional::from_v(false);
            }
        }
        AssertCondition::GreaterThan | AssertCondition::UnsignedGreaterThan => {
            if r1.gt(r2) {
                return optional::from_v(true);
            }
            if r1.le(r2) {
                return optional::from_v(false);
            }
        }
        AssertCondition::GreaterThanEqual | AssertCondition::UnsignedGreaterThanEqual => {
            if r1.ge(r2) {
                return optional::from_v(true);
            }
            if r1.lt(r2) {
                return optional::from_v(false);
            }
        }
        AssertCondition::Equal => {
            if r1.lt(r2) || r1.gt(r2) {
                return optional::from_v(false);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *optional::<isize>::deref_mut_3(&mut Range::min(&raw const r1))
                    == *optional::<isize>::deref_mut_3(&mut Range::min(&raw const r2))
            {
                return optional::from_v(true);
            }
        }
        AssertCondition::NotEqual => {
            if r1.lt(r2) || r1.gt(r2) {
                return optional::from_v(true);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *optional::<isize>::deref_mut_3(&mut Range::min(&raw const r1))
                    == *optional::<isize>::deref_mut_3(&mut Range::min(&raw const r2))
            {
                return optional::from_v(false);
            }
        }
    }
    optional::<bool>::new_bool()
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
    pub unsafe fn construct(this: *mut Self, reducer: *mut MaglevReducerMaglevGraphOptimizer, variable_count: i32) {
        *(this as *mut SubgraphBaseMaglevGraphOptimizer) = SubgraphBaseMaglevGraphOptimizer::new(
            reducer,
            MaglevCompilationUnit::new_dummy(
                MaglevReducerMaglevGraphOptimizer::zone(reducer),
                MaglevCompilationInfo::toplevel_compilation_unit(Graph::compilation_info(
                    MaglevReducerMaglevGraphOptimizer::graph(reducer),
                )),
                variable_count,
                /* parameter_count= */ 0,
                /* max_arguments= */ 0,
            ),
        );
        (*this).zone = MaglevReducerMaglevGraphOptimizer::zone(reducer);
        (*this).blocks = ZoneVector::<*mut BasicBlock>::new((*this).zone);
        (*this).saved_block = MaglevReducerMaglevGraphOptimizer::current_block(reducer);
        (*this).saved_position = MaglevReducerMaglevGraphOptimizer::current_block_position(reducer);
        (*this).saved_kna = MaglevReducerMaglevGraphOptimizer::take_known_node_aspects(reducer);
        (*this).parent = (*reducer).active_subgraph;
        (*this).stashed_nodes_at = ZoneVectorI32PairNode::new((*this).zone);
        (*this).stashed_nodes_at_end = ZoneVector::<*mut Node>::new((*this).zone);
        (*(*this).base.reducer).active_subgraph = this;
        if (*this).parent.is_null() {
            swap_ref_6::<ZoneVectorI32PairNode>(
                &raw mut (*this).stashed_nodes_at,
                &raw mut (*(*this).base.reducer).new_nodes_at,
            );
            swap_ref_6::<ZoneVector<*mut Node>>(
                &raw mut (*this).stashed_nodes_at_end,
                &raw mut (*(*this).base.reducer).new_nodes_at_end,
            );
        } else {
            MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block((*this).base.reducer);
        }
        // Create entry block.
        let entry = Zone::make::<BasicBlock>(
            MaglevReducerMaglevGraphOptimizer::zone((*this).base.reducer),
            BasicBlock::new(
                /* state= */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                MaglevReducerMaglevGraphOptimizer::zone((*this).base.reducer),
            ),
        );
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*this).blocks, &raw const entry);
        MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, entry);
        MaglevReducerMaglevGraphOptimizer::set_new_node_position((*this).base.reducer, BasicBlockPosition::end());
        // Active KNA = clone of parent, so refinements inside the subgraph don't
        // leak back. Restored to parent_kna in the destructor.
        MaglevReducerMaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer,
            KnownNodeAspects::clone((*this).saved_kna.arrow()),
        );
        // We need to set a context, since this is unconditioned in the frame state.
        // It should never be used, since this will never be executed. Use a DeadValue
        // placeholder: frame-state bookkeeping can inspect it, but any attempt to
        // materialize or use it as a real operand hits UNREACHABLE.
        InterpreterFrameState::set(
            &raw mut (*this).base.variable_frame,
            Register::current_context(),
            &raw mut (*Graph::get_dead_value(MaglevReducerMaglevGraphOptimizer::graph((*this).base.reducer)))
                .base
                .base
                .base
                .base,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            // Pop self off the active-subgraph stack; parent is the enclosing subgraph.
            (*(*this).base.reducer).active_subgraph = (*this).parent;
            // A null exit block means every path through the subgraph ended abruptly
            // (deopt/throw), so there is no live exit to continue building from. Such a
            // subgraph is spliced in with a null exit and consumed as a truncating
            // splice.
            let exit_block = MaglevReducerMaglevGraphOptimizer::current_block((*this).base.reducer);
            let mut entry_block = *ZoneVector::<*mut BasicBlock>::index(&raw mut (*this).blocks, 0);
            // A live exit block may still hold new nodes the reducer buffered (e.g. a
            // constant-folded Select that emitted its taken arm inline); flush them into
            // the block before we inspect or splice it. An abrupt (null) exit already
            // flushed on its way out.
            if !exit_block.is_null() {
                MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block((*this).base.reducer);
            }
            let is_empty = entry_block == exit_block && ZoneVector::<*mut Node>::empty(BasicBlock::nodes(entry_block));
            // Jumps `from` (which must be live and control-less) into this subgraph's
            // entry block.
            let connect = SubgraphClosure { this_: this, entry_block: &raw mut entry_block };
            if !is_empty {
                if !(*this).parent.is_null() {
                    // Nested subgraph: splice directly into the enclosing subgraph, which
                    // continues building from our exit.
                    SubgraphClosure::call(&raw const connect, (*this).saved_block);
                    ZoneVector::<*mut BasicBlock>::insert_ptr_2(
                        &raw mut (*(*this).parent).blocks,
                        ZoneVector::<*mut BasicBlock>::end(&raw mut (*(*this).parent).blocks),
                        ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).blocks),
                        ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).blocks),
                    );
                    MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, exit_block);
                    MaglevReducerMaglevGraphOptimizer::set_new_node_position(
                        (*this).base.reducer,
                        BasicBlockPosition::end(),
                    );
                    // KNA stays as exit_block's merged aspects (set during Bind); our
                    // saved_kna is automatically returned to the pool by ~Subgraph().
                    break 'body;
                }
                if OptionalStorageBasePendingSplice_2::has_value_2(
                    &raw const (*(*this).base.reducer).pending_splice.base.base.base.base.base,
                ) {
                    // Sequential sibling within the same reduced node: chain onto the pending
                    // splice so it remains a single splice with one insertion point.
                    let pending = OptionalPendingSplice_2::deref_mut(&raw mut (*(*this).base.reducer).pending_splice);
                    SubgraphClosure::call(&raw const connect, (*pending).exit);
                    ZoneVector::<*mut BasicBlock>::insert_ptr_2(
                        &raw mut (*pending).all_blocks,
                        ZoneVector::<*mut BasicBlock>::end(&raw mut (*pending).all_blocks),
                        ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).blocks),
                        ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).blocks),
                    );
                    (*pending).exit = exit_block;
                } else {
                    {
                        rt::local!(t, ZoneVector<*mut BasicBlock>);
                        MaglevReducerMaglevGraphOptimizer::record_pending_splice(
                            (*this).base.reducer,
                            entry_block,
                            exit_block,
                            {
                                ZoneVector::<*mut BasicBlock>::construct_copy(t, &raw const (*this).blocks);
                                t
                            },
                        );
                    }
                }
            }
            MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, (*this).saved_block);
            MaglevReducerMaglevGraphOptimizer::set_new_node_position((*this).base.reducer, (*this).saved_position);
            MaglevReducerMaglevGraphOptimizer::set_known_node_aspects(
                (*this).base.reducer,
                unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(&raw mut (*this).saved_kna),
            );
            if (*this).parent.is_null() {
                swap_ref_6::<ZoneVectorI32PairNode>(
                    &raw mut (*this).stashed_nodes_at,
                    &raw mut (*(*this).base.reducer).new_nodes_at,
                );
                swap_ref_6::<ZoneVector<*mut Node>>(
                    &raw mut (*this).stashed_nodes_at_end,
                    &raw mut (*(*this).base.reducer).new_nodes_at_end,
                );
                if !is_empty {
                    MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block((*this).base.reducer);
                }
            }
        }
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::destroy::<(), (), ()>(&raw mut (*this).saved_kna);
        SubgraphBaseMaglevGraphOptimizer::destroy(this as *mut SubgraphBaseMaglevGraphOptimizer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubgraphClosure {
    pub this_: *mut SubgraphMaglevGraphOptimizer,
    pub entry_block: *mut *mut BasicBlock,
}

impl SubgraphClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, from: *mut BasicBlock) {
        let mut jump_ref = Zone::make::<BasicBlockRef>((*(*this).this_).zone, BasicBlockRef::new());
        let jump = NodeBase::make_usize_3::<*mut *mut BasicBlockRef, Jump, *mut *mut BasicBlockRef, 0>(
            (*(*this).this_).zone,
            /* input_count= */ 0,
            &raw mut jump_ref,
        );
        BasicBlockRef::bind(jump_ref, *(*this).entry_block);
        NodeBase::set_owner(&raw mut (*jump).base.base.base.base.base.base, from);
        BasicBlock::set_control_node(from, &raw mut (*jump).base.base.base.base.base);
        BasicBlock::set_predecessor(*(*this).entry_block, from);
    }
}

impl SubgraphMaglevGraphOptimizer {
    pub unsafe fn merge_into_label(
        this: *mut Self,
        label: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>,
        predecessor: *mut BasicBlock,
    ) {
        // Borrow active KNA into variable_frame so the merge sees it.
        InterpreterFrameState::set_known_node_aspects(
            &raw mut (*this).base.variable_frame,
            MaglevReducerMaglevGraphOptimizer::take_known_node_aspects((*this).base.reducer),
        );
        if (*label).variable_merge_state.is_null() {
            (*label).variable_merge_state = MergePointInterpreterFrameState::make(
                (*this).base.dummy_unit,
                &raw const (*this).base.variable_frame,
                /* merge_offset= */ 0,
                SubgraphBaseLabel::<Self, MaglevGraphOptimizer>::predecessor_count(label),
                predecessor,
                (*label).variable_liveness,
                ContextScopeInfo::from_nullopt_t(/* context_scope_info= */ NULLOPT),
            );
        } else {
            MergePointInterpreterFrameState::merge(
                (*label).variable_merge_state,
                MaglevReducerMaglevGraphOptimizer::graph((*this).base.reducer),
                MaglevReducerMaglevGraphOptimizer::is_tracing((*this).base.reducer),
                (*this).base.dummy_unit,
                &raw mut (*this).base.variable_frame,
                predecessor,
                ContextScopeInfo::from_nullopt_t(NULLOPT),
            );
        }
        MaglevReducerMaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer,
            InterpreterFrameState::take_known_node_aspects(&raw mut (*this).base.variable_frame),
        );
    }

    pub unsafe fn goto(this: *mut Self, label: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>) {
        let prev = MaglevReducerMaglevGraphOptimizer::current_block((*this).base.reducer);
        // inputs=
        rt::check!(
            !MaglevReducerMaglevGraphOptimizer::add_new_control_node_3::<*mut BasicBlockRef, Jump, BasicBlockRef>(
                (*this).base.reducer,
                initializer_list::<*mut ValueNode>::new(),
                &mut SubgraphBaseLabel::<Self, MaglevGraphOptimizer>::ref_(label)
            )
            .base
            .is_done_with_abort(),
            v8_fatal,
            c"!reducer_->AddNewControlNode<Jump>( {}, label->ref()) .IsDoneWithAbort()"
        );
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block((*this).base.reducer);
        Self::merge_into_label(this, label, prev);
        MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, std::ptr::null_mut::<BasicBlock>());
    }
}

impl Goto<MaglevGraphOptimizer> for SubgraphMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn goto(this: *mut Self, label: *mut SubgraphBaseLabel<SubgraphMaglevGraphOptimizer, MaglevGraphOptimizer>) {
        SubgraphMaglevGraphOptimizer::goto(this, label)
    }
}

impl SubgraphMaglevGraphOptimizer {
    pub unsafe fn bind(this: *mut Self, label: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>) {
        check_not_null!((*label).variable_merge_state, c"(label->variable_merge_state_) != nullptr");
        let merge_state = (*label).variable_merge_state;
        (*label).variable_merge_state = std::ptr::null_mut::<MergePointInterpreterFrameState>();
        // Materialize the merge block and stitch up Phis.
        let block = Zone::make::<BasicBlock>((*this).zone, BasicBlock::new(merge_state, (*this).zone));
        BasicBlockRef::bind(&raw mut (*label).ref_, block);
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*this).blocks, &raw const block);
        MergePointInterpreterFrameState::initialize_with_basic_block(merge_state, block);
        // Pull merged frame state + cloned KNA into variable_frame, then move the
        // cloned KNA onto the reducer as the active aspects while preserving
        // merge_state's unpolluted KNA for RecomputeKnownNodeAspectsProcessor when it
        // later walks the spliced blocks.
        InterpreterFrameState::copy_from(
            &raw mut (*this).base.variable_frame,
            (*this).base.dummy_unit,
            merge_state,
            /* preserve_known_node_aspects= */ true,
        );
        MaglevReducerMaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer,
            InterpreterFrameState::take_known_node_aspects(&raw mut (*this).base.variable_frame),
        );
        // Set predecessor IDs on the predecessor blocks' control nodes.
        if (*label).predecessor_count > 1 {
            let mut p: i32 = 0;
            while p < (*label).predecessor_count {
                BasicBlock::set_predecessor_id(MergePointInterpreterFrameState::predecessor_at(merge_state, p), p);
                p += 1;
            }
        }
        MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, block);
        MaglevReducerMaglevGraphOptimizer::set_new_node_position((*this).base.reducer, BasicBlockPosition::end());
    }
}

impl Bind<MaglevGraphOptimizer> for SubgraphMaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, label: *mut SubgraphBaseLabel<SubgraphMaglevGraphOptimizer, MaglevGraphOptimizer>) {
        SubgraphMaglevGraphOptimizer::bind(this, label)
    }
}

impl SubgraphMaglevGraphOptimizer {
    pub unsafe fn goto_if_impl<ControlNodeT: Copy, Args0: Copy, const N: u16>(
        this: *mut Self,
        jump_target: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>,
        jump_on_true: bool,
        control_inputs: initializer_list<*mut ValueNode>,
        args: *mut Operation,
    ) -> ReduceResult
    where
        ControlNodeT: Construct_3<Operation> + KInputRepresentations_2,
    {
        let prev = MaglevReducerMaglevGraphOptimizer::current_block((*this).base.reducer);
        let fallthrough = Zone::make::<BasicBlock>(
            (*this).zone,
            BasicBlock::new(/* state= */ std::ptr::null_mut::<MergePointInterpreterFrameState>(), (*this).zone),
        );
        let fallthrough_ref = Zone::make::<BasicBlockRef>((*this).zone, BasicBlockRef::new());
        let mut true_ref: *mut BasicBlockRef = if jump_on_true {
            SubgraphBaseLabel::<Self, MaglevGraphOptimizer>::ref_(jump_target)
        } else {
            fallthrough_ref
        };
        let mut false_ref: *mut BasicBlockRef = if jump_on_true {
            fallthrough_ref
        } else {
            SubgraphBaseLabel::<Self, MaglevGraphOptimizer>::ref_(jump_target)
        };
        let r = MaglevReducerMaglevGraphOptimizer::add_new_control_node_2::<ControlNodeT, Args0, *mut BasicBlockRef, N>(
            (*this).base.reducer,
            control_inputs,
            args,
            &raw mut true_ref,
            &raw mut false_ref,
        );
        if r.base.is_done_with_abort() {
            return r;
        }
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block((*this).base.reducer);
        BasicBlockRef::bind(fallthrough_ref, fallthrough);
        BasicBlock::set_predecessor(fallthrough, prev);
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*this).blocks, &raw const fallthrough);
        Self::merge_into_label(this, jump_target, prev);
        MaglevReducerMaglevGraphOptimizer::set_current_block((*this).base.reducer, fallthrough);
        MaglevReducerMaglevGraphOptimizer::set_new_node_position((*this).base.reducer, BasicBlockPosition::end());
        ReduceResult::done()
    }

    pub unsafe fn goto_if_true<ControlNodeT: Copy, Args0: Copy, const N: u16>(
        this: *mut Self,
        true_target: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>,
        control_inputs: initializer_list<*mut ValueNode>,
        args: *mut Operation,
    ) -> ReduceResult
    where
        ControlNodeT: Construct_3<Operation> + KInputRepresentations_2,
    {
        Self::goto_if_impl::<ControlNodeT, Args0, N>(
            this,
            true_target,
            /* jump_on_true= */ true,
            control_inputs,
            args,
        )
    }

    pub unsafe fn goto_if_false<ControlNodeT: Copy, Args0: Copy, const N: u16>(
        this: *mut Self,
        false_target: *mut SubgraphBaseLabel<Self, MaglevGraphOptimizer>,
        control_inputs: initializer_list<*mut ValueNode>,
        args: *mut Operation,
    ) -> ReduceResult
    where
        ControlNodeT: Construct_3<Operation> + KInputRepresentations_2,
    {
        Self::goto_if_impl::<ControlNodeT, Args0, N>(
            this,
            false_target,
            /* jump_on_true= */ false,
            control_inputs,
            args,
        )
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut Graph,
        kna_processor: *mut RecomputeKnownNodeAspectsProcessor,
        ranges: *mut NodeRanges,
    ) {
        MaglevReducerMaglevGraphOptimizer::construct(
            &raw mut (*this).reducer,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).kna_processor = kna_processor;
        (*this).ranges = ranges;
        (*this).loop_depth = 0;
        <ZoneMap<*mut ValueNode, Range>>::construct(&raw mut (*this).block_range_refinements, Graph::zone(graph));
        (*this).removed_identities = ZoneVector::<*mut Identity>::new(Graph::zone(graph));
    }

    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        // Only drop the Identity's forwarding use when nothing references it
        // anymore, otherwise the unwrapped node would be left without a use and
        // could be swept by dead node elimination.
        for identity in rt::values(
            ZoneVector::<*mut Identity>::begin(&raw mut (*this).removed_identities),
            ZoneVector::<*mut Identity>::end(&raw mut (*this).removed_identities),
        ) {
            if ValueNode::is_used(&raw const (*identity).base.base.base.base) {
                continue;
            }
            ValueNode::remove_use(NodeBase::input_node(&raw mut (*identity).base.base.base.base.base.base, 0));
        }
        ZoneVector::<*mut Identity>::clear(&raw mut (*this).removed_identities);
    }
}

pub trait PreProcessBasicBlock: Sized {
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl MaglevGraphOptimizer {
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(olivf): Support allocation folding across control flow.
        MaglevReducerMaglevGraphOptimizer::clear_current_allocation_block(&raw mut (*this).reducer);
        MaglevReducerMaglevGraphOptimizer::set_current_block(&raw mut (*this).reducer, block);
        // TODO(victorgomes): Consider propagating refinements downstream the control
        // flow graph.
        MapRange::clear(&raw mut (*this).block_range_refinements.base);
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl::<u32>(
                    TraceLogger::shl_i8::<17>(
                        TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::Yellow),
                        rt::literal(b"Entering block b\0"),
                    ),
                    BasicBlock::id(block),
                );
            }
        }
        if BasicBlock::is_loop(block) {
            (*this).loop_depth = (*this).loop_depth.wrapping_add(1);
        }
        BlockProcessResult::Continue
    }
}

impl PreProcessBasicBlock for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevGraphOptimizer::pre_process_basic_block(this, block)
    }
}

pub trait PostProcessBasicBlock: Sized {
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl MaglevGraphOptimizer {
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerMaglevGraphOptimizer::flush_nodes_to_block(&raw mut (*this).reducer);
        BlockProcessResult::Continue
    }
}

impl PostProcessBasicBlock for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevGraphOptimizer::post_process_basic_block(this, block)
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn pre_process_node(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        trace!(
            this,
            TraceColor::DarkCyan,
            rt::literal(b"Processing \0"),
            &PrintNodeLabel::new(node as *const NodeBase),
            rt::literal(b": \0"),
            &PrintNode::new(node as *const NodeBase, false, false)
        );
        MaglevReducerMaglevGraphOptimizer::reset_period_throwing_node(&raw mut (*this).reducer);
        if MaglevReducerMaglevGraphOptimizer::has_graph_labeller(&raw const (*this).reducer) {
            MaglevReducerMaglevGraphOptimizer::set_current_provenance(
                &raw mut (*this).reducer,
                *MaglevGraphLabeller::get_node_provenance(
                    MaglevReducerMaglevGraphOptimizer::graph_labeller(&raw const (*this).reducer),
                    Self::current_node(this),
                ),
            );
        }
        MaglevReducerMaglevGraphOptimizer::set_new_node_position(
            &raw mut (*this).reducer,
            BasicBlockPosition::at(ProcessingState::node_index(state)),
        );
    }

    pub unsafe fn post_process_node(this: *mut Self, node: *mut Node) {
        let allocation_block = NodeBase::try_cast::<AllocationBlock, { NodeBase::OPCODE_OF_ALLOCATION_BLOCK as u16 }>(
            node as *mut NodeBase,
        );
        if !allocation_block.is_null() {
            // This allocation is now the most recent young allocation, so it is the
            // only block that subsequent allocations may be folded into.
            MaglevReducerMaglevGraphOptimizer::set_current_allocation_block(&raw mut (*this).reducer, allocation_block);
        } else if NodeBase::properties(node as *const NodeBase).can_allocate()
            || NodeBase::properties(node as *const NodeBase).can_deopt()
            || NodeBase::properties(node as *const NodeBase).can_throw()
        {
            MaglevReducerMaglevGraphOptimizer::clear_current_allocation_block(&raw mut (*this).reducer);
        }
    }

    /// Phis are treated differently since they are not stored directly in the
    /// basic block.
    pub unsafe fn pre_process_node_phi(this: *mut Self, phi: *mut Phi, state: *const ProcessingState) {
        trace!(
            this,
            TraceColor::DarkCyan,
            rt::literal(b"Processing \0"),
            &PrintNodeLabel::new(&raw const (*phi).base.base),
            rt::literal(b": \0"),
            &PrintNode::new(&raw const (*phi).base.base, false, false)
        );
    }

    pub unsafe fn post_process_node_phi(this: *mut Self, p1: *mut Phi) {}

    /// Control nodes are singletons in the basic block.
    pub unsafe fn pre_process_node_control_node(
        this: *mut Self,
        node: *mut ControlNode,
        state: *const ProcessingState,
    ) {
        MaglevReducerMaglevGraphOptimizer::set_new_node_position(&raw mut (*this).reducer, BasicBlockPosition::end());
        trace!(
            this,
            TraceColor::DarkCyan,
            rt::literal(b"Processing \0"),
            &PrintNodeLabel::new(node as *const NodeBase),
            rt::literal(b": \0"),
            &PrintNode::new(node as *const NodeBase, false, false)
        );
    }

    pub unsafe fn post_process_node_control_node(this: *mut Self, p1: *mut ControlNode) {}

    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevReducerMaglevGraphOptimizer::broker(&raw const (*this).reducer)
    }

    pub unsafe fn get_range(this: *mut Self, node: *mut ValueNode) -> optional<Range> {
        if (*this).ranges.is_null() {
            return optional::new();
        }
        let range = NodeRanges::get(
            (*this).ranges,
            MaglevReducerMaglevGraphOptimizer::current_block(&raw const (*this).reducer),
            node,
        );
        let it = MapRange::find_ptr(&raw mut (*this).block_range_refinements.base, &raw const node);
        if eq::<*mut ValueNode, Range, TreeNodeRange>(it, MapRange::end(&raw mut (*this).block_range_refinements.base))
        {
            return optional::from_v(range);
        }
        let refined = Range::intersect(range, (*__map_iterator::<TreeIteratorRange>::arrow(&raw const it)).second);
        optional::from_v_ref(if refined.is_empty() { range } else { refined })
    }

    pub unsafe fn record_bounds_check_refinement(
        this: *mut Self,
        condition: AssertCondition,
        index: *mut ValueNode,
        length: *mut ValueNode,
    ) {
        if !matches!(condition, AssertCondition::UnsignedLessThan) {
            return;
        }
        if (*this).ranges.is_null() {
            return;
        }
        if is_constant_node(NodeBase::opcode(&raw const (*index).base.base)) {
            return;
        }
        let length_range = NodeRanges::get(
            (*this).ranges,
            MaglevReducerMaglevGraphOptimizer::current_block(&raw const (*this).reducer),
            length,
        );
        if !length_range.is_int32() {
            return;
        }
        let mut min = Range::min(&raw const length_range);
        let mut max = Range::max(&raw const length_range);
        if optional::<isize>::value_or_isize(&raw const min, &mut -1) < 0
            || optional::<isize>::value_or_isize(&raw const max, &mut 0) < 1
        {
            return;
        }
        if !min.to_bool()
            || !max.to_bool()
            || *optional::<isize>::deref_mut(&raw mut min) < 0
            || *optional::<isize>::deref_mut(&raw mut max) < 1
        {
            return;
        }
        let mut refined = Range::with_max(0, (*optional::<isize>::deref_mut(&raw mut max)).wrapping_sub(1));
        let it = MapRange::find_ptr(&raw mut (*this).block_range_refinements.base, &raw const index);
        if ne::<*mut ValueNode, Range, TreeNodeRange>(it, MapRange::end(&raw mut (*this).block_range_refinements.base))
        {
            let narrower =
                Range::intersect((*__map_iterator::<TreeIteratorRange>::arrow(&raw const it)).second, refined);
            if !narrower.is_empty() {
                refined = narrower;
            }
        }
        MapRange::insert_or_assign(&raw mut (*this).block_range_refinements.base, &raw const index, &raw mut refined);
    }

    pub unsafe fn is_range_less_equal(this: *mut Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        if (*this).ranges.is_null() {
            return false;
        }
        NodeRanges::is_less_equal_constraint(
            (*this).ranges,
            MaglevReducerMaglevGraphOptimizer::current_block(&raw const (*this).reducer),
            lhs,
            rhs,
        )
    }

    pub unsafe fn overwrite_with(this: *mut Self, opcode: Opcode) -> ProcessResult {
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_4::<Opcode>(
                    TraceLogger::shl_i8::<7>(
                        TraceLogger::shl_4::<*const PrintNodeLabel>(
                            TraceLogger::shl_i8::<13>(
                                TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                                rt::literal(b"Overwriting \0"),
                            ),
                            &PrintNodeLabel::new(Self::current_node(this)),
                        ),
                        rt::literal(b" with \0"),
                    ),
                    opcode,
                );
            }
        }
        NodeBase::overwrite_with_with_new_opcode(
            Self::current_node(this),
            opcode,
            optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_nullopt_t(NULLOPT),
        );
        // Since we've changed the type of the node, we need to trigger a revisit,
        // otherwise the next processors would see a stale static type for this node
        // and will thus wrongly treat it as a node of the old type instead of the new
        // one.
        ProcessResult::Revisit
    }

    pub unsafe fn replace_with(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        // If current node is not a value node, we shouldn't try to replace it.
        check_2!(NodeBase::cast::<ValueNode>(Self::current_node(this)), c"current_node()->Cast<ValueNode>()");
        if MaglevReducerMaglevGraphOptimizer::has_pending_splice(&raw const (*this).reducer) {
            if Self::is_tracing(this) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                        t.live()
                    });
                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                        TraceLogger::shl_i8::<24>(
                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                            rt::literal(b"Splicing subgraph into \0"),
                        ),
                        &PrintNodeLabel::new(Self::current_node(this)),
                    );
                }
            }
        }
        if NodeBase::properties(Self::current_node(this)).can_throw() {
            // Merge the throwing-edge known-node-aspects into the catch handler, which
            // may still be reachable via other throwing nodes. But only keep it
            // reachable through this reduction if a node emitted while lowering can
            // still throw to it (e.g. lowering to `if (c) { throw } return Bar`).
            // Otherwise it is now dead and must not be force-kept reachable.
            RecomputeKnownNodeAspectsProcessor::process_throwing_node(
                (*this).kna_processor,
                Self::current_node(this),
                /* mark_handler_reachable= */
                MaglevReducerMaglevGraphOptimizer::period_added_throwing_node(&raw const (*this).reducer),
            );
        }
        let current_value = NodeBase::cast::<ValueNode>(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl_4::<*const PrintNodeLabel>(
                            TraceLogger::shl_i8::<7>(
                                TraceLogger::shl_4::<*const PrintNodeLabel>(
                                    TraceLogger::shl_i8::<11>(
                                        TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                                        rt::literal(b"Replacing \0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*current_value).base.base),
                                ),
                                rt::literal(b" with \0"),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base, false, false),
                );
            }
        }
        // Automatically convert node to the same representation of current_node.
        let result = MaglevReducerMaglevGraphOptimizer::convert_input_to(
            &raw mut (*this).reducer,
            node,
            NodeBase::properties(&raw const (*current_value).base.base).value_representation(),
        );
        if result.base.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        NodeBase::overwrite_with_identity_to(&raw mut (*current_value).base.base, result.base.value());
        ProcessResult::Remove
    }

    pub unsafe fn remove_current_node(this: *mut Self) -> ProcessResult {
        NodeBase::clear_inputs(Self::current_node(this));
        ProcessResult::Remove
    }

    pub unsafe fn unwrap_inputs(this: *mut Self) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(Self::current_node(this)) {
            'next: {
                let input = NodeBase::input(Self::current_node(this), i).node();
                if input.is_null() {
                    break 'next;
                }
                NodeBase::change_input(Self::current_node(this), i, ValueNode::unwrap_identities_and_phis(input));
            }
            i += 1;
        }
    }

    pub unsafe fn get_constant_with_representation(
        this: *mut Self,
        node: *mut ValueNode,
        use_repr: UseRepresentation,
        mut assumed_input_type: optional<u32>,
    ) -> *mut ValueNode {
        match use_repr {
            UseRepresentation::Int32 | UseRepresentation::TruncatedInt32 => {
                let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(&raw mut (*this).reducer, node);
                if cst.base.base.base.base.base.has_value() {
                    return MaglevReducerMaglevGraphOptimizer::get_int32_constant(
                        &raw mut (*this).reducer,
                        *optional::<i32>::value_mut(&raw mut cst),
                    ) as *mut ValueNode;
                }
                std::ptr::null_mut::<ValueNode>()
            }
            UseRepresentation::Float64 => {
                let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                );
                if cst.base.base.base.base.base.has_value() {
                    return &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant_float64(
                        &raw mut (*this).reducer,
                        *optional::<Float64>::value_mut(&raw mut cst),
                    ))
                    .base
                    .base
                    .base
                    .base;
                }
                std::ptr::null_mut::<ValueNode>()
            }
            UseRepresentation::HoleyFloat64 => {
                let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                );
                if cst.base.base.base.base.base.has_value() {
                    return &raw mut (*MaglevReducerMaglevGraphOptimizer::get_holey_float64_constant(
                        &raw mut (*this).reducer,
                        *optional::<Float64>::value_mut(&raw mut cst),
                    ))
                    .base
                    .base
                    .base
                    .base;
                }
                std::ptr::null_mut::<ValueNode>()
            }
            _ => std::ptr::null_mut::<ValueNode>(),
        }
    }
}

/// Returns the type check that `alt` is guaranteed to have already performed
/// on its tagged input node.
pub unsafe fn guaranteed_input_type(repr: UseRepresentation, alt: *mut ValueNode) -> NodeType {
    match repr {
        UseRepresentation::Int32 | UseRepresentation::Float64 => node_type::NUMBER,
        UseRepresentation::HoleyFloat64 => node_type::NUMBER_OR_UNDEFINED,
        // Unlike Int32/Float64, a Truncate node doesn't have a single fixed check,
        // it depends on its assumed_input_type.
        UseRepresentation::TruncatedInt32 => {
            let t = NodeBase::try_cast::<
                TruncateCheckedNumberOrOddballToInt32,
                { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 },
            >(&raw mut (*alt).base.base);
            if !t.is_null() {
                return TruncateCheckedNumberOrOddballToInt32::assumed_input_type(t);
            }
            let t = NodeBase::try_cast::<
                TruncateUnsafeNumberOrOddballToInt32,
                { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 },
            >(&raw mut (*alt).base.base);
            if !t.is_null() {
                return TruncateUnsafeNumberOrOddballToInt32::assumed_input_type(t);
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
        this: *mut Self,
        node: *mut ValueNode,
        alt: *mut ValueNode,
        repr: UseRepresentation,
        mut assumed_input_type: optional<u32>,
    ) -> bool {
        if !assumed_input_type.base.base.base.base.base.has_value() {
            return true;
        }
        // We cannot replace a stricter check with a weaker one, as subsequent
        // operations might rely on this node to deopt invalid inputs.
        MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            node,
            *optional::<u32>::deref_mut(&raw mut assumed_input_type),
            std::ptr::null_mut::<NodeType>(),
        ) || node_type_is(
            guaranteed_input_type(repr, alt),
            *optional::<u32>::deref_mut(&raw mut assumed_input_type),
            NodeTypeIsVariant::AllowNone,
        )
    }

    /// Returns a variant of the node with the value representation given. It
    /// returns nullptr if we need to emit a tagged conversion.
    pub unsafe fn get_untagged_value_with_representation(
        this: *mut Self,
        mut node: *mut ValueNode,
        use_repr: UseRepresentation,
        mut assumed_input_type: optional<u32>,
    ) -> MaybeReduceResult {
        if ValueNode::value_representation(node) == value_representation_from_use(use_repr)
            && Self::can_reuse_alternative(this, node, node, use_repr, assumed_input_type)
        {
            return MaybeReduceResult::from_node(node as *mut Node);
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, 0);
            return Self::get_untagged_value_with_representation(this, input, use_repr, assumed_input_type);
        }
        // We try getting constant before bailing out and/or calling the reducer,
        // since it does not emit a conversion node.
        let cst = Self::get_constant_with_representation(this, node, use_repr, assumed_input_type);
        if !cst.is_null() {
            return MaybeReduceResult::from_node(cst as *mut Node);
        }
        if ValueNode::is_tagged(node) {
            // Check if we already have a canonical conversion.
            let node_info =
                KnownNodeAspects::get_or_create_info_for(Self::known_node_aspects(this), Self::broker(this), node);
            let alternative = AlternativeNodes::get(NodeInfo::alternative_mut(node_info), use_repr);
            if !alternative.is_null()
                && Self::can_reuse_alternative(this, node, alternative, use_repr, assumed_input_type)
            {
                return MaybeReduceResult::from_node(alternative as *mut Node);
            }
            // If `node` is itself tagging an untagged value, convert that value
            // directly instead of untagging the tagged result.
            if NodeBase::is_conversion(&raw const (*node).base.base) {
                return Self::get_untagged_value_with_representation(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base, 0),
                    use_repr,
                    assumed_input_type,
                );
            }
            return MaybeReduceResult::new();
        }
        // TODO(victorgomes): The GetXXX functions may emit a conversion node that
        // might eager deopt. We need to find a correct eager deopt frame for them if
        // current_node does not have a deopt info.
        if !Self::can_eager_deopt(this) {
            return MaybeReduceResult::new();
        }
        if ValueNode::is_holey_float64(node)
            && assumed_input_type.base.base.base.base.base.has_value()
            && node_type_is(
                *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                node_type::NUMBER_OR_BOOLEAN,
                NodeTypeIsVariant::AllowNone,
            )
        {
            // holey_float64 can hold the hole or undefined, whereas the replaced node
            // checked that the input is a number (or boolean, which cannot occur in
            // holey_float64). Convert to Float64 first so CheckedHoleyFloat64ToFloat64
            // preserves the check that subsequent operations may rely on.
            get_value_or_abort_2!(
                node,
                MaglevReducerMaglevGraphOptimizer::get_float64_for_to_number(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type)
                )
            );
        }
        match use_repr {
            UseRepresentation::Int32 => {
                MaglevReducerMaglevGraphOptimizer::get_int32(&raw mut (*this).reducer, node, false).base
            }
            UseRepresentation::TruncatedInt32 => {
                MaglevReducerMaglevGraphOptimizer::get_truncated_int32_for_to_number(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                )
                .base
            }
            UseRepresentation::Float64 => {
                MaglevReducerMaglevGraphOptimizer::get_float64_for_to_number(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                )
                .base
            }
            UseRepresentation::HoleyFloat64 => {
                MaglevReducerMaglevGraphOptimizer::get_holey_float64_for_to_number(
                    &raw mut (*this).reducer,
                    node,
                    *optional::<u32>::deref_mut(&raw mut assumed_input_type),
                )
                .base
            }
            _ => MaybeReduceResult::new(),
        }
    }

    pub unsafe fn try_fold_int32_operation_shift_right_logical(
        this: *mut Self,
        node: *mut ValueNode,
    ) -> optional<ProcessResult> {
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_binary_operation::<
            { Operation::ShiftRightLogical as u8 },
        >(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.is_done() {
            return optional::<ProcessResult>::new_process_result();
        }
        if result.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        // ShiftRightLogical returns an Uint32 instead of an Int32. We don't have
        // any peephole optimizations for ShiftRightLogical, if we managed to fold
        // it, it must have been because both inputs were constants and we got a
        // Uint32Constant.
        check!(
            NodeBase::is::<{ NodeBase::OPCODE_OF_UINT32_CONSTANT as u16 }>(&raw const (*result.value()).base.base),
            c"result.value()->Is<Uint32Constant>()"
        );
        optional::from_v(Self::replace_with(this, result.value()))
    }

    pub unsafe fn try_fold_float64_operation_negate(this: *mut Self, node: *mut ValueNode) -> optional<ProcessResult> {
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_float64_unary_operation_for_to_number::<
            { Operation::Negate as u8 },
        >(
            &raw mut (*this).reducer, node_type::NUMBER, NodeBase::input_node(&raw mut (*node).base.base, 0)
        );
        if !result.is_done() {
            return optional::<ProcessResult>::new_process_result();
        }
        if result.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        let float64_result = MaglevReducerMaglevGraphOptimizer::get_float64(&raw mut (*this).reducer, result.value());
        if float64_result.base.is_done_with_abort() {
            return optional::from_v(ProcessResult::TruncateBlock);
        }
        optional::from_v(Self::replace_with(this, float64_result.base.value()))
    }

    pub unsafe fn fold_branch(
        this: *mut Self,
        current: *mut BasicBlock,
        branch_node: *mut BranchControlNode,
        if_true: bool,
    ) -> *mut Jump {
        let target: *mut BasicBlock =
            if if_true { BranchControlNode::if_true(branch_node) } else { BranchControlNode::if_false(branch_node) };
        let unreachable_block: *mut BasicBlock =
            if if_true { BranchControlNode::if_false(branch_node) } else { BranchControlNode::if_true(branch_node) };
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_i8::<2>(
                    TraceLogger::shl::<u32>(
                        TraceLogger::shl_i8::<16>(
                            TraceLogger::shl::<u32>(
                                TraceLogger::shl_i8::<6>(
                                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                                        TraceLogger::shl_i8::<16>(
                                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::Green),
                                            rt::literal(b"Folding branch \0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*branch_node).base.base.base),
                                    ),
                                    rt::literal(b" to b\0"),
                                ),
                                BasicBlock::id(target),
                            ),
                            rt::literal(b" (unreachable b\0"),
                        ),
                        BasicBlock::id(unreachable_block),
                    ),
                    rt::literal(b")\0"),
                );
            }
        }
        // Remove predecessor from unreachable block.
        if !BasicBlock::has_state(unreachable_block) {
            BasicBlock::set_predecessor(unreachable_block, std::ptr::null_mut::<BasicBlock>());
        } else {
            // Split-edge form guarantees that {unreachable_block} has a single
            // predecessor, which is {current}.
            MergePointInterpreterFrameState::remove_predecessor_at(BasicBlock::state(unreachable_block), 0);
        }
        // Update control node.
        let new_control_node = NodeBase::overwrite_with::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>(
            &raw mut (*branch_node).base.base.base,
        );
        UnconditionalControlNode::set_target(&raw mut (*new_control_node).base.base.base.base, target);
        // Cache predecessor id from the target in the unconditional jump.
        let predecessor_id: i32 = 0;
        UnconditionalControlNode::set_predecessor_id(&raw mut (*new_control_node).base.base.base.base, predecessor_id);
        Graph::set_may_have_unreachable_blocks(
            MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer),
            true,
        );
        new_control_node
    }

    pub unsafe fn abort_block(this: *mut Self, block: *mut BasicBlock, reason: AbortReason) -> ProcessResult {
        BasicBlock::overwrite_control_with_abort(block, reason);
        Graph::set_may_have_unreachable_blocks(
            MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer),
            true,
        );
        ProcessResult::Revisit
    }

    pub unsafe fn attach_exception_handler_info(this: *mut Self, node: *mut NodeBase) {
        let info = NodeBase::exception_handler_info(Self::current_node(this));
        if ExceptionHandlerInfo::should_lazy_deopt(info) {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::new(ExceptionHandlerInfo::LAZY_DEOPT),
            );
        } else if !ExceptionHandlerInfo::has_exception_handler(info) {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::new(ExceptionHandlerInfo::NO_EXCEPTION_HANDLER),
            );
        } else {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::with_catch_block_ref(
                    ExceptionHandlerInfo::catch_block(info),
                    ExceptionHandlerInfo::depth(info),
                ),
            );
        }
    }
}

impl AttachExceptionHandlerInfo for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn attach_exception_handler_info(this: *mut Self, node: *mut NodeBase) {
        MaglevGraphOptimizer::attach_exception_handler_info(this, node)
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn visit_assert_int32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_dynamic_value(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int32_is_smi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::is_valid::<i32>(*optional::<i32>::value_mut(&raw mut cst)) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, DeoptimizeReason::NotASmi);
        }
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if Range::smi().contains_range(*optional::<Range>::deref_mut_2(&raw mut range)) {
                return Self::remove_current_node(this);
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_uint32_is_smi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_uint32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::is_valid_u32(*optional::<u32>::value_mut(&raw mut cst)) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, DeoptimizeReason::NotASmi);
        }
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if Range::smi().contains_range(*optional::<Range>::deref_mut_2(&raw mut range)) {
                return Self::remove_current_node(this);
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int_ptr_is_smi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int_ptr_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::is_valid::<isize>(*optional::<isize>::value_mut(&raw mut cst)) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_float64_is_smi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            if is_smi_double(Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst))) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_holey_float64_is_smi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            if is_smi_double(Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst))) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, DeoptimizeReason::NotASmi);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_heap_object(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::ensure_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
                node_type::ANY_HEAP_OBJECT,
                DeoptimizeReason::Smi,
                std::ptr::null_mut::<NodeType>()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_int32_condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let lhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let rhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 1);
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_condition(
            &raw mut (*this).reducer,
            CheckInt32Condition::condition(node),
            lhs,
            rhs,
        );
        if result.to_bool() {
            return Self::remove_check_or_deopt(
                this,
                *optional::<bool>::value_mut(&raw mut result),
                CheckInt32Condition::deoptimize_reason(node),
            );
        }
        let r1 = Self::get_range(this, lhs);
        let r2 = Self::get_range(this, rhs);
        if optional::<Range>::to_bool_2(&raw const r1) && optional::<Range>::to_bool_2(&raw const r2) {
            let mut result = try_fold_compare_with_ranges(
                CheckInt32Condition::condition(node),
                *optional::<Range>::deref_2(&raw const r1),
                *optional::<Range>::deref_2(&raw const r2),
            );
            if result.to_bool() {
                return Self::remove_check_or_deopt(
                    this,
                    *optional::<bool>::value(&raw const result),
                    CheckInt32Condition::deoptimize_reason(node),
                );
            }
            if matches!(CheckInt32Condition::condition(node), AssertCondition::UnsignedLessThan)
                && (*optional::<Range>::arrow(&raw const r1)).is_uint32()
                && (*optional::<Range>::arrow(&raw const r2)).is_uint32()
                && Self::is_range_less_equal(this, lhs, rhs)
            {
                return Self::remove_current_node(this);
            }
        }
        Self::record_bounds_check_refinement(this, CheckInt32Condition::condition(node), lhs, rhs);
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_cache_indices_not_cleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_js_data_view_bounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_typed_array_bounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_typed_array_valid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn process_check_maps_check_maps_with_already_loaded_map(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        object_map: *mut ValueNode,
    ) -> ProcessResult {
        let object = NodeBase::input_node(node as *mut NodeBase, 0);
        let mut merger = KnownMapsMerger::<ZoneCompactSet<MapRef>>::new(
            Self::broker(this),
            MaglevReducerMaglevGraphOptimizer::zone(&raw const (*this).reducer),
            CheckMapsWithAlreadyLoadedMap::maps(node),
        );
        let result = MaglevReducerMaglevGraphOptimizer::try_fold_check_maps_map_ref(
            &raw mut (*this).reducer,
            object,
            object_map,
            CheckMapsWithAlreadyLoadedMap::maps(node),
            &raw mut merger,
        );
        if result.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if result.is_done() {
            return Self::remove_current_node(this);
        }
        if !KnownMapsMerger::<ZoneCompactSet<MapRef>>::update_known_node_aspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::deopt_and_truncate(this, DeoptimizeReason::WrongValue);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMaps>(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn visit_check_homomorphic_map(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigrationAndDeopt>(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn visit_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigration>(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn visit_check_maps_with_already_loaded_map(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps_check_maps_with_already_loaded_map(
            this,
            node,
            CheckMapsWithAlreadyLoadedMap::map_input(node).node(),
        )
    }

    pub unsafe fn visit_check_detectable_callable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_js_receiver_or_null_or_undefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::ensure_type(
                &raw mut (*this).reducer,
                input,
                node_type::JS_RECEIVER_OR_NULL_OR_UNDEFINED,
                DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined,
                std::ptr::null_mut::<NodeType>()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_not_hole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_check_not_hole(
                &raw mut (*this).reducer,
                CheckNotHole::object_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_not_undefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_holey_float64_not_hole_or_undefined(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
            &raw mut (*this).reducer,
            input,
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            return Self::remove_check_or_deopt(
                this,
                !(*optional::<Float64>::arrow_mut_2(&raw mut cst)).is_undefined_or_hole_nan(),
                DeoptimizeReason::HoleOrUndefined,
            );
        }
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::ensure_type(
                &raw mut (*this).reducer,
                input,
                node_type::NUMBER,
                DeoptimizeReason::HoleOrUndefined,
                std::ptr::null_mut::<NodeType>()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_smi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::SMI,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_number(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::NUMBER,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::STRING,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string_or_string_wrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::STRING_OR_STRING_WRAPPER,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_string_or_oddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::STRING_OR_ODDBALL,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_symbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if node_type_is(
            MaglevReducerMaglevGraphOptimizer::get_type(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::SYMBOL,
            NodeTypeIsVariant::AllowNone,
        ) {
            return Self::remove_current_node(this);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let constant = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
            &raw mut (*input).base.base,
        );
        if !constant.is_null() {
            return Self::remove_check_or_deopt(
                this,
                eq_object_ref(HeapConstant::object(constant).base, CheckValue::value(node).base),
                CheckValue::deoptimize_reason(node),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value_equals_int32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if *optional::<i32>::value_mut(&raw mut cst) == CheckValueEqualsInt32::value(node) {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, CheckValueEqualsInt32::deoptimize_reason(node));
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_float64_same_value(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let left = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst));
            let right = Float64::get_scalar(&CheckFloat64SameValue::value(node));
            let same_value: bool = if isnan_f64(left) && isnan_f64(right) {
                true
            } else {
                bit_cast::<f64, usize>(&raw const left) == bit_cast::<f64, usize>(&raw const right)
            };
            if same_value {
                return Self::remove_current_node(this);
            }
            return Self::deopt_and_truncate(this, CheckFloat64SameValue::deoptimize_reason(node));
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_value_equals_string(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_instance_type(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>(&raw const (*input).base.base) {
            if CheckInstanceType::first_instance_type(node) == instance_types::FIRST_JS_FUNCTION_TYPE
                && CheckInstanceType::last_instance_type(node) == instance_types::LAST_JS_FUNCTION_TYPE
            {
                // Don't need to emit this check, we know it is a closure.
                return Self::remove_current_node(this);
            }
        }
        if CheckInstanceType::first_instance_type(node) == instance_types::FIRST_JS_RECEIVER_TYPE
            && CheckInstanceType::last_instance_type(node) == instance_types::LAST_JS_RECEIVER_TYPE
        {
            remove_and_return_if_done!(
                this,
                MaglevReducerMaglevGraphOptimizer::ensure_type(
                    &raw mut (*this).reducer,
                    input,
                    node_type::JS_RECEIVER,
                    DeoptimizeReason::WrongInstanceType,
                    std::ptr::null_mut::<NodeType>()
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_maglev_type(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_assume_map(this: *mut Self, p1: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assume_type(this: *mut Self, p1: *mut AssumeType, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_retain(this: *mut Self, p1: *mut Retain, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_turbofan_static_assert(
        this: *mut Self,
        p1: *mut TurbofanStaticAssert,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_peeled(
        this: *mut Self,
        p1: *mut AssertPeeled,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_escape_analysis_elided(
        this: *mut Self,
        p1: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_major_gc_for_compiler_testing(
        this: *mut Self,
        p1: *mut MajorGCForCompilerTesting,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_debug_break(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_function_entry_stack_check(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generator_store(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<
                { FixedArray::MAX_LENGTH },
            >(&raw mut (*this).reducer, StoreFixedArrayElementWithWriteBarrier::index_input(node).node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<
                { FixedArray::MAX_LENGTH },
            >(&raw mut (*this).reducer, StoreFixedArrayElementNoWriteBarrier::index_input(node).node())
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_holey_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(
                &raw mut (*this).reducer,
                StoreFixedDoubleArrayElementT::<
                    StoreFixedHoleyDoubleArrayElement,
                    { ValueRepresentation::HoleyFloat64 as u8 },
                >::index_input(
                    node as *mut StoreFixedDoubleArrayElementT<
                        StoreFixedHoleyDoubleArrayElement,
                        { ValueRepresentation::HoleyFloat64 as u8 },
                    >
                )
                .node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(this, MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(&raw mut (*this).reducer, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::index_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node()));
        // A reduction can have replaced the value with one that carries the hole or
        // undefined NaN since the store chose not to canonicalize.
        let value = StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::value_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node();
        if ValueNode::may_be_hole_or_undefined_nan(value) {
            NodeBase::change_input(
                &raw mut (*node).base.base.base.base.base.base,
                VALUE_INDEX,
                MaglevReducerMaglevGraphOptimizer::add_new_node_no_input_conversion_float64_to_silenced_float64(
                    &raw mut (*this).reducer,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_fixed_double_array_hole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(
                &raw mut (*this).reducer,
                StoreFixedDoubleArrayHole::index_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32_data_view_element(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_double_data_view_element(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_context_slot_with_write_barrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_smi_context_cell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_int32_context_cell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_float64_context_cell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_handle_no_heap_writes_interrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_reduce_interrupt_budget_for_return(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::is_tdz_hole(ThrowReferenceErrorIfTdzHole::value_input(node).node()) {
            Tribool::True => Self::throw_and_truncate(
                this,
                ThrowFunction::ThrowAccessedUninitializedVariable,
                MaglevReducerMaglevGraphOptimizer::get_constant(
                    &raw mut (*this).reducer,
                    ThrowReferenceErrorIfTdzHole::name(node).base.base,
                ),
            ),
            Tribool::False => {
                // Not the hole; removing.
                Self::remove_current_node(this)
            }
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::is_tdz_hole(ThrowSuperNotCalledIfTdzHole::value_input(node).node()) {
            Tribool::True => {
                Self::throw_and_truncate(this, ThrowFunction::ThrowSuperNotCalled, std::ptr::null_mut::<ValueNode>())
            }
            Tribool::False => {
                // Not the hole; removing.
                Self::remove_current_node(this)
            }
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::is_tdz_hole(ThrowSuperAlreadyCalledIfNotTdzHole::value_input(node).node()) {
            Tribool::True => {
                // It is the hole; removing.
                Self::remove_current_node(this)
            }
            Tribool::False => Self::throw_and_truncate(
                this,
                ThrowFunction::ThrowSuperAlreadyCalledError,
                std::ptr::null_mut::<ValueNode>(),
            ),
            Tribool::Maybe => ProcessResult::Continue,
        }
    }

    pub unsafe fn visit_throw_if_not_callable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw_if_not_super_constructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_elements_kind_or_check_map(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_fulfill_promise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_and_store_array_element(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_identity(this: *mut Self, node: *mut Identity, state: *const ProcessingState) -> ProcessResult {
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
        ZoneVector::<*mut Identity>::push_back(&raw mut (*this).removed_identities, &raw const node);
        ProcessResult::Remove
    }

    pub unsafe fn visit_allocation_block(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_arguments_elements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_arguments_length(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_rest_length(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call(this: *mut Self, mut node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        let mut target = Call::target_input(node).node();
        let target_function = MaglevReducerMaglevGraphOptimizer::try_get_constant::<JSFunctionRef, JSFunction>(
            &raw mut (*this).reducer,
            target,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if !target_function.has_value() {
            return ProcessResult::Continue;
        }
        // Don't inline call_function stub across native contexts.
        if heap_refs::ne(
            JSFunctionRef::native_context(
                ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut target_function.arrow()),
                Self::broker(this),
            )
            .base
            .base
            .base,
            JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
        ) {
            return ProcessResult::Continue;
        }
        let mut shared = JSFunctionRef::shared(
            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut target_function.arrow()),
            Self::broker(this),
        );
        if is_class_constructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            // If we have a class constructor, we should raise an exception.
            return Self::throw_and_truncate(this, ThrowFunction::ThrowConstructorNonCallableError, target);
        }
        // Do not reduce calls to functions with break points.
        if SharedFunctionInfoRef::has_break_info(&raw const shared, Self::broker(this)) {
            return ProcessResult::Continue;
        }
        // Call's varargs slots are [receiver, arg0, arg1, ...]; CallKnownBuiltin
        // pulls receiver into a fixed input slot.
        if VarargsNodeTMixinCall::num_args_3(node as *const VarargsNodeTMixinCall) < 1 {
            return ProcessResult::Continue;
        }
        let receiver =
            VarargsNodeTMixinCall::arg::<{ FIXED_INPUT_COUNT_2 }>(node as *mut VarargsNodeTMixinCall, 0).node();
        let mut positional_arg_count =
            VarargsNodeTMixinCall::num_args_3(node as *const VarargsNodeTMixinCall).wrapping_sub(1);
        // Receiver conversion: CallKnownBuiltin expects a pre-converted receiver.
        // For native or strict callees, no conversion is needed. For sloppy
        // callees, kNullOrUndefined receivers are replaced by the global proxy;
        // otherwise we emit a runtime ConvertReceiver. Already-known JSReceivers
        // pass through unchanged.
        if ValueNode::is_any_hole_constant(receiver) {
            return Self::abort_and_truncate(this, AbortReason::Unreachable);
        }
        let receiver_mode = Call::receiver_mode(node);
        let converted_receiver_result = MaglevReducerMaglevGraphOptimizer::get_convert_receiver(
            &raw mut (*this).reducer,
            shared,
            receiver,
            receiver_mode,
        );
        if converted_receiver_result.base.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if !converted_receiver_result.base.is_done_with_value() {
            return ProcessResult::Continue;
        }
        let mut converted_receiver = converted_receiver_result.base.value();
        let mut context = MaglevReducerMaglevGraphOptimizer::get_constant(
            &raw mut (*this).reducer,
            JSFunctionRef::context(
                ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut target_function.arrow()),
                Self::broker(this),
            )
            .base
            .base,
        );
        let mut new_target =
            MaglevReducerMaglevGraphOptimizer::get_root_constant(&raw mut (*this).reducer, RootIndex::UndefinedValue)
                as *mut ValueNode;
        if SharedFunctionInfoRef::has_builtin_id(&raw const shared) {
            let mut builtin_id = SharedFunctionInfoRef::builtin_id(&raw const shared);
            if MaglevGraphBuilder::is_reducible_builtin(builtin_id) {
                rt::object!(args = CallArguments::construct_from_call(node));
                let reduction = MaglevReducerMaglevGraphOptimizer::try_reduce_builtin(
                    &raw mut (*this).reducer,
                    builtin_id,
                    Call::context_input(node).node(),
                    target_function.deref(),
                    args,
                    Call::feedback(node),
                );
                if reduction.is_done_with_abort() {
                    return ProcessResult::TruncateBlock;
                }
                if reduction.is_done_with_value() {
                    if Self::is_tracing(this) {
                        {
                            rt::temp!(t, Tracer);
                            rt::temp!(t_2, TraceLogger);
                            TraceLogger::construct(t_2.p(), {
                                MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                                t.live()
                            });
                            TraceLogger::shl_2::<*const i8, CharTraitsI8>(
                                TraceLogger::shl_i8::<5>(
                                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                                        TraceLogger::shl_i8::<10>(
                                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                                            rt::literal(b"Reducing \0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*node).base.base),
                                    ),
                                    rt::literal(b" to \0"),
                                ),
                                Builtins::name(builtin_id),
                            );
                        }
                    }
                    return Self::replace_with(this, reduction.value());
                }
                let input_count = (positional_arg_count as usize).wrapping_add(FIXED_INPUT_COUNT_4);
                let new_call = MaglevReducerMaglevGraphOptimizer::add_new_node_usize_js_dispatch_handle_strong_alias(
                    &raw mut (*this).reducer,
                    input_count,
                    &mut MaglevGraphOptimizerVisitCallClosure_2 {
                        positional_arg_count: &raw mut positional_arg_count,
                        node: &raw mut node,
                    },
                    &raw mut builtin_id,
                    &mut JSFunctionRef::dispatch_handle(ArrowOperatorHelper::<JSFunctionRef>::arrow(
                        &mut target_function.arrow(),
                    )),
                    &raw mut shared,
                    &raw mut target,
                    &raw mut context,
                    &raw mut converted_receiver,
                    &raw mut new_target,
                    Call::feedback(node),
                );
                if Self::is_tracing(this) {
                    {
                        rt::temp!(t, Tracer);
                        rt::temp!(t_2, TraceLogger);
                        TraceLogger::construct(t_2.p(), {
                            MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                            t.live()
                        });
                        TraceLogger::shl_i8::<2>(
                            TraceLogger::shl_2::<*const i8, CharTraitsI8>(
                                TraceLogger::shl_i8::<22>(
                                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                                        TraceLogger::shl_i8::<11>(
                                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                                            rt::literal(b"Promoting \0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*node).base.base),
                                    ),
                                    rt::literal(b" to CallKnownBuiltin(\0"),
                                ),
                                Builtins::name(builtin_id),
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                return Self::replace_with(this, new_call.base.value());
            }
        }
        // Promote to CallKnownJSFunction.
        let new_call = MaglevReducerMaglevGraphOptimizer::build_call_known_js_function(
            &raw mut (*this).reducer,
            JSFunctionRef::dispatch_handle(ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut target_function.arrow())),
            shared,
            target,
            context,
            converted_receiver,
            new_target,
            positional_arg_count,
            FunctionRef_7::new::<MaglevGraphOptimizerVisitCallClosure>(&MaglevGraphOptimizerVisitCallClosure {
                node: &raw mut node,
            }),
            Call::feedback(node),
        );
        let mut new_call_node = NodeBase::cast::<CallKnownJSFunction>(&raw mut (*new_call.base.value()).base.base);
        let mut feedback_cell = JSFunctionRef::raw_feedback_cell(
            ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut target_function.arrow()),
            Self::broker(this),
        );
        if !FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).to_bool() {
            return Self::replace_with(this, new_call_node as *mut ValueNode);
        }
        // TODO(victorgomes): Should we propagate call frequency from feedback?
        let call_frequency: f32 = 1.0;
        let mut current_unit: *const MaglevCompilationUnit = std::ptr::null::<MaglevCompilationUnit>();
        if (*NodeTMixinCallKnownJSFunction::properties::<CallKnownJSFunction>(
            new_call_node as *const NodeTMixinCallKnownJSFunction,
        ))
        .can_lazy_deopt()
        {
            current_unit = DeoptFrame::get_compilation_unit(DeoptInfo::top_frame(NodeBase::lazy_deopt_info(
                &raw mut (*new_call_node).base.base,
            ) as *mut DeoptInfo));
        }
        // Create and push MaglevCallSiteInfo
        // TODO(victorgomes): Investigate if we can avoid this copy.
        let arguments = Zone::allocate_vector::<*mut ValueNode>(
            MaglevReducerMaglevGraphOptimizer::zone(&raw const (*this).reducer),
            VarargsNodeTMixinCall::num_args_3(node as *const VarargsNodeTMixinCall) as usize,
        );
        *arguments.index(0) = converted_receiver;
        let mut i: i32 = 1;
        while i < VarargsNodeTMixinCall::num_args_3(node as *const VarargsNodeTMixinCall) {
            *arguments.index(i as usize) =
                VarargsNodeTMixinCall::arg::<{ FIXED_INPUT_COUNT_2 }>(node as *mut VarargsNodeTMixinCall, i).node();
            i += 1;
        }
        if !MaglevReducerMaglevGraphOptimizer::can_inline_call(
            &raw mut (*this).reducer,
            current_unit,
            shared,
            feedback_cell,
            call_frequency,
            arguments,
            CallKnownJSFunction::use_repr_hints(new_call_node),
        ) {
            return Self::replace_with(this, new_call_node as *mut ValueNode);
        }
        let mut catch_details = CatchBlockDetails::new();
        if ExceptionHandlerInfo::has_exception_handler(NodeBase::exception_handler_info(&raw mut (*node).base.base)) {
            let depth: i32 = if ExceptionHandlerInfo::should_lazy_deopt(NodeBase::exception_handler_info(
                &raw mut (*node).base.base,
            )) {
                0
            } else {
                ExceptionHandlerInfo::depth(NodeBase::exception_handler_info(&raw mut (*node).base.base))
                    .wrapping_add(1)
            };
            catch_details = CatchBlockDetails {
                ref_: ExceptionHandlerInfo::catch_block_ref_address(NodeBase::exception_handler_info(
                    &raw mut (*node).base.base,
                )),
                handler_builder: std::ptr::null_mut::<MaglevGraphBuilder>(),
                exception_handler_was_used: !ExceptionHandlerInfo::should_lazy_deopt(NodeBase::exception_handler_info(
                    &raw mut (*node).base.base,
                )),
                block_already_exists: true,
                deopt_frame_distance: depth,
            };
        }
        let mut bytecode_length =
            BytecodeArrayRef::length(&SharedFunctionInfoRef::get_bytecode_array(&raw const shared, Self::broker(this)));
        let mut score =
            ((call_frequency / bytecode_length as f32) as f64 * if (*this).loop_depth > 0 { 1.5 } else { 1.0 }) as f32;
        let is_small_function = bytecode_length
            < (*MaglevCompilationInfo::flags(Graph::compilation_info(MaglevReducerMaglevGraphOptimizer::graph(
                &raw const (*this).reducer,
            ))))
            .max_eager_inlined_bytecode;
        rt::scoped!(unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>, call_aspects = KnownNodeAspects::clone(Self::known_node_aspects(this)));
        *KnownNodeAspects::virtual_objects(call_aspects.arrow()) = DeoptFrame::get_virtual_objects(
            DeoptInfo::top_frame(NodeBase::lazy_deopt_info(&raw mut (*new_call_node).base.base) as *mut DeoptInfo),
        );
        // loop_effects
        // unobserved_context_slot_stores
        // peeled_iteration_count
        // is_eager_inline
        let call_site: *mut MaglevCallSiteInfo = {
            rt::temp!(t, MaglevCallerDetails);
            Zone::make_with_args_maglev_call_site_info(
                MaglevReducerMaglevGraphOptimizer::zone(&raw const (*this).reducer),
                {
                    let v = t.p();
                    (*v).arguments = vector_of_value_node(arguments);
                    (*v).deopt_frame = DeoptInfo::top_frame(NodeBase::lazy_deopt_info(
                        &raw mut (*new_call_node).base.base,
                    ) as *mut DeoptInfo);
                    (*v).known_node_aspects =
                        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(&raw mut call_aspects);
                    (*v).loop_effects = std::ptr::null_mut::<LoopEffects>();
                    ZoneUnorderedMapNodePtrValueNode::construct(
                        &raw mut (*v).unobserved_context_slot_stores,
                        MaglevReducerMaglevGraphOptimizer::zone(&raw const (*this).reducer),
                        0,
                    );
                    (*v).catch_block = catch_details;
                    (*v).loop_depth = (*this).loop_depth;
                    (*v).peeled_iteration_count = 0;
                    (*v).is_eager_inline = false;
                    (*v).is_small_function = is_small_function;
                    (*v).call_frequency = call_frequency;
                    (*v).parent_inlining_tree_debug_info = Graph::inlining_tree_debug_info(
                        MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer),
                    );
                    t.live()
                },
                &raw mut new_call_node,
                &raw mut feedback_cell,
                &raw mut score,
                &raw mut bytecode_length,
            )
        };
        MaglevReducerMaglevGraphOptimizer::push_inline_candidate(&raw mut (*this).reducer, call_site);
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_i8::<24>(
                    TraceLogger::shl_4::<*const PrintNodeLabel>(
                        TraceLogger::shl_i8::<11>(
                            TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                            rt::literal(b"Promoting \0"),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    rt::literal(b" to CallKnownJSFunction\0"),
                );
            }
        }
        Self::replace_with(this, new_call_node as *mut ValueNode)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizerVisitCallClosure_2 {
    pub positional_arg_count: *mut i32,
    pub node: *mut *mut Call,
}

impl MaglevGraphOptimizerVisitCallClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, call: *mut CallKnownBuiltin) -> ReduceResult {
        let mut i: i32 = 0;
        while i < *(*this).positional_arg_count {
            VarargsNodeTMixinCallKnownBuiltin::set_arg::<{ FIXED_INPUT_COUNT_4 }>(
                call as *mut VarargsNodeTMixinCallKnownBuiltin,
                i,
                VarargsNodeTMixinCall::arg::<{ FIXED_INPUT_COUNT_2 }>(
                    *(*this).node as *mut VarargsNodeTMixinCall,
                    i + 1,
                )
                .node(),
            );
            i += 1;
        }
        ReduceResult::done()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizerVisitCallClosure {
    pub node: *mut *mut Call,
}

impl MaglevGraphOptimizerVisitCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> ReduceResult {
        ReduceResult::done_with_node(
            VarargsNodeTMixinCall::arg::<{ FIXED_INPUT_COUNT_2 }>(
                *(*this).node as *mut VarargsNodeTMixinCall,
                i.wrapping_add(1),
            )
            .node() as *mut Node,
        )
    }
}

impl
    maglev_graph_builder::Call<
        *const MaglevGraphOptimizerVisitCallClosure,
        i32,
        ReduceResult,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for MaglevGraphOptimizerVisitCallClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: i32) -> ReduceResult { MaglevGraphOptimizerVisitCallClosure::call(this, i) }
}

impl MaglevGraphOptimizer {
    pub unsafe fn visit_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match CallBuiltin::builtin(node) {
            builtin::InstanceOf => {
                let object = NodeBase::input_node(&raw mut (*node).base.base, 0);
                let callable = NodeBase::input_node(&raw mut (*node).base.base, 1);
                let context = NodeBase::input_node(&raw mut (*node).base.base, 2);
                let callable_cst = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
                    &raw mut (*callable).base.base,
                );
                if !callable_cst.is_null() {
                    if ObjectRef::is_js_object(&HeapConstant::object(callable_cst).base) {
                        replace_and_return_if_done!(
                            this,
                            MaglevReducerMaglevGraphOptimizer::try_build_fast_instance_of(
                                &raw mut (*this).reducer,
                                context,
                                object,
                                ObjectRef::as_js_object(&HeapConstant::object(callable_cst).base),
                                std::ptr::null_mut::<ValueNode>(),
                                MAX_BOUND_FUNCTION_DEPTH
                            )
                        );
                    }
                }
            }
            builtin::OrdinaryHasInstance => {
                let callable = NodeBase::input_node(&raw mut (*node).base.base, 0);
                let object = NodeBase::input_node(&raw mut (*node).base.base, 1);
                let context = NodeBase::input_node(&raw mut (*node).base.base, 2);
                let callable_cst = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
                    &raw mut (*callable).base.base,
                );
                if !callable_cst.is_null() {
                    if ObjectRef::is_js_object(&HeapConstant::object(callable_cst).base) {
                        replace_and_return_if_done!(
                            this,
                            MaglevReducerMaglevGraphOptimizer::try_build_fast_ordinary_has_instance(
                                &raw mut (*this).reducer,
                                context,
                                object,
                                ObjectRef::as_js_object(&HeapConstant::object(callable_cst).base),
                                std::ptr::null_mut::<ValueNode>(),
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
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct_forward_varargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_runtime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_with_array_like(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_with_spread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_api_function(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_js_function(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if !ValueNode::is_undefined_value(CallKnownJSFunction::new_target_input(node).node())
            && SharedFunctionInfo::construct_as_builtin(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(node)).arrow().arrow(),
            )
        {
            // The invariant of such builtin targets is that the return value is a
            // JSReceiver. Set the type accordingly here.
            let _cmp = cmp_ne_impl_ensure_type_result(
                KnownNodeAspects::ensure_type(
                    Self::known_node_aspects(this),
                    Self::broker(this),
                    node as *mut ValueNode,
                    node_type::JS_RECEIVER,
                    std::ptr::null_mut::<NodeType>(),
                ),
                EnsureTypeResult::Contradiction,
            );
            rt::check!(_cmp, v8_fatal, c"known_node_aspects().EnsureType(broker(), node, NodeType::kJSReceiver) != EnsureTypeResult::kContradiction");
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_known_builtin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let target = CallKnownBuiltin::target_input(node).node();
        let target_function = MaglevReducerMaglevGraphOptimizer::try_get_constant::<JSFunctionRef, JSFunction>(
            &raw mut (*this).reducer,
            target,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if !target_function.has_value() {
            return ProcessResult::Continue;
        }
        rt::object!(args = CallArguments::construct_from_call_known_builtin(node));
        let reduction = MaglevReducerMaglevGraphOptimizer::try_reduce_builtin(
            &raw mut (*this).reducer,
            CallKnownBuiltin::builtin_id(node),
            CallKnownBuiltin::context_input(node).node(),
            target_function.deref(),
            args,
            CallKnownBuiltin::feedback_source(node),
        );
        if !reduction.is_done() {
            return ProcessResult::Continue;
        }
        if reduction.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if Self::is_tracing(this) {
            {
                rt::temp!(t, Tracer);
                rt::temp!(t_2, TraceLogger);
                TraceLogger::construct(t_2.p(), {
                    MaglevReducerMaglevGraphOptimizer::tracer(t.p(), &raw const (*this).reducer);
                    t.live()
                });
                TraceLogger::shl_2::<*const i8, CharTraitsI8>(
                    TraceLogger::shl_i8::<10>(
                        TraceLogger::shl_4::<*const PrintNodeLabel>(
                            TraceLogger::shl_i8::<10>(
                                TraceLogger::shl_4::<TraceColor>(t_2.live(), TraceColor::DarkGreen),
                                rt::literal(b"Reducing \0"),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        rt::literal(b" builtin \0"),
                    ),
                    Builtins::name(CallKnownBuiltin::builtin_id(node)),
                );
            }
        }
        Self::replace_with(this, reduction.value())
    }

    pub unsafe fn visit_returned_value(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_call_self(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_construct_result(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Consider optimizing other cases, too.
        if ValueNode::is_undefined_value(CheckConstructResult::construct_result_input(node).node()) {
            return Self::replace_with(this, CheckConstructResult::implicit_receiver_input(node).node());
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_check_derived_construct_result(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_construct_with_spread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_convert_receiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_convert_hole_to_undefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_array_literal(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_shallow_array_literal(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_object_literal(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_shallow_object_literal(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_function_context(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_closure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_fast_create_closure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_regexp_literal(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_delete_property(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_extend_properties_backing_store(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_inlined_allocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_for_in_prepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_for_in_next(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generator_restore_register(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_iterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_second_returned_value(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_template_object(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_has_in_prototype_chain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let prototype = MaglevReducerMaglevGraphOptimizer::try_get_constant_heap_object(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, HasInPrototypeChain::PROTOTYPE_INDEX),
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if prototype.to_bool() {
            replace_and_return_if_done!(
                this,
                MaglevReducerMaglevGraphOptimizer::try_build_fast_has_in_prototype_chain(
                    &raw mut (*this).reducer,
                    NodeBase::input_node(
                        &raw mut (*node).base.base.base.base.base.base,
                        HasInPrototypeChain::OBJECT_INDEX
                    ),
                    prototype.deref()
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_initial_value(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Set the type for the `this` register in sloppy mode.
        let unit = MaglevCompilationInfo::toplevel_compilation_unit(Graph::compilation_info(
            MaglevReducerMaglevGraphOptimizer::graph(&raw const (*this).reducer),
        )) as *const MaglevCompilationUnit;
        if InitialValue::source(node).eq(Register::from_parameter_index(0))
            && is_sloppy(SharedFunctionInfoRef::language_mode(&MaglevCompilationUnit::shared_function_info(unit)))
        {
            let node_info = KnownNodeAspects::get_or_create_info_for(
                Self::known_node_aspects(this),
                Self::broker(this),
                node as *mut ValueNode,
            );
            NodeInfo::intersect_type(node_info, node_type::JS_RECEIVER);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_tagged_field(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if LoadTaggedField::offset(node) as usize == offset_of!(HeapObject, map) {
            let constant = MaglevReducerMaglevGraphOptimizer::try_get_constant_heap_object(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base, 0),
                std::ptr::null_mut::<*mut ValueNode>(),
            );
            if constant.to_bool() {
                let map = HeapObjectRef::map(
                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut constant.arrow()),
                    Self::broker(this),
                );
                if MapRef::is_stable(&raw const map) {
                    CompilationDependencies::depend_on_stable_map(JSHeapBroker::dependencies(Self::broker(this)), map);
                    return Self::replace_with(
                        this,
                        MaglevReducerMaglevGraphOptimizer::get_constant(&raw mut (*this).reducer, map.base.base),
                    );
                }
            }
        }
        if LoadTaggedField::offset(node) as usize == offset_of!(JSFunction, feedback_cell) {
            let input = NodeBase::try_cast::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::replace_with(
                    this,
                    MaglevReducerMaglevGraphOptimizer::get_constant(
                        &raw mut (*this).reducer,
                        FastCreateClosure::feedback_cell(input).base.base,
                    ),
                );
            }
            let input = NodeBase::try_cast::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::replace_with(
                    this,
                    MaglevReducerMaglevGraphOptimizer::get_constant(
                        &raw mut (*this).reducer,
                        CreateClosure::feedback_cell(input).base.base,
                    ),
                );
            }
        }
        if LoadTaggedField::offset(node) as usize == offset_of!(JSFunction, context) {
            let input = NodeBase::try_cast::<FastCreateClosure, { NodeBase::OPCODE_OF_FAST_CREATE_CLOSURE as u16 }>(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::replace_with(this, FastCreateClosure::context_input(input).node());
            }
            let input = NodeBase::try_cast::<CreateClosure, { NodeBase::OPCODE_OF_CREATE_CLOSURE as u16 }>(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::replace_with(this, CreateClosure::context_input(input).node());
            }
        }
        if !LoadTaggedField::property_key(node).is_none() {
            replace_and_return_if_done_2!(
                this,
                KnownNodeAspects::try_find_loaded_property_with_constness(
                    Self::known_node_aspects(this),
                    LoadTaggedField::value_input(node).node(),
                    LoadTaggedField::property_key(node),
                    LoadTaggedField::constness(node)
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_context_slot_no_cells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_load_context_slot::<LoadContextSlotNoCells>(this, node)
    }

    pub unsafe fn visit_load_context_slot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_load_context_slot::<LoadContextSlot>(this, node)
    }

    pub unsafe fn visit_load_float64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_int32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_tagged_field_by_field_index(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            LoadFixedArrayElement::index_input(node).node(),
        );
        if cst.to_bool() {
            replace_and_return_if_done!(
                this,
                MaglevReducerMaglevGraphOptimizer::try_build_load_fixed_array_element_constant_index(
                    &raw mut (*this).reducer,
                    LoadFixedArrayElement::elements_input(node).node(),
                    *optional::<i32>::value_mut(&raw mut cst),
                    LoadFixedArrayElement::load_type(node)
                )
            );
        }
        let cached = KnownNodeAspects::try_find_tagged_keyed_property(
            Self::known_node_aspects(this),
            LoadFixedArrayElement::elements_input(node).node(),
            LoadFixedArrayElement::index_input(node).node(),
        );
        if !cached.is_null() {
            if cached != node && LoadFixedArrayElement::load_type(cached) == LoadFixedArrayElement::load_type(node) {
                return Self::replace_with(this, &raw mut (*cached).base.base.base.base);
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(
                &raw mut (*this).reducer,
                LoadFixedDoubleArrayElement::index_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_holey_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        remove_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::abort_if_invalid_fixed_array_index_value_node::<{ MAX_LENGTH }>(
                &raw mut (*this).reducer,
                LoadHoleyFixedDoubleArrayElement::index_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_int32_data_view_element(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_uint32_data_view_element(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_data_view_element(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_typed_array_length(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !is_rab_gsab_typed_array_elements_kind(LoadTypedArrayLength::elements_kind(node)) {
            let constness: PropertyConstness = if (*V8_FLAGS.p()).track_array_buffer_views.to_bool() {
                PropertyConstness::Mutable
            } else {
                PropertyConstness::Const
            };
            replace_and_return_if_done_2!(
                this,
                KnownNodeAspects::try_find_loaded_property_with_constness(
                    Self::known_node_aspects(this),
                    LoadTypedArrayLength::value_input(node).node(),
                    PropertyKey::typed_array_length(),
                    constness
                )
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_data_view_byte_length(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*V8_FLAGS.p()).track_array_buffer_views.to_bool() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        replace_and_return_if_done_2!(
            this,
            KnownNodeAspects::try_find_loaded_property_with_constness(
                Self::known_node_aspects(this),
                LoadDataViewByteLength::value_input(node).node(),
                PropertyKey::array_buffer_view_byte_length(),
                constness
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_data_view_data_pointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*V8_FLAGS.p()).track_array_buffer_views.to_bool() {
            PropertyConstness::Mutable
        } else {
            PropertyConstness::Const
        };
        replace_and_return_if_done_2!(
            this,
            KnownNodeAspects::try_find_loaded_property_with_constness(
                Self::known_node_aspects(this),
                LoadDataViewDataPointer::value_input(node).node(),
                PropertyKey::array_buffer_view_data_pointer(),
                constness
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_signed_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_unsigned_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_signed_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_unsigned_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_enum_cache_length(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_global(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_named_generic(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_dictionary_field(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_load_named_from_super_generic(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_migrate_map_if_needed(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_named_generic(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_define_named_own_generic(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_in_array_literal_generic(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_store_global(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_keyed_generic(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_keyed_generic(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_define_keyed_own_generic(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_register_input(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::is_valid::<i32>(*optional::<i32>::value_mut(&raw mut cst)) {
                return Self::replace_with(
                    this,
                    MaglevReducerMaglevGraphOptimizer::get_int32_constant(
                        &raw mut (*this).reducer,
                        *optional::<i32>::value_mut(&raw mut cst),
                    ) as *mut ValueNode,
                );
            }
        }
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if Range::smi().contains_range(*optional::<Range>::deref_mut_2(&raw mut range)) {
                return Self::replace_with(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_int32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if Range::smi().contains_range(*optional::<Range>::deref_mut_2(&raw mut range)) {
                return Self::replace_with_initializer_list::<UnsafeSmiTagInt32, UnsafeSmiTagInt32>(
                    this,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_uint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_int32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_uint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_internalized_string(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_object_to_index(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            Self::get_untagged_value_with_representation(
                this,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
                UseRepresentation::Int32,
                optional::<u32>::new_2()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int32_to_uint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut constant = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if constant.to_bool() {
            return if *optional::<i32>::deref_mut(&raw mut constant) >= 0 {
                Self::replace_with(
                    this,
                    MaglevReducerMaglevGraphOptimizer::get_uint32_constant(
                        &raw mut (*this).reducer,
                        *optional::<i32>::deref_mut(&raw mut constant),
                    ) as *mut ValueNode,
                )
            } else {
                Self::deopt_and_truncate(this, DeoptimizeReason::NotUint32)
            };
        }
        // A non-negative int32 value converts to uint32 without deopting.
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if Range::min(optional::<Range>::arrow_mut(&raw mut range)).base.base.base.base.base.has_value()
                && *optional::<isize>::deref_mut_3(&mut Range::min(optional::<Range>::arrow_mut(&raw mut range))) >= 0
            {
                return Self::replace_with_initializer_list::<UnsafeInt32ToUint32, UnsafeInt32ToUint32>(
                    this,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_int32_to_uint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut constant = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if constant.to_bool() {
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_uint32_constant(
                    &raw mut (*this).reducer,
                    *optional::<i32>::deref_mut(&raw mut constant),
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_uint32_to_int32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A uint32 value that provably fits in int32 converts without deopting.
        let mut range = Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            if (*optional::<Range>::arrow_mut(&raw mut range)).is_int32() {
                return Self::replace_with_initializer_list::<TruncateUint32ToInt32, TruncateUint32ToInt32>(
                    this,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int_ptr_to_int32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_int_ptr_to_uint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int32_to_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_uint32_to_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_uint32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_int_ptr_to_float64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_uint32_to_int32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_holey_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_uint8_clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_uint8_clamped(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_number(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !matches!(Int32ToNumber::conversion_mode(node), NumberConversionMode::ForceHeapNumber) {
            replace_and_return_if_done_2!(
                this,
                Self::try_smi_tag::<
                    UnsafeSmiTagInt32,
                    { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT32 as u16 },
                    { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 },
                    { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT32 as u16 },
                >(this, Int32ToNumber::value_input(node))
            );
        }
        Self::register_untagged_alternative::<{ ValueRepresentation::Int32 as u8 }>(
            this,
            &raw mut (*node).base.base.base.base,
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_to_number(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // No untagged alternative slot for uint32, so nothing to register.
        replace_and_return_if_done_2!(
            this,
            Self::try_smi_tag::<
                UnsafeSmiTagUint32,
                { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_UINT32 as u16 },
                { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_UINT32 as u16 },
                { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_UINT32 as u16 },
            >(this, Uint32ToNumber::value_input(node))
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_to_number(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // No untagged alternative slot for intptr, so nothing to register.
        replace_and_return_if_done_2!(
            this,
            Self::try_smi_tag::<
                UnsafeSmiTagIntPtr,
                { ADD_NEW_NODE_OR_GET_EQUIVALENT_OP_UNSAFE_SMI_TAG_INT_PTR as u16 },
                { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT_PTR as u16 },
                { ADD_EXPRESSION_OP_UNSAFE_SMI_TAG_INT_PTR as u16 },
            >(this, IntPtrToNumber::value_input(node))
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_count_leading_zeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_int32_count_leading_zeros(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_count_leading_zeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_count_leading_zeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_float64_count_leading_zeros(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_to_boolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_tagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::register_untagged_alternative::<{ ValueRepresentation::Float64 as u8 }>(
            this,
            &raw mut (*node).base.base.base.base,
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_to_tagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::register_untagged_alternative::<{ ValueRepresentation::HoleyFloat64 as u8 }>(
            this,
            &raw mut (*node).base.base.base.base,
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_smi_untag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            UseRepresentation::Int32,
            optional::<u32>::new_2(),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_to_int32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            UseRepresentation::Int32,
            optional::<u32>::new_2(),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_unsafe_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::TruncatedInt32,
            optional::<u32>::from_v(TruncateUnsafeNumberOrOddballToInt32::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::Float64,
            optional::<u32>::from_v(UnsafeNumberOrOddballToFloat64::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            UseRepresentation::Float64,
            optional::<u32>::from_v(node_type::NUMBER),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::HoleyFloat64,
            optional::<u32>::from_v(UnsafeNumberOrOddballToHoleyFloat64::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_checked_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::TruncatedInt32,
            optional::<u32>::from_v(TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::TruncateUnsafeNumberOrOddballToInt32);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::Float64,
            optional::<u32>::from_v(CheckedNumberOrOddballToFloat64::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            CheckedNumberOrOddballToFloat64::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::UnsafeNumberOrOddballToFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            UseRepresentation::HoleyFloat64,
            optional::<u32>::from_v(CheckedNumberOrOddballToHoleyFloat64::assumed_input_type(node)),
        );
        if is_done_with_value(res) {
            return Self::replace_with(this, value(res));
        } else if is_done_with_abort(res) {
            return ProcessResult::TruncateBlock;
        }
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            CheckedNumberOrOddballToHoleyFloat64::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::UnsafeNumberOrOddballToHoleyFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_untag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constant = NodeBase::try_cast::<SmiConstant, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>(
            &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        );
        if !constant.is_null() {
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_int32_constant(
                    &raw mut (*this).reducer,
                    SmiConstant::value(constant).value(),
                ) as *mut ValueNode,
            );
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
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::SMI,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::UnsafeSmiUntag);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_number_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let maybe_alt = Self::get_untagged_value_with_representation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            UseRepresentation::Float64,
            optional::<u32>::from_v(node_type::NUMBER),
        );
        if maybe_alt.is_done_with_value() {
            let alt = maybe_alt.value();
            // If the alternative check is weaker then the current node, then
            // we should not elide it.
            // TODO(victorgomes): consider having a to_number alternative?
            if !NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(
                &raw const (*alt).base.base,
            ) && !NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>(
                &raw const (*alt).base.base,
            ) {
                return Self::replace_with(this, alt);
            }
        } else if maybe_alt.is_done_with_abort() {
            return ProcessResult::TruncateBlock;
        }
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::UnsafeNumberToFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_holey_float64_to_float64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_holey_float64_to_float64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unsafe_float64_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        // A reduction can have replaced the input with one that carries the hole or
        // undefined NaN since the widen was chosen, and widening those would give
        // them back their meaning.
        if ValueNode::may_be_hole_or_undefined_nan(UnsafeFloat64ToHoleyFloat64::value_input(node).node()) {
            return Self::overwrite_with(this, Opcode::ChangeFloat64ToHoleyFloat64);
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_silenced_float64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_change_float64_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_logical_not(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_logical_not(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_pending_message(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_at(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_equal(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_length(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_reduce_string_length(
                &raw mut (*this).reducer,
                StringLength::string_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_index_of(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_locale_compare_intl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Lowered to an inline ASCII fast path by Turboshaft (see
        // MachineLoweringReducer::REDUCE(StringLocaleCompareIntl)).
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_concat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_cons_string_map(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_unwrap_string_wrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_boolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_to_boolean_no_flip(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_boolean_logical_not(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_to_boolean_flip(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_allocate_elements_array(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_equal(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_not_equal(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_instance_of(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_build_fast_instance_of_with_feedback(
                &raw mut (*this).reducer,
                TestInstanceOf::context_input(node).node(),
                TestInstanceOf::object_input(node).node(),
                TestInstanceOf::callable_input(node).node(),
                *TestInstanceOf::feedback(node)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_undetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_test_undetectable(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_test_type_of(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_test_type_of(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base, 0),
                TestTypeOf::literal(node)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_name(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_number_or_numeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_object(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_to_string(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_transition_elements_kind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_string(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_number_to_string(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_to_string(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_number_to_string(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_smi_to_string(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_number_to_string(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_number_to_string(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_number_to_string(
                &raw mut (*this).reducer,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_update_js_array_length(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let length = UpdateJSArrayLength::length_input(node).node();
        let index = UpdateJSArrayLength::index_input(node).node();
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_condition(
            &raw mut (*this).reducer,
            AssertCondition::UnsignedLessThan,
            index,
            length,
        );
        if result.to_bool() {
            if *optional::<bool>::value_mut(&raw mut result) {
                return Self::replace_with(this, length);
            }
        }
        let r_index = Self::get_range(this, index);
        let r_length = Self::get_range(this, length);
        if optional::<Range>::to_bool_2(&raw const r_index) && optional::<Range>::to_bool_2(&raw const r_length) {
            let mut result = try_fold_compare_with_ranges(
                AssertCondition::UnsignedLessThan,
                *optional::<Range>::deref_2(&raw const r_index),
                *optional::<Range>::deref_2(&raw const r_length),
            );
            if result.to_bool() {
                if *optional::<bool>::value(&raw const result) {
                    return Self::replace_with(this, length);
                }
            }
            if (*optional::<Range>::arrow(&raw const r_index)).is_uint32()
                && (*optional::<Range>::arrow(&raw const r_length)).is_uint32()
                && Self::is_range_less_equal(this, index, length)
            {
                return Self::replace_with(this, length);
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_get_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_heap_constant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_holey_float64_constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int_ptr_constant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_root_constant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_smi_constant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_tagged_index_constant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_trusted_constant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_uint32_constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_abs_with_overflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): try_fold_int32_operation can emit a CheckInt32Condition
        // which needs an eager deopt point. We need to propagate this information.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply_overflown_bits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::Add as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        let mut lhs_range =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const lhs_range) {
            let mut rhs_range =
                Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional::<Range>::to_bool_2(&raw const rhs_range) {
                if Range::add(
                    *optional::<Range>::deref_mut_2(&raw mut lhs_range),
                    *optional::<Range>::deref_mut_2(&raw mut rhs_range),
                )
                .is_int32()
                {
                    return Self::replace_with_initializer_list_2::<
                        Int32Add,
                        { NodeBase::OPCODE_OF_INT32_ADD as u16 },
                        { Operation::Add as u8 },
                    >(
                        this,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                            ] as *const [*mut ValueNode; 2]
                                as *const *mut ValueNode,
                            __size: 2,
                        },
                    );
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::Subtract as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        let mut lhs_range =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const lhs_range) {
            let mut rhs_range =
                Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional::<Range>::to_bool_2(&raw const rhs_range) {
                if Range::sub(
                    *optional::<Range>::deref_mut_2(&raw mut lhs_range),
                    *optional::<Range>::deref_mut_2(&raw mut rhs_range),
                )
                .is_int32()
                {
                    return Self::replace_with_initializer_list_2::<
                        Int32Subtract,
                        { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 },
                        { Operation::Subtract as u8 },
                    >(
                        this,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                            ] as *const [*mut ValueNode; 2]
                                as *const *mut ValueNode,
                            __size: 2,
                        },
                    );
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_multiply_with_overflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::Multiply as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        let mut lhs_range =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const lhs_range) {
            let mut rhs_range =
                Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional::<Range>::to_bool_2(&raw const rhs_range) {
                if Range::mul(
                    *optional::<Range>::deref_mut_2(&raw mut lhs_range),
                    *optional::<Range>::deref_mut_2(&raw mut rhs_range),
                )
                .is_int32()
                {
                    let lhs_can_be_zero = le(&Range::min(optional::<Range>::arrow_mut(&raw mut lhs_range)), &0)
                        && ge_isize(&Range::max(optional::<Range>::arrow_mut(&raw mut lhs_range)), &0);
                    let rhs_can_be_zero = le(&Range::min(optional::<Range>::arrow_mut(&raw mut rhs_range)), &0)
                        && ge_isize(&Range::max(optional::<Range>::arrow_mut(&raw mut rhs_range)), &0);
                    let lhs_can_be_neg = lt_isize(&Range::min(optional::<Range>::arrow_mut(&raw mut lhs_range)), &0);
                    let rhs_can_be_neg = lt_isize(&Range::min(optional::<Range>::arrow_mut(&raw mut rhs_range)), &0);
                    let can_be_neg_zero = (lhs_can_be_zero && rhs_can_be_neg) || (rhs_can_be_zero && lhs_can_be_neg);
                    if !can_be_neg_zero {
                        return Self::replace_with_initializer_list_2::<
                            Int32Multiply,
                            { NodeBase::OPCODE_OF_INT32_MULTIPLY as u16 },
                            { Operation::Multiply as u8 },
                        >(
                            this,
                            initializer_list::<*mut ValueNode> {
                                __begin: &[
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                                ] as *const [*mut ValueNode; 2]
                                    as *const *mut ValueNode,
                                __size: 2,
                            },
                        );
                    }
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_divide_with_overflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::Divide as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_modulus_with_overflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::Modulus as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        // x % (2^k) == x & (2^k - 1) for x >= 0, and neither the minus-zero nor
        // the zero-divisor deopt can fire. The result of % follows the sign of the
        // dividend, so a negative divisor of the same magnitude reduces the same way.
        let mut rhs_cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if rhs_cst.to_bool() {
            let abs_rhs: isize = if *optional::<i32>::deref_mut(&raw mut rhs_cst) < 0 {
                -(*optional::<i32>::deref_mut(&raw mut rhs_cst) as isize)
            } else {
                *optional::<i32>::deref_mut(&raw mut rhs_cst) as isize
            };
            if is_power_of_two_isize(abs_rhs) {
                let mut lhs_range =
                    Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
                if optional::<Range>::to_bool_2(&raw const lhs_range) {
                    if (*optional::<Range>::arrow_mut(&raw mut lhs_range)).is_int32()
                        && *optional::<isize>::deref_mut_3(&mut Range::min(optional::<Range>::arrow_mut(
                            &raw mut lhs_range,
                        ))) >= 0
                    {
                        return Self::replace_with_initializer_list_2::<
                            Int32BitwiseAnd,
                            { NodeBase::OPCODE_OF_INT32_BITWISE_AND as u16 },
                            { Operation::BitwiseAnd as u8 },
                        >(
                            this,
                            initializer_list::<*mut ValueNode> {
                                __begin: &[
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                    MaglevReducerMaglevGraphOptimizer::get_int32_constant(
                                        &raw mut (*this).reducer,
                                        (abs_rhs - 1) as i32,
                                    ) as *mut ValueNode,
                                ] as *const [*mut ValueNode; 2]
                                    as *const *mut ValueNode,
                                __size: 2,
                            },
                        );
                    }
                }
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_and(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::BitwiseAnd as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_or(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::BitwiseOr as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_xor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::BitwiseXor as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::ShiftLeft as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation::<{ Operation::ShiftRight as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation_shift_right_logical(
            this,
            &raw mut (*node).base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_bitwise_not(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation_2::<{ Operation::BitwiseNot as u8 }>(
            this,
            &raw mut (*node).base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_negate_with_overflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation_2::<{ Operation::Negate as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_increment_with_overflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation_2::<{ Operation::Increment as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        let mut range =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            // TODO(victorgomes): We should actually DCHECK(is_int32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if (*optional::<Range>::arrow_mut(&raw mut range)).is_int32()
                && *optional::<isize>::deref_mut_3(&mut Range::max(optional::<Range>::arrow_mut(&raw mut range)))
                    != 2147483647
            {
                return Self::replace_with_initializer_list::<
                    Int32Increment,
                    Int32Unary<Int32Increment, { Operation::Increment as u8 }>,
                >(
                    this,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_decrement_with_overflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_int32_operation_2::<{ Operation::Decrement as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        let mut range =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional::<Range>::to_bool_2(&raw const range) {
            // TODO(victorgomes): We should actually DCHECK(is_int32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if (*optional::<Range>::arrow_mut(&raw mut range)).is_int32()
                && *optional::<isize>::deref_mut_3(&mut Range::min(optional::<Range>::arrow_mut(&raw mut range)))
                    != (-2147483647i32 - 1) as isize
            {
                return Self::replace_with_initializer_list::<
                    Int32Decrement,
                    Int32Unary<Int32Decrement, { Operation::Decrement as u8 }>,
                >(
                    this,
                    initializer_list::<*mut ValueNode> {
                        __begin: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                );
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_compare_operation(
            &raw mut (*this).reducer,
            Int32Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_boolean_constant(
                    &raw mut (*this).reducer,
                    *optional::<bool>::value_mut(&raw mut result),
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_int32_to_boolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            let value = *optional::<i32>::value_mut(&raw mut cst) != 0;
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_boolean_constant(
                    &raw mut (*this).reducer,
                    if Int32ToBoolean::flip(node) { !value } else { value },
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            return Self::replace_with(
                this,
                &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant(
                    &raw mut (*this).reducer,
                    abs_f64(Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst))),
                ))
                .base
                .base
                .base
                .base,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Add as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Subtract as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Multiply as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Divide as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Exponentiate as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation::<{ Operation::Modulus as u8 }>(
            this,
            &raw mut (*node).base.base.base.base.base
        ));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        return_if_success!(Self::try_fold_float64_operation_negate(this, &raw mut (*node).base.base.base.base));
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_round_to_float32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            Float64RoundToFloat32::value_input(node).node(),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst)) as f32;
            return Self::replace_with(
                this,
                &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant(
                    &raw mut (*this).reducer,
                    value as f64,
                ))
                .base
                .base
                .base
                .base,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let mut value = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst));
            match Float64Round::kind(node) {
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
            return Self::replace_with(
                this,
                &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant(&raw mut (*this).reducer, value))
                    .base
                    .base
                    .base
                    .base,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_float64_compare_operation(
            &raw mut (*this).reducer,
            Float64Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_boolean_constant(
                    &raw mut (*this).reducer,
                    *optional::<bool>::value_mut(&raw mut result),
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_same_value(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut left = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER,
        );
        if !left.to_bool() {
            return ProcessResult::Continue;
        }
        let mut right = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
            node_type::NUMBER,
        );
        if !right.to_bool() {
            return ProcessResult::Continue;
        }
        Self::replace_with(
            this,
            MaglevReducerMaglevGraphOptimizer::get_boolean_constant(
                &raw mut (*this).reducer,
                Object::same_number_value(
                    Float64::get_scalar(optional::<Float64>::arrow_mut_2(&raw mut left)),
                    Float64::get_scalar(optional::<Float64>::arrow_mut_2(&raw mut right)),
                ),
            ) as *mut ValueNode,
        )
    }

    pub unsafe fn visit_float64_to_boolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst));
            let boolean_value = value != 0.0 && !isnan_f64(value);
            return Self::replace_with(
                this,
                MaglevReducerMaglevGraphOptimizer::get_boolean_constant(
                    &raw mut (*this).reducer,
                    if Float64ToBoolean::flip(node) { !boolean_value } else { boolean_value },
                ) as *mut ValueNode,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_float64_min(
                &raw mut (*this).reducer,
                Float64Min::left_input(node).node(),
                Float64Min::right_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_float64_max(
                &raw mut (*this).reducer,
                Float64Max::left_input(node).node(),
                Float64Max::right_input(node).node()
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_ieee754_unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_float64_ieee754_unary(
                &raw mut (*this).reducer,
                Float64Ieee754Unary::ieee_function(node),
                NodeBase::input_node(&raw mut (*node).base.base, 0)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_ieee754_binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        replace_and_return_if_done!(
            this,
            MaglevReducerMaglevGraphOptimizer::try_fold_float64_ieee754_binary(
                &raw mut (*this).reducer,
                Float64Ieee754Binary::ieee_function(node),
                NodeBase::input_node(&raw mut (*node).base.base, 0),
                NodeBase::input_node(&raw mut (*node).base.base, 1)
            )
        );
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            return Self::replace_with(
                this,
                &raw mut (*MaglevReducerMaglevGraphOptimizer::get_float64_constant(
                    &raw mut (*this).reducer,
                    rt::math::sqrt(Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst))),
                ))
                .base
                .base
                .base
                .base,
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_increment(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checked_smi_decrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_add(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_binary_operation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_compare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_bigint_negate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_subtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_multiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_divide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_modulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_exponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_and(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_or(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_xor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_left(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_right(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_shift_right_logical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_bitwise_not(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_negate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_increment(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_decrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_equal(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_strict_equal(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_less_than(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_less_than_or_equal(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_greater_than(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_generic_greater_than_or_equal(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_builtin_string_from_char_code(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_builtin_string_prototype_char_code_or_code_point_at(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_create_fast_array_elements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_new_cons_string(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_map_prototype_get(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_map_prototype_get_int32_key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_set_prototype_has(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_weak_map_prototype_get(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_slice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_string_substring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_object_is_array(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_process_wasm_argument(
        this: *mut Self,
        p1: *mut ProcessWasmArgument,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Identity node used to carry an eager deopt frame state for JS-to-Wasm
        // wrapper inlining (crbug.com/493307329). No optimization needed.
        ProcessResult::Continue
    }

    pub unsafe fn visit_abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_trap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_return(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_deopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_smi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>(&raw const (*input).base.base) {
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, true);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_root_constant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(&raw const (*input).base.base) {
            let match_ = RootConstant::index(NodeBase::cast::<RootConstant>(&raw mut (*input).base.base))
                == BranchIfRootConstant::root_index(node);
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if is_constant_node(NodeBase::opcode(&raw const (*input).base.base)) {
            if ValueNode::is_any_hole_constant(input) {
                return Self::abort_block(this, ProcessingState::block(state), AbortReason::Unreachable);
            }
            let condition = from_constant_to_bool(
                MaglevReducerMaglevGraphOptimizer::local_isolate(&raw const (*this).reducer),
                input,
            );
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, condition);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            BranchIfInt32ToBooleanTrue::condition_input(node).node(),
        );
        if cst.to_bool() {
            let condition_value = *optional::<i32>::value_mut(&raw mut cst) != 0;
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                condition_value,
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_bitwise_and_non_zero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int32_constant(
            &raw mut (*this).reducer,
            BranchIfInt32BitwiseAndNonZero::value_input(node).node(),
        );
        if cst.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional::<i32>::value_mut(&raw mut cst) & BranchIfInt32BitwiseAndNonZero::mask(node)) != 0,
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int_ptr_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_int_ptr_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional::<isize>::value_mut(&raw mut cst) != 0,
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_float64_constant(
            &raw mut (*this).reducer,
            BranchIfFloat64ToBooleanTrue::condition_input(node).node(),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst));
            let condition_value = value != 0.0 && !isnan_f64(value);
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                condition_value,
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_holey_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
            &raw mut (*this).reducer,
            BranchIfHoleyFloat64ToBooleanTrue::condition_input(node).node(),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            let result: bool = if (*optional::<Float64>::value_mut(&raw mut cst)).is_undefined_or_hole_nan() {
                false
            } else {
                let value = Float64::get_scalar(optional::<Float64>::value_mut(&raw mut cst));
                value != 0.0 && !isnan_f64(value)
            };
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, result);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional::<Float64>::value_mut(&raw mut cst)).is_undefined_or_hole_nan(),
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_is_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducerMaglevGraphOptimizer::try_get_holey_float64_constant(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            node_type::NUMBER_OR_ODDBALL,
        );
        if cst.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional::<Float64>::value_mut(&raw mut cst)).is_undefined_or_hole_nan(),
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_reference_equal(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let left = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let right = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if left == right {
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, true);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_typed_array_bounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(mrcvtl): We could try to fold this if index and length are constant.
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_int32_compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_int32_compare_operation(
            &raw mut (*this).reducer,
            BranchIfInt32Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional::<bool>::value_mut(&raw mut result),
            );
            return ProcessResult::Revisit;
        }
        let mut r1 =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        let mut r2 =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
        if optional::<Range>::to_bool_2(&raw const r1) && optional::<Range>::to_bool_2(&raw const r2) {
            let condition =
                assert_condition_from_operation(BranchIfInt32Compare::operation(node), /* is_unsigned= */ false);
            let mut result = try_fold_compare_with_ranges(
                condition,
                *optional::<Range>::deref_mut_2(&raw mut r1),
                *optional::<Range>::deref_mut_2(&raw mut r2),
            );
            if result.to_bool() {
                Self::fold_branch(
                    this,
                    ProcessingState::block(state),
                    &raw mut (*node).base.base.base.base,
                    *optional::<bool>::value_mut(&raw mut result),
                );
                return ProcessResult::Revisit;
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_uint32_compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_uint32_compare_operation(
            &raw mut (*this).reducer,
            BranchIfUint32Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional::<bool>::value_mut(&raw mut result),
            );
            return ProcessResult::Revisit;
        }
        let mut r1 =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        let mut r2 =
            Self::get_range(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
        if optional::<Range>::to_bool_2(&raw const r1) && optional::<Range>::to_bool_2(&raw const r2) {
            let condition =
                assert_condition_from_operation(BranchIfUint32Compare::operation(node), /* is_unsigned= */ true);
            let mut result = try_fold_compare_with_ranges(
                condition,
                *optional::<Range>::deref_mut_2(&raw mut r1),
                *optional::<Range>::deref_mut_2(&raw mut r2),
            );
            if result.to_bool() {
                Self::fold_branch(
                    this,
                    ProcessingState::block(state),
                    &raw mut (*node).base.base.base.base,
                    *optional::<bool>::value_mut(&raw mut result),
                );
                return ProcessResult::Revisit;
            }
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_float64_compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducerMaglevGraphOptimizer::try_fold_float64_compare_operation(
            &raw mut (*this).reducer,
            BranchIfFloat64Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            Self::fold_branch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional::<bool>::value_mut(&raw mut result),
            );
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_undefined_or_null(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducerMaglevGraphOptimizer::try_get_constant_heap_object(
            &raw mut (*this).reducer,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_ = ObjectRef::is_undefined(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut cst.arrow()) as *const ObjectRef
            ) || ObjectRef::is_null(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut cst.arrow()) as *const ObjectRef
            );
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return ProcessResult::Revisit;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(&raw const (*input).base.base) {
            let index = RootConstant::index(NodeBase::cast::<RootConstant>(&raw mut (*input).base.base));
            let match_ = matches!(index, RootIndex::UndefinedValue | RootIndex::NullValue);
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_undetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducerMaglevGraphOptimizer::try_get_constant_heap_object(
            &raw mut (*this).reducer,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_ = MapRef::is_undetectable(&HeapObjectRef::map(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut cst.arrow()),
                Self::broker(this),
            ));
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_branch_if_js_receiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducerMaglevGraphOptimizer::try_get_constant_heap_object(
            &raw mut (*this).reducer,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_ = MapRef::is_js_receiver_map(&HeapObjectRef::map(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut cst.arrow()),
                Self::broker(this),
            ));
            Self::fold_branch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_checkpointed_jump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_range_int32(
        this: *mut Self,
        p1: *mut AssertRangeInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_assert_range_float64(
        this: *mut Self,
        p1: *mut AssertRangeFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    pub unsafe fn visit_float64_speculate_safe_add(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Don't do anything.
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::replace_with(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_truncate_holey_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::replace_with(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        ProcessResult::Continue
    }

    /// TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    /// input as not been unwrapped.
    pub unsafe fn visit_truncate_checked_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::replace_with(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        if MaglevReducerMaglevGraphOptimizer::check_type(
            &raw mut (*this).reducer,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::NUMBER,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::overwrite_with(this, Opcode::TruncateUnsafeNumberAsSafeIntToInt32);
        }
        ProcessResult::Continue
    }

    /// TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    /// input as not been unwrapped.
    pub unsafe fn visit_truncate_unsafe_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::is::<{ NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::replace_with(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        ProcessResult::Continue
    }

    pub unsafe fn visit_jump_loop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // We need to unwrap backedges of loop phis (since it's possible that they
        // weren't identities when the loop header was visited initially, but they
        // later became Identities while visiting the loop's body).
        let loop_header = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        if BasicBlock::has_phi(loop_header) {
            let range = BasicBlock::phis(loop_header);
            let mut begin = <ThreadedListBase<Phi>>::begin(range);
            let end = <ThreadedListBase<Phi>>::end(range);
            while !begin.eq(end) {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                let mut i: i32 = 0;
                while i < NodeBase::input_count(&raw const (*phi).base.base) {
                    'next: {
                        let input = NodeBase::input(&raw mut (*phi).base.base, i).node();
                        if input.is_null() {
                            break 'next;
                        }
                        NodeBase::change_input(&raw mut (*phi).base.base, i, ValueNode::unwrap_identities(input));
                    }
                    i += 1;
                }
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
        (*this).loop_depth = (*this).loop_depth.wrapping_sub(1);
        ProcessResult::Continue
    }

    pub unsafe fn visit_dead_value(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // DeadValues are unreachable, so we truncate the block now.
        Self::abort_and_truncate(this, AbortReason::Unreachable)
    }

    pub unsafe fn visit_constant_gap_move(
        this: *mut Self,
        node: *mut ConstantGapMove,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_gap_move(this: *mut Self, node: *mut GapMove, p2: *const ProcessingState) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_int32_divide(
        this: *mut Self,
        node: *mut Int32Divide,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_virtual_object(
        this: *mut Self,
        node: *mut VirtualObject,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(v8_fatal, c"unreachable code")
    }
}
