// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pre-regalloc-codegen-processors.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::map::{MapNodeUse, __map_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::tree::{TreeIteratorNodeUse, TreeNodeNodeUse};
use crate::lib::utility::pair;
use crate::lib::vector::VectorLoopUsedNodes;
use crate::src::base::logging::v8_fatal;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::backend::instruction::UnallocatedOperand;
use crate::src::copies::base::logging::cmp_eq_impl_input_location;
use crate::src::execution::frames::{BuiltinContinuationFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo};
use crate::src::maglev::{maglev_code_generator, maglev_ir, maglev_post_hoc_optimizations_processors};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_deopt_frame_visitor::ForEachInput;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_inlining::{PostProcessBasicBlock, PreProcessBasicBlock};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinContinuationDeoptFrame,
    BuiltinStringFromCharCode, BuiltinStringPrototypeCharCodeOrCodePointAt, CallBuiltin, CallForwardVarargs,
    CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike,
    CallWithSpread, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared,
    CheckConstructResult, CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi,
    CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined,
    CheckHomomorphicMap, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi,
    CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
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
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EagerDeoptInfo, EnsureWritableFastElements,
    ExtendPropertiesBackingStore, FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant,
    Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary,
    Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare,
    FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    InlinedArgumentsDeoptFrame, Input, InputAllocationPolicy, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow,
    Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant,
    Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow,
    Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, InterpretedDeoptFrame, Jump, JumpLoop, KProperties, LazyDeoptInfo,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MarkTaggedInputsAsDecompressing, MarkTaggedInputsAsDecompressing_2,
    MaxCallStackArgs, MaxCallStackArgs_2, MaxCallStackArgs_3, MaxCallStackArgs_4, MaxCallStackArgs_5,
    MaxCallStackArgs_6, MaxCallStackArgs_7, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NodeTMixin, NodeTMixinReduceInterruptBudgetForLoop, NodeTMixinVirtualObject, NumberToString, ObjectIsArray, Phi,
    ProcessWasmArgument, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength,
    Retain, Return, ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric,
    SetNamedGeneric, SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayElementT, StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64,
    StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell,
    StoreInt32DataViewElement, StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap,
    StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier,
    StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual, StringIndexOf, StringLength,
    StringLocaleCompareIntl, StringSlice, StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual,
    TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable,
    ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName, ToNumberOrNumeric, ToObject, ToString,
    TransitionAndStoreArrayElement, TransitionElementsKind, TransitionElementsKindOrCheckMap, Trap,
    TruncateCheckedNumberAsSafeIntToInt32, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32,
    TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, ValueRepresentation, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::Destroy;
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo;
use crate::src::maglev::maglev_regalloc_data::{ALLOCATABLE_DOUBLE_REGISTER_COUNT, ALLOCATABLE_GENERAL_REGISTER_COUNT};
use crate::src::maglev::maglev_regalloc_node_info::{
    FIRST_VALID_NODE_ID, INVALID_NODE_ID, InputLocation, RegallocNodeInfo, RegallocValueNodeInfo, ValueLocation,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo, RawHashSetRegallocLoopInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfoAllocationProcessor {
    pub zone: *mut Zone,
}

impl RegallocNodeInfoAllocationProcessor {
    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) { (*this).zone = Graph::zone(graph); }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut ValueNode, state: *const ProcessingState) -> ProcessResult {
        NodeBase::set_regalloc_info(
            &raw mut (*node).base.base,
            Zone::make_regalloc_value_node_info(
                (*this).zone,
                (*this).zone,
                NodeBase::input_count(&raw const (*node).base.base),
                ValueNode::get_machine_representation(node),
            ) as *mut RegallocNodeInfo,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NodeBase::set_regalloc_info(
            node,
            Zone::make::<RegallocNodeInfo>(
                (*this).zone,
                RegallocNodeInfo::new((*this).zone, NodeBase::input_count(node)),
            ),
        );
        ProcessResult::Continue
    }
}

pub trait PreProcessGraph: Sized {
    unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph);
}

impl PreProcessGraph for RegallocNodeInfoAllocationProcessor {
    #[inline(always)]
    unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        RegallocNodeInfoAllocationProcessor::pre_process_graph(this, graph)
    }
}

impl PostProcessBasicBlock for RegallocNodeInfoAllocationProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        RegallocNodeInfoAllocationProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for RegallocNodeInfoAllocationProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        RegallocNodeInfoAllocationProcessor::pre_process_basic_block(this, block)
    }
}

pub trait Process_18<T>: Sized {
    unsafe fn process(
        this: *mut RegallocNodeInfoAllocationProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

impl Process_18<ValueNode> for RegallocNodeInfoAllocationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ValueNode, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfoAllocationProcessor::process(this, node, state)
    }
}

impl Process_18<NodeBase> for RegallocNodeInfoAllocationProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfoAllocationProcessor::process_node_base(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueLocationConstraintProcessor {
    pub _empty: u8,
}

impl ValueLocationConstraintProcessor {
    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionElementsKindOrCheckMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Compare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_add(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericAdd::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_already_loaded_map(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithAlreadyLoadedMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagIntPtr::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaybeGrowFastElements::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32DivideWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntBinaryOperation::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetContinuationPreservedEmbedderData::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_iterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetIterator::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericLessThanOrEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64IsHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfToBooleanTrue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTaggedField::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_int32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_map(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssumeMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32Constant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32Compare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUnsignedIntTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Ieee754Unary::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_global(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadGlobal::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericStrictEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUnsignedIntConstantTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_abs_with_overflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32AbsWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_uint8_clamped(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToUint8Clamped::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstructForwardVarargs::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateHoleyFloat64AsSafeIntToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_receiver_or_null_or_undefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckJSReceiverOrNullOrUndefined::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_symbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckSymbol::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_hole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNotHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_equal(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64IsUndefinedOrHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadContextSlot::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_store(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GeneratorStore::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int_ptr_to_float64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeIntPtrToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_int32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValueEqualsInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithMigrationAndDeopt::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownJSFunction::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDerivedConstructResult::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_constant_gap_move(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstantGapMove::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowReferenceErrorIfTdzHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_untag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiUntag::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeUint32ToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleConstantTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreIntTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        Trap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_smi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_closure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateClosure::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ObjectIsArray::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AllocationBlock::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToSmiSizedInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_object(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToObject::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Sqrt::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValueEqualsString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_deopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        Deopt::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_dynamic_value(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDynamicValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_next(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ForInNext::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericGreaterThanOrEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_heap_object(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHeapObject::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHomomorphicMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateFunctionContext::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToSilencedFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_root_constant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RootConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead_value(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DeadValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32AddWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Add::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_holey_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayElementT::<StoreFixedHoleyDoubleArrayElement, { ValueRepresentation::HoleyFloat64 as u8 }>::set_value_location_constraints(node as *mut StoreFixedDoubleArrayElementT<StoreFixedHoleyDoubleArrayElement, { ValueRepresentation::HoleyFloat64 as u8 }>);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_fast_array_elements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateFastArrayElements::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_negate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntNegate::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BuiltinStringPrototypeCharCodeOrCodePointAt::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUndetectable::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallWithSpread::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetKeyedGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_uint32_is_smi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckUint32IsSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftRightLogical::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Add::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadEnumCacheLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32MultiplyWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        Phi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_returned_value(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReturnedValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_substring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringSubstring::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ExtendPropertiesBackingStore::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_bounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckTypedArrayBounds::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseAnd::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadNamedGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_boolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToBoolean::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Subtract::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UpdateJSArrayLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConvertReceiver::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Decrement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MigrateMapIfNeeded::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadSignedIntConstantTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64ToTagged::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int32_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeInt32ToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftRight::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_concat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringConcat::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericLessThan::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseOr::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConvertHoleToUndefined::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BuiltinStringFromCharCode::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Throw::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MajorGCForCompilerTesting::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiDecrement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        Switch::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetKeyedGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_second_returned_value(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetSecondReturnedValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_register_input(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegisterInput::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateShallowArrayLiteral::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericGreaterThan::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_rest_length(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RestLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_cons_string_map(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConsStringMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Constant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DefineKeyedOwnGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_retain(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        Retain::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Construct::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMaps::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_length(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ArgumentsLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownBuiltin::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_undetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestUndetectable::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ModulusWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_count_leading_zeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64CountLeadingZeros::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseAnd::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unwrap_string_wrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnwrapStringWrapper::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertRangeInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInt32Condition::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToTagged::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeFloat64ToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericDivide::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrToNumber::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateCheckedNumberAsSafeIntToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_initial_value(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        InitialValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_at(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringAt::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreMap::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_float64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeUint32ToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_typed_array_bounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfTypedArrayBounds::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_count_leading_zeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32CountLeadingZeros::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32ToNumber::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseOr::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int_ptr_is_smi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckIntPtrIsSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownApiFunction::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreContextSlotWithWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_is_undefined_or_hole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64IsUndefinedOrHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericIncrement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_peeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertPeeled::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_heap_constant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HeapConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFloat64ContextCell::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DefineNamedOwnGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseNot::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDictionaryField::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        Abort::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        WeakMapPrototypeGet::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32ToUint8Clamped::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInstanceType::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_slice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringSlice::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_float64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftLeft::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_float64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeHoleyFloat64ToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_constant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Subtract::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call(
        this: *mut Self,
        node: *mut maglev_ir::Call,
        state: *const ProcessingState,
    ) -> ProcessResult {
        maglev_ir::Call::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberOrOddballToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_uint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedIntPtrToUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_internalized_string(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedInternalizedString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32NegateWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedUint32ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::set_value_location_constraints(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringLocaleCompareIntl::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_holey_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadHoleyFixedDoubleArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFixedDoubleArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_construct_result(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckConstructResult::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FunctionEntryStackCheck::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiSizedInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_delete_property(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DeleteProperty::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseXor::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToNumber::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftRight::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_float64_to_holey_float64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeFloat64ToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateFloat64AsSafeIntToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssumeType::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_runtime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallRuntime::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_string(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_valid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckTypedArrayValid::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_turbofan_static_assert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TurbofanStaticAssert::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_float64_is_smi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckFloat64IsSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64SpeculateSafeAdd::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean_logical_not(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToBooleanLogicalNot::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateObjectLiteral::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_not_hole_or_undefined(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHoleyFloat64NotHoleOrUndefined::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFixedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_smi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_uint8_clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToUint8Clamped::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckCacheIndicesNotCleared::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_equal(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_holey_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfHoleyFloat64ToBooleanTrue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedInt32ToUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetTemplateObject::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_uint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_int32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTrustedPointerFieldWithWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericMultiply::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_count_leading_zeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedCountLeadingZeros::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseXor::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftLeft::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ArgumentsElements::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64ToBooleanTrue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagIntPtr::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetPrototypeHas::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadNamedFromSuperGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionElementsKind::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        EnsureWritableFastElements::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_gap_move(
        this: *mut Self,
        node: *mut GapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GapMove::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreSmiContextCell::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_int32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedIntPtrToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_undefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNotUndefined::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32ToBooleanTrue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FastCreateClosure::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Increment::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_type_of(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestTypeOf::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        JumpLoop::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_as_safe_int_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUnsafeNumberAsSafeIntToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_self(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallSelf::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AllocateElementsArray::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_with_spread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstructWithSpread::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32SubtractWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_int32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_typed_array_element(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_debug_break(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DebugBreak::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateHoleyFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUint32ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_holey_float64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberOrOddballToHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_data_view_element(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32DataViewElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_not_equal(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedNotEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_constant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SmiConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_overflown_bits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32MultiplyOverflownBits::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ForInPrepare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_data_pointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDataViewDataPointer::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Negate::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Abs::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round_to_float32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64RoundToFloat32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_float64_same_value(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckFloat64SameValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_uint32_data_view_element(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUint32DataViewElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HasInPrototypeChain::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32DecrementWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallForwardVarargs::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowSuperNotCalledIfTdzHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trusted_constant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TrustedConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckpointedJump::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32IncrementWithOverflow::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Multiply::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreIntConstantTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_logical_not(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LogicalNot::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToNumberOrNumeric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot_no_cells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadContextSlotNoCells::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_builtin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallBuiltin::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Jump::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeHoleyFloat64ToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_oddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckStringOrOddball::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        VirtualObject::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldWithWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64Compare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_name(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        ToName::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntCompare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_constant_typed_array_element(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleConstantTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_is_smi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHoleyFloat64IsSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReduceInterruptBudgetForLoop::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateArrayLiteral::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_process_wasm_argument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessWasmArgument::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64Constant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_bitwise_and_non_zero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32BitwiseAndNonZero::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_data_view_element(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleDataViewElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_string_wrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckStringOrStringWrapper::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_byte_length(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDataViewByteLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertEscapeAnalysisElided::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Divide::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Ieee754Binary::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_detectable_callable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDetectableCallable::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertRangeFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericSubtract::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_uint8_clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToUint8Clamped::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_holey_float64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagHoleyFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTaggedFieldByFieldIndex::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringIndexOf::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestInstanceOf::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_uint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiUntag::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowIfNotSuperConstructor::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateShallowObjectLiteral::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int_ptr_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfIntPtrToBooleanTrue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericModulus::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        InlinedAllocation::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Modulus::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Round::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldNoWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Max::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_equal(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Exponentiate::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_same_value(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64SameValue::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_boolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToBoolean::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GeneratorRestoreRegister::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32ContextCell::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NumberToString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_data_view_bounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckJSDataViewBounds::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_data_view_element(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleDataViewElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallWithArrayLike::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32_data_view_element(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadInt32DataViewElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_smi_sized_int32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToSmiSizedInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedArrayElementNoWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Multiply::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MapPrototypeGet::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_identity(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Identity::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateCheckedNumberOrOddballToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Constant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMaglevType::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericExponentiate::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Compare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Divide::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_continuation_preserved_embedder_data(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetContinuationPreservedEmbedderData::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_hole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_float64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowSuperAlreadyCalledIfNotTdzHole::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undefined_or_null(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUndefinedOrNull::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInt32IsSmi::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedObjectToIndex::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToBoolean::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiIncrement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithMigration::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfReferenceEqual::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_float64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_new_cons_string(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NewConsString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_or_oddball_to_int32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUnsafeNumberOrOddballToInt32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_return(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        Return::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_root_constant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfRootConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FulfillPromise::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_number(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNumber::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_global(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreGlobal::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_js_receiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfJSReceiver::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int32_to_float64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeInt32ToFloat64::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get_int32_key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MapPrototypeGetInt32Key::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericNegate::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetNamedGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeInt32ToUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftRightLogical::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericDecrement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_to_string(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SmiToString::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReduceInterruptBudgetForReturn::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInArrayLiteralGeneric::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_length(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowIfNotCallable::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_typed_array_element(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadSignedIntTypedArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateRegExpLiteral::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_boolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrToBoolean::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_pending_message(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetPendingMessage::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionAndStoreArrayElement::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Min::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedArrayElementWithWriteBarrier::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTypedArrayLength::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_index_constant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedIndexConstant::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_not(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseNot::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_uint32_compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUint32Compare::set_value_location_constraints(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_uint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToUint32::set_value_location_constraints(node);
        ProcessResult::Continue
    }
}

pub trait Process_14<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_2<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_5<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_12<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_3<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_20<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_4<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_6<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_7<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_23<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_8<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_13<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_9<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_16<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_24<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_10<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_27<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_22<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_15<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_11<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_17<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_19<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_26<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

pub trait Process_25<T>: Sized {
    unsafe fn process(
        this: *mut ValueLocationConstraintProcessor,
        node: *mut T,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

impl Process_14<TransitionElementsKindOrCheckMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_transition_elements_kind_or_check_map(this, node, state)
    }
}

impl Process<Float64Compare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Compare, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_compare(this, node, state)
    }
}

impl Process_2<GenericAdd> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericAdd, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_add(this, node, state)
    }
}

impl Process_5<CheckMapsWithAlreadyLoadedMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_maps_with_already_loaded_map(this, node, state)
    }
}

impl Process<UnsafeSmiTagIntPtr> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagIntPtr, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_tag_int_ptr(this, node, state)
    }
}

impl Process_12<MaybeGrowFastElements> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_maybe_grow_fast_elements(this, node, state)
    }
}

impl Process_3<Int32DivideWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_divide_with_overflow(this, node, state)
    }
}

impl Process_20<BigIntBinaryOperation> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_bigint_binary_operation(this, node, state)
    }
}

impl Process_4<SetContinuationPreservedEmbedderData> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_set_continuation_preserved_embedder_data(this, node, state)
    }
}

impl Process_2<GetIterator> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetIterator, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_get_iterator(this, node, state)
    }
}

impl Process_2<GenericLessThanOrEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_less_than_or_equal(this, node, state)
    }
}

impl Process_4<BranchIfFloat64IsHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_float64_is_hole(this, node, state)
    }
}

impl Process_4<BranchIfToBooleanTrue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_to_boolean_true(this, node, state)
    }
}

impl Process<LoadTaggedField> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadTaggedField, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_tagged_field(this, node, state)
    }
}

impl Process_4<AssertInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assert_int32(this, node, state)
    }
}

impl Process_4<AssumeMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeMap, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assume_map(this, node, state)
    }
}

impl Process_6<Uint32Constant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Uint32Constant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_uint32_constant(this, node, state)
    }
}

impl Process_4<BranchIfInt32Compare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_int32_compare(this, node, state)
    }
}

impl Process<LoadUnsignedIntTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_unsigned_int_typed_array_element(this, node, state)
    }
}

impl Process_7<Float64Ieee754Unary> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Ieee754Unary, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_ieee754_unary(this, node, state)
    }
}

impl Process_2<LoadGlobal> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadGlobal, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_global(this, node, state)
    }
}

impl Process_2<GenericStrictEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericStrictEqual, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_strict_equal(this, node, state)
    }
}

impl Process<LoadUnsignedIntConstantTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_unsigned_int_constant_typed_array_element(this, node, state)
    }
}

impl Process_3<Int32AbsWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_abs_with_overflow(this, node, state)
    }
}

impl Process_3<CheckedNumberOrOddballToUint8Clamped> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_number_or_oddball_to_uint8_clamped(this, node, state)
    }
}

impl Process_2<ConstructForwardVarargs> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_construct_forward_varargs(this, node, state)
    }
}

impl Process_3<TruncateHoleyFloat64AsSafeIntToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_holey_float64_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_5<CheckJSReceiverOrNullOrUndefined> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_js_receiver_or_null_or_undefined(this, node, state)
    }
}

impl Process_23<Dead> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_dead(this, node, state)
    }
}

impl Process_5<CheckSymbol> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckSymbol, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_symbol(this, node, state)
    }
}

impl Process_5<CheckNotHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNotHole, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_not_hole(this, node, state)
    }
}

impl Process_6<TaggedEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedEqual, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_tagged_equal(this, node, state)
    }
}

impl Process_4<BranchIfFloat64IsUndefinedOrHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_float64_is_undefined_or_hole(this, node, state)
    }
}

impl Process_8<LoadContextSlot> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadContextSlot, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_context_slot(this, node, state)
    }
}

impl Process<ChangeIntPtrToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_int_ptr_to_float64(this, node, state)
    }
}

impl Process_5<CheckValueEqualsInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_value_equals_int32(this, node, state)
    }
}

impl Process_3<CheckedSmiTagInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_tag_int32(this, node, state)
    }
}

impl Process_14<CheckMapsWithMigrationAndDeopt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_maps_with_migration_and_deopt(this, node, state)
    }
}

impl Process_13<CallKnownJSFunction> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallKnownJSFunction, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_known_js_function(this, node, state)
    }
}

impl Process_13<CheckDerivedConstructResult> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_derived_construct_result(this, node, state)
    }
}

impl Process_9<ConstantGapMove> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConstantGapMove, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_constant_gap_move(this, node, state)
    }
}

impl Process_16<ThrowReferenceErrorIfTdzHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_throw_reference_error_if_tdz_hole(this, node, state)
    }
}

impl Process_6<UnsafeSmiUntag> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiUntag, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_untag(this, node, state)
    }
}

impl Process<LoadInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_int32(this, node, state)
    }
}

impl Process<ChangeUint32ToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_uint32_to_holey_float64(this, node, state)
    }
}

impl Process_24<HandleNoHeapWritesInterrupt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_handle_no_heap_writes_interrupt(this, node, state)
    }
}

impl Process<UnsafeNumberToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_number_to_float64(this, node, state)
    }
}

impl Process<LoadDoubleConstantTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_double_constant_typed_array_element(this, node, state)
    }
}

impl Process_4<StoreIntTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_int_typed_array_element(this, node, state)
    }
}

impl Process_9<Trap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_trap(this, node, state)
    }
}

impl Process_10<CheckSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_smi(this, node, state)
    }
}

impl Process_7<CreateClosure> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateClosure, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_closure(this, node, state)
    }
}

impl Process_2<ObjectIsArray> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ObjectIsArray, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_object_is_array(this, node, state)
    }
}

impl Process_3<CheckedFloat64ToSmiSizedInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_float64_to_smi_sized_int32(this, node, state)
    }
}

impl Process_2<ToObject> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToObject, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_object(this, node, state)
    }
}

impl Process<Float64Sqrt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Sqrt, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_sqrt(this, node, state)
    }
}

impl Process_14<CheckValueEqualsString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_value_equals_string(this, node, state)
    }
}

impl Process_10<Deopt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_deopt(this, node, state)
    }
}

impl Process_10<CheckDynamicValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckDynamicValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_dynamic_value(this, node, state)
    }
}

impl Process_2<ForInNext> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ForInNext, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_for_in_next(this, node, state)
    }
}

impl Process_2<GenericGreaterThanOrEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_greater_than_or_equal(this, node, state)
    }
}

impl Process_10<CheckHeapObject> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckHeapObject, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_heap_object(this, node, state)
    }
}

impl Process_14<CheckHomomorphicMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckHomomorphicMap, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_homomorphic_map(this, node, state)
    }
}

impl Process_2<CreateFunctionContext> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_function_context(this, node, state)
    }
}

impl Process<Float64ToSilencedFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_to_silenced_float64(this, node, state)
    }
}

impl Process_6<RootConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RootConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_root_constant(this, node, state)
    }
}

impl Process_6<DeadValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DeadValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_dead_value(this, node, state)
    }
}

impl Process_3<Int32AddWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_add_with_overflow(this, node, state)
    }
}

impl Process<Int32Add> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Add, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_add(this, node, state)
    }
}

impl Process_4<StoreFixedHoleyDoubleArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_fixed_holey_double_array_element(this, node, state)
    }
}

impl Process<CreateFastArrayElements> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_fast_array_elements(this, node, state)
    }
}

impl Process_7<BigIntNegate> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BigIntNegate, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_bigint_negate(this, node, state)
    }
}

impl Process_8<BuiltinStringPrototypeCharCodeOrCodePointAt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_builtin_string_prototype_char_code_or_code_point_at(this, node, state)
    }
}

impl Process_4<StoreInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_int32(this, node, state)
    }
}

impl Process_4<BranchIfUndetectable> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_undetectable(this, node, state)
    }
}

impl Process_2<CallWithSpread> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallWithSpread, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_with_spread(this, node, state)
    }
}

impl Process_2<GetKeyedGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetKeyedGeneric, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_get_keyed_generic(this, node, state)
    }
}

impl Process_5<CheckUint32IsSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckUint32IsSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_uint32_is_smi(this, node, state)
    }
}

impl Process_2<GenericShiftRightLogical> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_shift_right_logical(this, node, state)
    }
}

impl Process<Float64Add> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Add, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_add(this, node, state)
    }
}

impl Process<LoadEnumCacheLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadEnumCacheLength, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_enum_cache_length(this, node, state)
    }
}

impl Process_3<Int32MultiplyWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_multiply_with_overflow(this, node, state)
    }
}

impl Process_27<ReturnedValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ReturnedValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_returned_value(this, node, state)
    }
}

impl Process_7<StringSubstring> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringSubstring, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_substring(this, node, state)
    }
}

impl Process_12<ExtendPropertiesBackingStore> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_extend_properties_backing_store(this, node, state)
    }
}

impl Process_5<CheckTypedArrayBounds> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_typed_array_bounds(this, node, state)
    }
}

impl Process<Int32BitwiseAnd> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseAnd, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_bitwise_and(this, node, state)
    }
}

impl Process_2<LoadNamedGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadNamedGeneric, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_named_generic(this, node, state)
    }
}

impl Process<Float64ToBoolean> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToBoolean, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_to_boolean(this, node, state)
    }
}

impl Process<Float64Subtract> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Subtract, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_subtract(this, node, state)
    }
}

impl Process<UpdateJSArrayLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UpdateJSArrayLength, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_update_js_array_length(this, node, state)
    }
}

impl Process_7<ConvertReceiver> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConvertReceiver, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_convert_receiver(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_holey_float64_to_int32(this, node, state)
    }
}

impl Process<Int32Decrement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Decrement, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_decrement(this, node, state)
    }
}

impl Process_12<MigrateMapIfNeeded> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut MigrateMapIfNeeded, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_migrate_map_if_needed(this, node, state)
    }
}

impl Process<LoadSignedIntConstantTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_signed_int_constant_typed_array_element(this, node, state)
    }
}

impl Process_8<HoleyFloat64ToTagged> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_holey_float64_to_tagged(this, node, state)
    }
}

impl Process<ChangeInt32ToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_int32_to_holey_float64(this, node, state)
    }
}

impl Process_2<GenericShiftRight> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericShiftRight, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_shift_right(this, node, state)
    }
}

impl Process_5<CheckString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_string(this, node, state)
    }
}

impl Process_2<StringConcat> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringConcat, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_concat(this, node, state)
    }
}

impl Process_4<StoreDoubleTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_double_typed_array_element(this, node, state)
    }
}

impl Process_2<GenericLessThan> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericLessThan, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_less_than(this, node, state)
    }
}

impl Process<TruncateFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_float64_to_int32(this, node, state)
    }
}

impl Process_2<GenericBitwiseOr> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseOr, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_bitwise_or(this, node, state)
    }
}

impl Process<ConvertHoleToUndefined> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_convert_hole_to_undefined(this, node, state)
    }
}

impl Process_8<BuiltinStringFromCharCode> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_builtin_string_from_char_code(this, node, state)
    }
}

impl Process_22<MajorGCForCompilerTesting> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_major_gc_for_compiler_testing(this, node, state)
    }
}

impl Process_3<CheckedSmiDecrement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiDecrement, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_decrement(this, node, state)
    }
}

impl Process_4<Switch> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_switch(this, node, state)
    }
}

impl Process_2<SetKeyedGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetKeyedGeneric, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_set_keyed_generic(this, node, state)
    }
}

impl Process_6<GetSecondReturnedValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_get_second_returned_value(this, node, state)
    }
}

impl Process_6<RegisterInput> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RegisterInput, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_register_input(this, node, state)
    }
}

impl Process_15<CreateShallowArrayLiteral> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_shallow_array_literal(this, node, state)
    }
}

impl Process_2<GenericGreaterThan> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericGreaterThan, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_greater_than(this, node, state)
    }
}

impl Process_6<RestLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut RestLength, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_rest_length(this, node, state)
    }
}

impl Process_6<ConsStringMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConsStringMap, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_cons_string_map(this, node, state)
    }
}

impl Process_6<Float64Constant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Constant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_constant(this, node, state)
    }
}

impl Process_2<DefineKeyedOwnGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_define_keyed_own_generic(this, node, state)
    }
}

impl Process_9<Retain> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_retain(this, node, state)
    }
}

impl Process_2<Construct> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Construct, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_construct(this, node, state)
    }
}

impl Process_5<CheckMaps> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaps, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_maps(this, node, state)
    }
}

impl Process_6<ArgumentsLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ArgumentsLength, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_arguments_length(this, node, state)
    }
}

impl Process<TestUndetectable> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestUndetectable, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_test_undetectable(this, node, state)
    }
}

impl Process_3<Int32ModulusWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_modulus_with_overflow(this, node, state)
    }
}

impl Process<Float64CountLeadingZeros> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_count_leading_zeros(this, node, state)
    }
}

impl Process_2<GenericBitwiseAnd> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseAnd, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_bitwise_and(this, node, state)
    }
}

impl Process_3<CheckedNumberToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_number_to_float64(this, node, state)
    }
}

impl Process<UnwrapStringWrapper> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnwrapStringWrapper, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unwrap_string_wrapper(this, node, state)
    }
}

impl Process_4<AssertRangeInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertRangeInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assert_range_int32(this, node, state)
    }
}

impl Process_5<CheckInt32Condition> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32Condition, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_int32_condition(this, node, state)
    }
}

impl Process_8<Float64ToTagged> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToTagged, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_to_tagged(this, node, state)
    }
}

impl Process<UnsafeFloat64ToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_float64_to_holey_float64(this, node, state)
    }
}

impl Process_2<GenericDivide> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericDivide, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_divide(this, node, state)
    }
}

impl Process_8<IntPtrToNumber> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrToNumber, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int_ptr_to_number(this, node, state)
    }
}

impl Process_3<TruncateCheckedNumberAsSafeIntToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_checked_number_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_6<InitialValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut InitialValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_initial_value(this, node, state)
    }
}

impl Process_8<StringAt> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringAt, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_at(this, node, state)
    }
}

impl Process_11<StoreMap> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreMap, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_map(this, node, state)
    }
}

impl Process<ChangeUint32ToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_uint32_to_float64(this, node, state)
    }
}

impl Process_4<BranchIfTypedArrayBounds> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_typed_array_bounds(this, node, state)
    }
}

impl Process<Int32CountLeadingZeros> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_count_leading_zeros(this, node, state)
    }
}

impl Process_8<Uint32ToNumber> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Uint32ToNumber, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_uint32_to_number(this, node, state)
    }
}

impl Process<Int32BitwiseOr> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseOr, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_bitwise_or(this, node, state)
    }
}

impl Process_5<CheckIntPtrIsSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckIntPtrIsSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_int_ptr_is_smi(this, node, state)
    }
}

impl Process_2<CallKnownApiFunction> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_known_api_function(this, node, state)
    }
}

impl Process<HoleyFloat64IsUndefinedOrHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_holey_float64_is_undefined_or_hole(this, node, state)
    }
}

impl Process_2<GenericIncrement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericIncrement, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_increment(this, node, state)
    }
}

impl Process_9<AssertPeeled> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertPeeled, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assert_peeled(this, node, state)
    }
}

impl Process_3<CheckedNumberOrOddballToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_number_or_oddball_to_holey_float64(this, node, state)
    }
}

impl Process_6<HeapConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut HeapConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_heap_constant(this, node, state)
    }
}

impl Process_2<Int32ToString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_to_string(this, node, state)
    }
}

impl Process_4<StoreFloat64ContextCell> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_float64_context_cell(this, node, state)
    }
}

impl Process_2<DefineNamedOwnGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_define_named_own_generic(this, node, state)
    }
}

impl Process_2<GenericBitwiseNot> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseNot, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_bitwise_not(this, node, state)
    }
}

impl Process_13<LoadDictionaryField> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadDictionaryField, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_dictionary_field(this, node, state)
    }
}

impl Process_22<Abort> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_abort(this, node, state)
    }
}

impl Process_7<WeakMapPrototypeGet> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut WeakMapPrototypeGet, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_weak_map_prototype_get(this, node, state)
    }
}

impl Process_3<CheckedNumberOrOddballToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_number_or_oddball_to_float64(this, node, state)
    }
}

impl Process_3<CheckedSmiTagHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_tag_holey_float64(this, node, state)
    }
}

impl Process<Uint32ToUint8Clamped> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_uint32_to_uint8_clamped(this, node, state)
    }
}

impl Process_5<CheckInstanceType> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInstanceType, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_instance_type(this, node, state)
    }
}

impl Process_7<StringSlice> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringSlice, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_slice(this, node, state)
    }
}

impl Process_3<CheckedSmiTagFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_tag_float64(this, node, state)
    }
}

impl Process<Int32ShiftLeft> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ShiftLeft, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_shift_left(this, node, state)
    }
}

impl Process<UnsafeHoleyFloat64ToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_holey_float64_to_float64(this, node, state)
    }
}

impl Process_6<IntPtrConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int_ptr_constant(this, node, state)
    }
}

impl Process<Int32Subtract> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Subtract, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_subtract(this, node, state)
    }
}

impl Process_20<maglev_ir::Call> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut maglev_ir::Call, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call(this, node, state)
    }
}

impl Process<UnsafeNumberOrOddballToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_number_or_oddball_to_float64(this, node, state)
    }
}

impl Process_3<CheckedIntPtrToUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_int_ptr_to_uint32(this, node, state)
    }
}

impl Process_3<CheckedInternalizedString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_internalized_string(this, node, state)
    }
}

impl Process_10<CheckValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_value(this, node, state)
    }
}

impl Process_3<Int32NegateWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_negate_with_overflow(this, node, state)
    }
}

impl Process_3<CheckedUint32ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_uint32_to_int32(this, node, state)
    }
}

impl Process_4<StoreFixedDoubleArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_fixed_double_array_element(this, node, state)
    }
}

impl Process_2<StringLocaleCompareIntl> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_locale_compare_intl(this, node, state)
    }
}

impl Process<LoadHoleyFixedDoubleArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_holey_fixed_double_array_element(this, node, state)
    }
}

impl Process<LoadFixedDoubleArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_fixed_double_array_element(this, node, state)
    }
}

impl Process<CheckConstructResult> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_construct_result(this, node, state)
    }
}

impl Process_24<FunctionEntryStackCheck> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_function_entry_stack_check(this, node, state)
    }
}

impl Process_3<CheckedSmiSizedInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_sized_int32(this, node, state)
    }
}

impl Process_2<DeleteProperty> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DeleteProperty, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_delete_property(this, node, state)
    }
}

impl Process<Int32BitwiseXor> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseXor, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_bitwise_xor(this, node, state)
    }
}

impl Process_8<Int32ToNumber> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToNumber, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_to_number(this, node, state)
    }
}

impl Process<Int32ShiftRight> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ShiftRight, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_shift_right(this, node, state)
    }
}

impl Process<ChangeFloat64ToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_float64_to_holey_float64(this, node, state)
    }
}

impl Process_3<TruncateFloat64AsSafeIntToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_float64_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_23<AssumeType> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeType, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assume_type(this, node, state)
    }
}

impl Process_2<CallRuntime> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallRuntime, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_runtime(this, node, state)
    }
}

impl Process_2<ToString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_string(this, node, state)
    }
}

impl Process_5<CheckTypedArrayValid> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_typed_array_valid(this, node, state)
    }
}

impl Process_4<TurbofanStaticAssert> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_turbofan_static_assert(this, node, state)
    }
}

impl Process_5<CheckFloat64IsSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckFloat64IsSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_float64_is_smi(this, node, state)
    }
}

impl Process_3<Float64SpeculateSafeAdd> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_speculate_safe_add(this, node, state)
    }
}

impl Process<UnsafeFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_float64_to_int32(this, node, state)
    }
}

impl Process<ToBooleanLogicalNot> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToBooleanLogicalNot, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_boolean_logical_not(this, node, state)
    }
}

impl Process_15<CreateObjectLiteral> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateObjectLiteral, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_object_literal(this, node, state)
    }
}

impl Process_5<CheckHoleyFloat64NotHoleOrUndefined> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_holey_float64_not_hole_or_undefined(this, node, state)
    }
}

impl Process<LoadFixedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_fixed_array_element(this, node, state)
    }
}

impl Process_9<BranchIfSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_smi(this, node, state)
    }
}

impl Process<Int32ToUint8Clamped> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToUint8Clamped, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_to_uint8_clamped(this, node, state)
    }
}

impl Process_5<CheckCacheIndicesNotCleared> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_cache_indices_not_cleared(this, node, state)
    }
}

impl Process_2<GenericEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericEqual, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_equal(this, node, state)
    }
}

impl Process_4<BranchIfHoleyFloat64ToBooleanTrue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_holey_float64_to_boolean_true(this, node, state)
    }
}

impl Process_3<CheckedInt32ToUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_int32_to_uint32(this, node, state)
    }
}

impl Process_2<GetTemplateObject> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GetTemplateObject, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_get_template_object(this, node, state)
    }
}

impl Process<UnsafeSmiTagUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagUint32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_tag_uint32(this, node, state)
    }
}

impl Process_3<CheckedNumberToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_number_to_int32(this, node, state)
    }
}

impl Process_17<StoreTrustedPointerFieldWithWriteBarrier> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_trusted_pointer_field_with_write_barrier(this, node, state)
    }
}

impl Process_2<GenericMultiply> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericMultiply, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_multiply(this, node, state)
    }
}

impl Process<TaggedCountLeadingZeros> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_tagged_count_leading_zeros(this, node, state)
    }
}

impl Process_2<GenericBitwiseXor> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericBitwiseXor, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_bitwise_xor(this, node, state)
    }
}

impl Process_2<GenericShiftLeft> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericShiftLeft, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_shift_left(this, node, state)
    }
}

impl Process_7<ArgumentsElements> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ArgumentsElements, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_arguments_elements(this, node, state)
    }
}

impl Process_4<BranchIfFloat64ToBooleanTrue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_float64_to_boolean_true(this, node, state)
    }
}

impl Process_3<CheckedSmiTagIntPtr> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagIntPtr, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_tag_int_ptr(this, node, state)
    }
}

impl Process_7<SetPrototypeHas> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetPrototypeHas, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_set_prototype_has(this, node, state)
    }
}

impl Process<UnsafeSmiTagFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagFloat64, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_tag_float64(this, node, state)
    }
}

impl Process_2<LoadNamedFromSuperGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_named_from_super_generic(this, node, state)
    }
}

impl Process_8<TransitionElementsKind> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_transition_elements_kind(this, node, state)
    }
}

impl Process_8<EnsureWritableFastElements> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_ensure_writable_fast_elements(this, node, state)
    }
}

impl Process_9<GapMove> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GapMove, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_gap_move(this, node, state)
    }
}

impl Process_17<StoreSmiContextCell> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreSmiContextCell, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_smi_context_cell(this, node, state)
    }
}

impl Process_3<CheckedIntPtrToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_int_ptr_to_int32(this, node, state)
    }
}

impl Process_5<CheckNotUndefined> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNotUndefined, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_not_undefined(this, node, state)
    }
}

impl Process_4<BranchIfInt32ToBooleanTrue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_int32_to_boolean_true(this, node, state)
    }
}

impl Process_2<FastCreateClosure> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut FastCreateClosure, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_fast_create_closure(this, node, state)
    }
}

impl Process<Int32Increment> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Increment, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_increment(this, node, state)
    }
}

impl Process<TestTypeOf> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestTypeOf, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_test_type_of(this, node, state)
    }
}

impl Process_19<JumpLoop> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_jump_loop(this, node, state)
    }
}

impl Process_3<TruncateUnsafeNumberAsSafeIntToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_unsafe_number_as_safe_int_to_int32(this, node, state)
    }
}

impl Process_2<CallSelf> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallSelf, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_self(this, node, state)
    }
}

impl Process_12<AllocateElementsArray> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_allocate_elements_array(this, node, state)
    }
}

impl Process_2<ConstructWithSpread> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ConstructWithSpread, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_construct_with_spread(this, node, state)
    }
}

impl Process_3<Int32SubtractWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_subtract_with_overflow(this, node, state)
    }
}

impl Process_3<CheckedFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_float64_to_int32(this, node, state)
    }
}

impl Process<LoadDoubleTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_double_typed_array_element(this, node, state)
    }
}

impl Process_9<DebugBreak> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut DebugBreak, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_debug_break(this, node, state)
    }
}

impl Process<TruncateHoleyFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_holey_float64_to_int32(this, node, state)
    }
}

impl Process<TruncateUint32ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_uint32_to_int32(this, node, state)
    }
}

impl Process<UnsafeNumberOrOddballToHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_number_or_oddball_to_holey_float64(this, node, state)
    }
}

impl Process_4<StoreInt32DataViewElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_int32_data_view_element(this, node, state)
    }
}

impl Process_6<TaggedNotEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedNotEqual, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_tagged_not_equal(this, node, state)
    }
}

impl Process_6<SmiConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SmiConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_smi_constant(this, node, state)
    }
}

impl Process<Int32MultiplyOverflownBits> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_multiply_overflown_bits(this, node, state)
    }
}

impl Process_7<ForInPrepare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ForInPrepare, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_for_in_prepare(this, node, state)
    }
}

impl Process<LoadDataViewDataPointer> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_data_view_data_pointer(this, node, state)
    }
}

impl Process<Float64Negate> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Negate, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_negate(this, node, state)
    }
}

impl Process<Float64Abs> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Abs, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_abs(this, node, state)
    }
}

impl Process<Float64RoundToFloat32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_round_to_float32(this, node, state)
    }
}

impl Process_5<CheckFloat64SameValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_float64_same_value(this, node, state)
    }
}

impl Process<LoadUint32DataViewElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_uint32_data_view_element(this, node, state)
    }
}

impl Process_2<Float64ToString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64ToString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_to_string(this, node, state)
    }
}

impl Process_13<HasInPrototypeChain> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut HasInPrototypeChain, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_has_in_prototype_chain(this, node, state)
    }
}

impl Process_3<Int32DecrementWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_decrement_with_overflow(this, node, state)
    }
}

impl Process_2<CallForwardVarargs> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallForwardVarargs, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_forward_varargs(this, node, state)
    }
}

impl Process_4<StoreFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreFloat64, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_float64(this, node, state)
    }
}

impl Process_16<ThrowSuperNotCalledIfTdzHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_throw_super_not_called_if_tdz_hole(this, node, state)
    }
}

impl Process_6<TrustedConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TrustedConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_trusted_constant(this, node, state)
    }
}

impl Process_19<CheckpointedJump> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckpointedJump, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checkpointed_jump(this, node, state)
    }
}

impl Process_3<Int32IncrementWithOverflow> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_increment_with_overflow(this, node, state)
    }
}

impl Process<Float64Multiply> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Multiply, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_multiply(this, node, state)
    }
}

impl Process_4<StoreIntConstantTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_int_constant_typed_array_element(this, node, state)
    }
}

impl Process<LogicalNot> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LogicalNot, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_logical_not(this, node, state)
    }
}

impl Process_13<ToNumberOrNumeric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToNumberOrNumeric, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_number_or_numeric(this, node, state)
    }
}

impl Process<LoadContextSlotNoCells> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_context_slot_no_cells(this, node, state)
    }
}

impl Process_26<CallBuiltin> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallBuiltin, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_builtin(this, node, state)
    }
}

impl Process_19<Jump> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_jump(this, node, state)
    }
}

impl Process<UnsafeHoleyFloat64ToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_holey_float64_to_int32(this, node, state)
    }
}

impl Process_5<CheckStringOrOddball> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_string_or_oddball(this, node, state)
    }
}

impl Process_17<StoreTaggedFieldWithWriteBarrier> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_tagged_field_with_write_barrier(this, node, state)
    }
}

impl Process_4<BranchIfFloat64Compare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_float64_compare(this, node, state)
    }
}

impl Process_2<ToName> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_name(this, node, state)
    }
}

impl Process_7<BigIntCompare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BigIntCompare, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_bigint_compare(this, node, state)
    }
}

impl Process_4<StoreDoubleConstantTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_double_constant_typed_array_element(this, node, state)
    }
}

impl Process_5<CheckHoleyFloat64IsSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_holey_float64_is_smi(this, node, state)
    }
}

impl Process_15<CreateArrayLiteral> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateArrayLiteral, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_array_literal(this, node, state)
    }
}

impl Process_3<ProcessWasmArgument> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ProcessWasmArgument, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_process_wasm_argument(this, node, state)
    }
}

impl Process_6<HoleyFloat64Constant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_holey_float64_constant(this, node, state)
    }
}

impl Process_4<BranchIfInt32BitwiseAndNonZero> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_int32_bitwise_and_non_zero(this, node, state)
    }
}

impl Process<LoadDoubleDataViewElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_double_data_view_element(this, node, state)
    }
}

impl Process_5<CheckStringOrStringWrapper> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_string_or_string_wrapper(this, node, state)
    }
}

impl Process<LoadDataViewByteLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_data_view_byte_length(this, node, state)
    }
}

impl Process_4<AssertEscapeAnalysisElided> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assert_escape_analysis_elided(this, node, state)
    }
}

impl Process<Float64Divide> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Divide, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_divide(this, node, state)
    }
}

impl Process_7<Float64Ieee754Binary> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_ieee754_binary(this, node, state)
    }
}

impl Process_5<CheckDetectableCallable> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_detectable_callable(this, node, state)
    }
}

impl Process_4<AssertRangeFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssertRangeFloat64, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_assert_range_float64(this, node, state)
    }
}

impl Process_2<GenericSubtract> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericSubtract, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_subtract(this, node, state)
    }
}

impl Process<Float64ToUint8Clamped> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_to_uint8_clamped(this, node, state)
    }
}

impl Process<UnsafeSmiTagHoleyFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_tag_holey_float64(this, node, state)
    }
}

impl Process_27<LoadTaggedFieldByFieldIndex> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_tagged_field_by_field_index(this, node, state)
    }
}

impl Process_7<StringIndexOf> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringIndexOf, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_index_of(this, node, state)
    }
}

impl Process_20<TestInstanceOf> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TestInstanceOf, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_test_instance_of(this, node, state)
    }
}

impl Process_3<CheckedSmiTagUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiTagUint32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_tag_uint32(this, node, state)
    }
}

impl Process_16<ThrowIfNotSuperConstructor> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_throw_if_not_super_constructor(this, node, state)
    }
}

impl Process_15<CreateShallowObjectLiteral> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_shallow_object_literal(this, node, state)
    }
}

impl Process_4<BranchIfIntPtrToBooleanTrue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_int_ptr_to_boolean_true(this, node, state)
    }
}

impl Process_2<GenericModulus> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericModulus, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_modulus(this, node, state)
    }
}

impl Process<InlinedAllocation> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut InlinedAllocation, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_inlined_allocation(this, node, state)
    }
}

impl Process<Float64Modulus> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Modulus, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_modulus(this, node, state)
    }
}

impl Process<Float64Round> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Round, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_round(this, node, state)
    }
}

impl Process_17<StoreTaggedFieldNoWriteBarrier> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_tagged_field_no_write_barrier(this, node, state)
    }
}

impl Process<Float64Max> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Max, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_max(this, node, state)
    }
}

impl Process_2<StringEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringEqual, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_equal(this, node, state)
    }
}

impl Process_7<Float64Exponentiate> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Exponentiate, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_exponentiate(this, node, state)
    }
}

impl Process<UnsafeSmiTagInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeSmiTagInt32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_smi_tag_int32(this, node, state)
    }
}

impl Process<Float64SameValue> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64SameValue, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_same_value(this, node, state)
    }
}

impl Process<Int32ToBoolean> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32ToBoolean, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_to_boolean(this, node, state)
    }
}

impl Process<GeneratorRestoreRegister> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generator_restore_register(this, node, state)
    }
}

impl Process_4<StoreInt32ContextCell> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_int32_context_cell(this, node, state)
    }
}

impl Process_2<NumberToString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NumberToString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_number_to_string(this, node, state)
    }
}

impl Process_5<CheckJSDataViewBounds> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_js_data_view_bounds(this, node, state)
    }
}

impl Process_4<StoreDoubleDataViewElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_double_data_view_element(this, node, state)
    }
}

impl Process_3<CheckedFloat64ToUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_float64_to_uint32(this, node, state)
    }
}

impl Process_26<CallWithArrayLike> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CallWithArrayLike, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_call_with_array_like(this, node, state)
    }
}

impl Process<LoadInt32DataViewElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_int32_data_view_element(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToSmiSizedInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_holey_float64_to_smi_sized_int32(this, node, state)
    }
}

impl Process_11<StoreFixedArrayElementNoWriteBarrier> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_fixed_array_element_no_write_barrier(this, node, state)
    }
}

impl Process<Int32Multiply> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Multiply, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_multiply(this, node, state)
    }
}

impl Process_7<MapPrototypeGet> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut MapPrototypeGet, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_map_prototype_get(this, node, state)
    }
}

impl Process_6<Identity> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Identity, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_identity(this, node, state)
    }
}

impl Process_3<TruncateCheckedNumberOrOddballToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_checked_number_or_oddball_to_int32(this, node, state)
    }
}

impl Process_6<Int32Constant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Constant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_constant(this, node, state)
    }
}

impl Process_25<CheckMaglevType> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaglevType, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_maglev_type(this, node, state)
    }
}

impl Process_2<GenericExponentiate> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericExponentiate, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_exponentiate(this, node, state)
    }
}

impl Process<Int32Compare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Compare, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_compare(this, node, state)
    }
}

impl Process<Int32Divide> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32Divide, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_divide(this, node, state)
    }
}

impl Process_6<GetContinuationPreservedEmbedderData> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_get_continuation_preserved_embedder_data(this, node, state)
    }
}

impl Process_4<StoreFixedDoubleArrayHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_fixed_double_array_hole(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_holey_float64_to_float64(this, node, state)
    }
}

impl Process_16<ThrowSuperAlreadyCalledIfNotTdzHole> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_throw_super_already_called_if_not_tdz_hole(this, node, state)
    }
}

impl Process_9<BranchIfUndefinedOrNull> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_undefined_or_null(this, node, state)
    }
}

impl Process_5<CheckInt32IsSmi> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckInt32IsSmi, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_int32_is_smi(this, node, state)
    }
}

impl Process_12<CheckedObjectToIndex> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_object_to_index(this, node, state)
    }
}

impl Process<ToBoolean> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ToBoolean, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_to_boolean(this, node, state)
    }
}

impl Process_3<CheckedSmiIncrement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckedSmiIncrement, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_smi_increment(this, node, state)
    }
}

impl Process_14<CheckMapsWithMigration> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_maps_with_migration(this, node, state)
    }
}

impl Process_9<BranchIfReferenceEqual> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_reference_equal(this, node, state)
    }
}

impl Process<LoadFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadFloat64, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_float64(this, node, state)
    }
}

impl Process<NewConsString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NewConsString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_new_cons_string(this, node, state)
    }
}

impl Process<TruncateUnsafeNumberOrOddballToInt32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_truncate_unsafe_number_or_oddball_to_int32(this, node, state)
    }
}

impl Process_4<Return> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_return(this, node, state)
    }
}

impl Process_9<BranchIfRootConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_root_constant(this, node, state)
    }
}

impl Process_25<FulfillPromise> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut FulfillPromise, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_fulfill_promise(this, node, state)
    }
}

impl Process_5<CheckNumber> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckNumber, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_check_number(this, node, state)
    }
}

impl Process_2<StoreGlobal> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreGlobal, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_global(this, node, state)
    }
}

impl Process_4<BranchIfJSReceiver> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfJSReceiver, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_js_receiver(this, node, state)
    }
}

impl Process<ChangeInt32ToFloat64> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_change_int32_to_float64(this, node, state)
    }
}

impl Process<MapPrototypeGetInt32Key> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_map_prototype_get_int32_key(this, node, state)
    }
}

impl Process_2<GenericNegate> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericNegate, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_negate(this, node, state)
    }
}

impl Process_2<SetNamedGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetNamedGeneric, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_set_named_generic(this, node, state)
    }
}

impl Process<UnsafeInt32ToUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut UnsafeInt32ToUint32, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_unsafe_int32_to_uint32(this, node, state)
    }
}

impl Process<Int32ShiftRightLogical> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_shift_right_logical(this, node, state)
    }
}

impl Process_2<GenericDecrement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut GenericDecrement, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_generic_decrement(this, node, state)
    }
}

impl Process_2<SmiToString> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SmiToString, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_smi_to_string(this, node, state)
    }
}

impl Process_11<ReduceInterruptBudgetForReturn> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_reduce_interrupt_budget_for_return(this, node, state)
    }
}

impl Process_2<StoreInArrayLiteralGeneric> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_in_array_literal_generic(this, node, state)
    }
}

impl Process<StringLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StringLength, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_string_length(this, node, state)
    }
}

impl Process_16<ThrowIfNotCallable> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut ThrowIfNotCallable, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_throw_if_not_callable(this, node, state)
    }
}

impl Process<LoadSignedIntTypedArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_signed_int_typed_array_element(this, node, state)
    }
}

impl Process_15<CreateRegExpLiteral> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CreateRegExpLiteral, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_create_regexp_literal(this, node, state)
    }
}

impl Process<IntPtrToBoolean> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut IntPtrToBoolean, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int_ptr_to_boolean(this, node, state)
    }
}

impl Process<SetPendingMessage> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut SetPendingMessage, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_set_pending_message(this, node, state)
    }
}

impl Process_11<TransitionAndStoreArrayElement> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_transition_and_store_array_element(this, node, state)
    }
}

impl Process<Float64Min> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Float64Min, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_float64_min(this, node, state)
    }
}

impl Process_11<StoreFixedArrayElementWithWriteBarrier> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_store_fixed_array_element_with_write_barrier(this, node, state)
    }
}

impl Process<LoadTypedArrayLength> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_load_typed_array_length(this, node, state)
    }
}

impl Process_6<TaggedIndexConstant> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut TaggedIndexConstant, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_tagged_index_constant(this, node, state)
    }
}

impl Process<Int32BitwiseNot> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Int32BitwiseNot, state: *const ProcessingState) -> ProcessResult {
        ValueLocationConstraintProcessor::process_int32_bitwise_not(this, node, state)
    }
}

impl Process_4<BranchIfUint32Compare> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_branch_if_uint32_compare(this, node, state)
    }
}

impl Process_3<CheckedHoleyFloat64ToUint32> for ValueLocationConstraintProcessor {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ValueLocationConstraintProcessor::process_checked_holey_float64_to_uint32(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressedUseMarkingProcessor {
    pub _empty: u8,
}

impl DecompressedUseMarkingProcessor {
    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        T: MarkTaggedInputsAsDecompressing<U>,
    {
        <T as MarkTaggedInputsAsDecompressing<U>>::mark_tagged_inputs_as_decompressing(node as *mut T);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MarkTaggedInputsAsDecompressing_2,
    {
        <NodeT as MarkTaggedInputsAsDecompressing_2>::mark_tagged_inputs_as_decompressing(node);
        ProcessResult::Continue
    }
}

impl PostProcessBasicBlock for DecompressedUseMarkingProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        DecompressedUseMarkingProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for DecompressedUseMarkingProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        DecompressedUseMarkingProcessor::pre_process_basic_block(this, block)
    }
}

impl<NodeT: Copy, T: Copy, U: Copy> maglev_post_hoc_optimizations_processors::Process<NodeT, T, U>
    for DecompressedUseMarkingProcessor
where
    T: MarkTaggedInputsAsDecompressing<U>,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        DecompressedUseMarkingProcessor::process::<NodeT, T, U>(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxCallDepthProcessor {
    pub max_call_stack_args: i32,
    pub max_deopted_stack_size: i32,
    /// Optimize update_max_deopted_stack_size to not re-calculate if it sees the same
    /// compilation unit multiple times in a row.
    pub last_seen_unit: *const MaglevCompilationUnit,
}

impl MaxCallDepthProcessor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            max_call_stack_args: 0,
            max_deopted_stack_size: 0,
            last_seen_unit: std::ptr::null::<MaglevCompilationUnit>(),
        }
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        Graph::set_max_call_stack_args(graph, (*this).max_call_stack_args as u32);
        Graph::set_max_deopted_stack_size(graph, (*this).max_deopted_stack_size as u32);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_3,
    {
        let node_stack_args = <NodeT as MaxCallStackArgs_3>::max_call_stack_args(node);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_5,
    {
        let mut node_stack_args = <NodeT as MaxCallStackArgs_5>::max_call_stack_args(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        Self::update_max_deopted_stack_size(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_2,
    {
        let mut node_stack_args = <NodeT as MaxCallStackArgs_2>::max_call_stack_args(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_6,
    {
        let node_stack_args = <NodeT as MaxCallStackArgs_6>::max_call_stack_args(node);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        Self::update_max_deopted_stack_size(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::update_max_deopted_stack_size(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs,
    {
        let node_stack_args = <NodeT as MaxCallStackArgs>::max_call_stack_args(node);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        Self::update_max_deopted_stack_size(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_7,
    {
        let mut node_stack_args = <NodeT as MaxCallStackArgs_7>::max_call_stack_args(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        Self::update_max_deopted_stack_size(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::update_max_deopted_stack_size(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: MaxCallStackArgs_4,
    {
        let mut node_stack_args = <NodeT as MaxCallStackArgs_4>::max_call_stack_args(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        (*this).max_call_stack_args = (*this).max_call_stack_args.max(node_stack_args);
        Self::update_max_deopted_stack_size(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_9<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_max_deopted_stack_size(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_max_deopted_stack_size(this: *mut Self, deopt_info: *mut DeoptInfo) {
        let mut deopt_frame = DeoptInfo::top_frame(deopt_info) as *const DeoptFrame;
        if matches!(DeoptFrame::type_(deopt_frame), FrameType::InterpretedFrame) {
            if InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(deopt_frame)) == (*this).last_seen_unit {
                return;
            }
            (*this).last_seen_unit = InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(deopt_frame));
        }
        let mut frame_size: i32 = 0;
        loop {
            if matches!(DeoptFrame::type_(deopt_frame), FrameType::InterpretedFrame) {
                // Include the maximum outgoing arguments of each parent frame in the
                // deopt chain, which may be larger at another call site in that parent
                // frame than at the current inlined call site.
                frame_size = frame_size.max(
                    MaglevCompilationUnit::max_arguments(InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(
                        deopt_frame,
                    ))) as i32
                        * SYSTEM_POINTER_SIZE,
                );
            }
            frame_size = frame_size.wrapping_add(Self::conservative_frame_size(this, deopt_frame));
            deopt_frame = DeoptFrame::parent_const(deopt_frame);
            if deopt_frame.is_null() {
                break;
            }
        }
        (*this).max_deopted_stack_size = frame_size.max((*this).max_deopted_stack_size);
    }

    #[inline]
    pub unsafe fn conservative_frame_size(this: *mut Self, deopt_frame: *const DeoptFrame) -> i32 {
        match DeoptFrame::type_(deopt_frame) {
            FrameType::InterpretedFrame => {
                let info = UnoptimizedFrameInfo::conservative(
                    MaglevCompilationUnit::parameter_count(InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(
                        deopt_frame,
                    ))) as i32,
                    MaglevCompilationUnit::register_count(InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(
                        deopt_frame,
                    ))),
                );
                info.frame_size_in_bytes() as i32
            }
            FrameType::ConstructInvokeStubFrame => {
                FastConstructStubFrameInfo::conservative().frame_size_in_bytes() as i32
            }
            FrameType::InlinedArgumentsFrame => {
                (InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(deopt_frame))
                    .size()
                    .wrapping_sub(MaglevCompilationUnit::parameter_count(InlinedArgumentsDeoptFrame::unit(
                        DeoptFrame::as_inlined_arguments(deopt_frame),
                    )) as usize) as i32)
                    .wrapping_mul(SYSTEM_POINTER_SIZE)
                    .max(0)
            }
            FrameType::BuiltinContinuationFrame => {
                // PC + FP + Closure + Params + Context
                let frame = DeoptFrame::as_builtin_continuation(deopt_frame);
                let info = BuiltinContinuationFrameInfo::conservative(
                    BuiltinContinuationDeoptFrame::translation_height(frame),
                    &Builtins::CallInterfaceDescriptorFor(*BuiltinContinuationDeoptFrame::builtin_id(frame)),
                    RegisterConfiguration::default(),
                );
                BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const info) as i32
            }
        }
    }
}

impl PostProcessBasicBlock for MaxCallDepthProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaxCallDepthProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for MaxCallDepthProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaxCallDepthProcessor::pre_process_basic_block(this, block)
    }
}

pub trait Process_28<NodeT>: Sized {
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult;
}

impl<NodeT: Copy> Process_28<NodeT> for MaxCallDepthProcessor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        MaxCallDepthProcessor::process::<NodeT>(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor {
    pub compilation_info: *mut MaglevCompilationInfo,
    pub regalloc_block_info: *mut RegallocBlockInfo,
    pub loop_used_nodes: VectorLoopUsedNodes,
    pub next_node_id: u32,
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            compilation_info: (*p1).compilation_info,
            regalloc_block_info: (*p1).regalloc_block_info,
            loop_used_nodes: VectorLoopUsedNodes::new_move(&raw mut (*p1).loop_used_nodes),
            next_node_id: (*p1).next_node_id,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorLoopUsedNodes::destroy_2(&raw mut (*this).loop_used_nodes); }
}

impl Destroy for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LiveRangeAndNextUseProcessor::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessorNodeUse {
    /// First and last register use inside a loop.
    pub first_register_use: u32,
    pub last_register_use: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUsedNodes {
    pub used_nodes: MapNodeUse,
    pub first_call: u32,
    pub last_call: u32,
    pub header: *mut BasicBlock,
}

impl rt::Destroy for LoopUsedNodes {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopUsedNodes) { LoopUsedNodes::destroy(this) }
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn new(
        compilation_info: *mut MaglevCompilationInfo,
        graph: *mut Graph,
        regalloc_block_info: *mut RegallocBlockInfo,
    ) -> Self {
        Self {
            compilation_info,
            regalloc_block_info,
            loop_used_nodes: VectorLoopUsedNodes::new(),
            next_node_id: FIRST_VALID_NODE_ID,
        }
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if !BasicBlock::has_state(block) {
            return BlockProcessResult::Continue;
        }
        if MergePointInterpreterFrameState::is_loop(BasicBlock::state(block)) {
            {
                rt::temp!(t, LoopUsedNodes);
                let v = t.p();
                MapNodeUse::construct(&raw mut (*v).used_nodes);
                (*v).first_call = INVALID_NODE_ID;
                (*v).last_call = INVALID_NODE_ID;
                (*v).header = block;
                VectorLoopUsedNodes::push_back_move_move_3(&raw mut (*this).loop_used_nodes, t.live());
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        U: KProperties,
    {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<T, NodeT>::properties::<U>(node as *const NodeTMixin<T, NodeT>)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        T: KProperties,
    {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::properties::<T>(
                node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_2::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        U: KProperties,
    {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<T, NodeT>::properties::<U>(node as *const NodeTMixin<T, NodeT>)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: KProperties,
    {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::properties::<NodeT>(
                node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_3::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        T: KProperties,
    {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::properties::<T>(
                node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_4::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: KProperties,
    {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<T, NodeT>::properties::<NodeT>(node as *const NodeTMixin<T, NodeT>)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_2::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        T: KProperties,
        Self: MarkInputUses<NodeT>,
    {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<UnconditionalControlNode, NodeT>::properties::<T>(
                node as *const NodeTMixin<UnconditionalControlNode, NodeT>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        <Self as MarkInputUses<NodeT>>::mark_input_uses(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: KProperties,
    {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<T, NodeT>::properties::<NodeT>(node as *const NodeTMixin<T, NodeT>)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_4::<NodeT>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_input_uses<NodeT: Copy>(this: *mut Self, mut node: *mut NodeT, state: *const ProcessingState) {
        let mut loop_used_nodes = Self::get_current_loop_used_nodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order::<MarkInputUsesClosure<NodeT>>(
            node as *mut NodeBase,
            &mut MarkInputUsesClosure::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_2<NodeT: Copy>(this: *mut Self, mut node: *mut NodeT, state: *const ProcessingState) {
        let mut loop_used_nodes = Self::get_current_loop_used_nodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order::<MarkInputUsesClosure<NodeT>>(
            node as *mut NodeBase,
            &mut MarkInputUsesClosure::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::mark_checkpoint_nodes::<EagerDeoptInfo>(
            this,
            node as *mut NodeBase,
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_3<NodeT: Copy>(this: *mut Self, mut node: *mut NodeT, state: *const ProcessingState) {
        let mut loop_used_nodes = Self::get_current_loop_used_nodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order::<MarkInputUsesClosure<NodeT>>(
            node as *mut NodeBase,
            &mut MarkInputUsesClosure::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::mark_checkpoint_nodes::<EagerDeoptInfo>(
            this,
            node as *mut NodeBase,
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
        Self::mark_checkpoint_nodes::<LazyDeoptInfo>(
            this,
            node as *mut NodeBase,
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_4<NodeT: Copy>(this: *mut Self, mut node: *mut NodeT, state: *const ProcessingState) {
        let mut loop_used_nodes = Self::get_current_loop_used_nodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order::<MarkInputUsesClosure<NodeT>>(
            node as *mut NodeBase,
            &mut MarkInputUsesClosure::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::mark_checkpoint_nodes::<LazyDeoptInfo>(
            this,
            node as *mut NodeBase,
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_checkpoint_nodes<DeoptInfoT: Copy>(
        this: *mut Self,
        node: *mut NodeBase,
        deopt_info: *mut DeoptInfoT,
        mut loop_used_nodes: *mut LoopUsedNodes,
        state: *const ProcessingState,
    ) where
        DeoptInfoT: ForEachInput<
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT>,
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT>,
            > + ForEachInput<
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT>,
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT>,
            >,
    {
        let mut use_id = NodeBase::id(node) as i32;
        if !DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
            let mut count: usize = 0;
            <DeoptInfoT as ForEachInput<
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT>,
                LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT>,
            >>::for_each_input(
                deopt_info,
                &mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure::<DeoptInfoT> {
                    count: &raw mut count,
                    _of: std::marker::PhantomData,
                },
            );
            DeoptInfo::initialize_input_locations(
                deopt_info as *mut DeoptInfo,
                MaglevCompilationInfo::zone((*this).compilation_info),
                count,
            );
        }
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        <DeoptInfoT as ForEachInput<
            LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT>,
            LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT>,
        >>::for_each_input(
            deopt_info,
            &mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2::<DeoptInfoT> {
                this_: this,
                use_id: &raw mut use_id,
                input: &raw mut input,
                loop_used_nodes: &raw mut loop_used_nodes,
                _of: std::marker::PhantomData,
            },
        );
        let _cmp = cmp_eq_impl_input_location(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, v8_fatal, c"input == deopt_info->input_locations_end()");
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<ValueNode, Phi>::properties::<NodeBase>(node as *const NodeTMixin<ValueNode, Phi>))
                .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixinReduceInterruptBudgetForLoop::properties::<ReduceInterruptBudgetForLoop>(
                node as *const NodeTMixinReduceInterruptBudgetForLoop,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::mark_input_uses_3::<ReduceInterruptBudgetForLoop>(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v = (*this).next_node_id;
            (*this).next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixinVirtualObject::properties::<NodeBase>(node as *const NodeTMixinVirtualObject)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == INVALID_NODE_ID {
                (*loop_used_nodes).first_call = VirtualObject::id(node);
            }
            (*loop_used_nodes).last_call = VirtualObject::id(node);
        }
        Self::mark_input_uses_virtual_object(this, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_input_uses_virtual_object(
        this: *mut Self,
        mut node: *mut VirtualObject,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::get_current_loop_used_nodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order_mark_input_uses_closure(
            node as *mut NodeBase,
            &mut MarkInputUsesClosure::<VirtualObject> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkInputUsesClosure<NodeT> {
    pub this_: *mut LiveRangeAndNextUseProcessor,
    pub node: *mut *mut NodeT,
    pub loop_used_nodes: *mut *mut LoopUsedNodes,
}

impl<NodeT: Copy> MarkInputUsesClosure<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: InputAllocationPolicy, input: Input) {
        LiveRangeAndNextUseProcessor::mark_use(
            (*this).this_,
            input.node(),
            NodeBase::id(*(*this).node as *const NodeBase),
            input.location(),
            *(*this).loop_used_nodes,
        );
    }
}

impl MarkInputUsesClosure<VirtualObject> {
    #[inline]
    pub unsafe fn call_virtual_object(this: *const Self, p1: InputAllocationPolicy, input: Input) {
        LiveRangeAndNextUseProcessor::mark_use(
            (*this).this_,
            input.node(),
            VirtualObject::id(*(*this).node),
            input.location(),
            *(*this).loop_used_nodes,
        );
    }
}

impl LiveRangeAndNextUseProcessor {
    // Specialize the two unconditional jumps to extend their Phis' inputs' live
    // ranges.

    #[inline]
    pub unsafe fn mark_input_uses_jump_loop(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) {
        let predecessor_id = BasicBlock::predecessor_id(ProcessingState::block(state));
        let target = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        let use_ = NodeBase::id(&raw const (*node).base.base.base.base.base.base);
        rt::object!(
            loop_used_nodes =
                LoopUsedNodes::construct_move(VectorLoopUsedNodes::back(&raw mut (*this).loop_used_nodes))
        );
        VectorLoopUsedNodes::pop_back_2(&raw mut (*this).loop_used_nodes);
        let outer_loop_used_nodes = Self::get_current_loop_used_nodes(this);
        if BasicBlock::has_phi(target) {
            let range = BasicBlock::phis(target);
            let mut begin = <ThreadedListBase<Phi>>::begin(range);
            let end = <ThreadedListBase<Phi>>::end(range);
            while !begin.eq(end) {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                let input = NodeBase::input(&raw mut (*phi).base.base, predecessor_id);
                Self::mark_use(this, input.node(), use_, input.location(), outer_loop_used_nodes);
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
        if !MapNodeUse::empty(&raw const (*loop_used_nodes).used_nodes) {
            // Try to avoid unnecessary reloads or spills across the back-edge based
            // on use positions and calls inside the loop.
            let loop_info = &raw mut (*RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo::arrow(
                &RawHashSetRegallocLoopInfo::emplace::<*mut u32, *mut Zone, u32, *mut Zone>(
                    &raw mut (*(*this).regalloc_block_info).loop_info.base.base,
                    &mut BasicBlock::id((*loop_used_nodes).header),
                    &mut MaglevCompilationInfo::zone((*this).compilation_info),
                )
                .first,
            ))
            .second;
            let mut begin = MapNodeUse::begin(&raw mut (*loop_used_nodes).used_nodes);
            let end = MapNodeUse::end(&raw mut (*loop_used_nodes).used_nodes);
            while ne::<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, TreeNodeNodeUse>(begin, end) {
                let p = *__map_iterator::<TreeIteratorNodeUse>::deref(&raw const begin);
                // If the node is used before the first call and after the last call,
                // keep it in a register across the back-edge.
                if p.second.first_register_use != INVALID_NODE_ID
                    && ((*loop_used_nodes).first_call == INVALID_NODE_ID
                        || (p.second.first_register_use <= (*loop_used_nodes).first_call
                            && p.second.last_register_use > (*loop_used_nodes).last_call))
                {
                    ZoneList::<*mut ValueNode>::add_2(
                        &raw mut (*loop_info).reload_hints,
                        p.first,
                        MaglevCompilationInfo::zone((*this).compilation_info),
                    );
                }
                // If the node is not used, or used after the first call and before the
                // last call, keep it spilled across the back-edge.
                if p.second.first_register_use == INVALID_NODE_ID
                    || ((*loop_used_nodes).first_call != INVALID_NODE_ID
                        && p.second.first_register_use > (*loop_used_nodes).first_call
                        && p.second.last_register_use <= (*loop_used_nodes).last_call)
                {
                    ZoneList::<*mut ValueNode>::add_2(
                        &raw mut (*loop_info).spill_hints,
                        p.first,
                        MaglevCompilationInfo::zone((*this).compilation_info),
                    );
                }
                __map_iterator::<TreeIteratorNodeUse>::inc(&raw mut begin);
            }
            // Uses of nodes in this loop may need to propagate to an outer loop, so
            // that they're lifetime is extended there too.
            // TODO(leszeks): We only need to extend the lifetime in one outermost
            // loop, allow nodes to be "moved" between lifetime extensions.
            let used_node_inputs = Zone::allocate_vector::<pair<*mut ValueNode, InputLocation>>(
                MaglevCompilationInfo::zone((*this).compilation_info),
                MapNodeUse::size(&raw const (*loop_used_nodes).used_nodes),
            );
            let mut i: i32 = 0;
            let mut begin_2 = MapNodeUse::begin(&raw mut (*loop_used_nodes).used_nodes);
            let end_2 = MapNodeUse::end(&raw mut (*loop_used_nodes).used_nodes);
            while ne::<*mut ValueNode, LiveRangeAndNextUseProcessorNodeUse, TreeNodeNodeUse>(begin_2, end_2) {
                let parts = __map_iterator::<TreeIteratorNodeUse>::deref(&raw const begin_2);
                let used_node = &raw const (*parts).first;
                let input_pair = used_node_inputs.index(i as usize);
                i = i.wrapping_add(1);
                (*input_pair).first = *used_node;
                rt::new_at(&raw mut (*input_pair).second, InputLocation::new());
                Self::mark_use(this, *used_node, use_, &raw mut (*input_pair).second, outer_loop_used_nodes);
                __map_iterator::<TreeIteratorNodeUse>::inc(&raw mut begin_2);
            }
            JumpLoop::set_used_nodes(node, used_node_inputs);
        }
    }

    #[inline]
    pub unsafe fn mark_input_uses_jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) {
        Self::mark_jump_input_uses(
            this,
            NodeBase::id(&raw const (*node).base.base.base.base.base.base),
            UnconditionalControlNode::target(&raw const (*node).base.base.base.base),
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_checkpointed_jump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) {
        Self::mark_jump_input_uses(
            this,
            NodeBase::id(&raw const (*node).base.base.base.base.base.base),
            UnconditionalControlNode::target(&raw const (*node).base.base.base.base),
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_jump_input_uses(
        this: *mut Self,
        use_: u32,
        target: *mut BasicBlock,
        state: *const ProcessingState,
    ) {
        let i = BasicBlock::predecessor_id(ProcessingState::block(state));
        if !BasicBlock::has_phi(target) {
            return;
        }
        let loop_used_nodes = Self::get_current_loop_used_nodes(this);
        let phis = BasicBlock::phis(target);
        let mut it = <ThreadedListBase<Phi>>::begin(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end(phis);
            it.eq(a)
        } {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut it);
            if !ValueNode::is_used(phi as *const ValueNode) {
                // Skip unused phis -- we're processing phis out of order with the dead
                // node sweeping processor, so we will still observe unused phis here.
                // We can eagerly remove them while we're at it so that the dead node
                // sweeping processor doesn't have to revisit them.
                it = <ThreadedListBase<Phi>>::remove_at(phis, it);
            } else {
                let input = NodeBase::input(&raw mut (*phi).base.base, i);
                Self::mark_use(this, input.node(), use_, input.location(), loop_used_nodes);
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
            }
        }
    }
}

impl LoopUsedNodes {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        MapNodeUse::construct_move(&raw mut (*this).used_nodes, &raw mut (*p1).used_nodes);
        (*this).first_call = (*p1).first_call;
        (*this).last_call = (*p1).last_call;
        (*this).header = (*p1).header;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapNodeUse::destroy_4::<allocator<TreeNodeNodeUse>>(&raw mut (*this).used_nodes);
    }
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn get_current_loop_used_nodes(this: *mut Self) -> *mut LoopUsedNodes {
        if VectorLoopUsedNodes::empty(&raw const (*this).loop_used_nodes) {
            return std::ptr::null_mut::<LoopUsedNodes>();
        }
        VectorLoopUsedNodes::back(&raw mut (*this).loop_used_nodes)
    }

    #[inline]
    pub unsafe fn mark_use(
        this: *mut Self,
        mut node: *mut ValueNode,
        use_id: u32,
        input: *mut InputLocation,
        loop_used_nodes: *mut LoopUsedNodes,
    ) {
        RegallocValueNodeInfo::record_next_use(ValueNode::regalloc_info(node), use_id, input);
        // If we are in a loop, loop_used_nodes is non-null. In this case, check if
        // the incoming node is from outside the loop, and make sure to extend its
        // lifetime to the loop end if yes.
        if !loop_used_nodes.is_null() {
            // If the node's id is smaller than the smallest id inside the loop, then
            // it must have been created before the loop. This means that it's alive
            // on loop entry, and therefore has to be alive across the loop back edge
            // too.
            if NodeBase::id(&raw const (*node).base.base) < BasicBlock::first_id((*loop_used_nodes).header) {
                let it = MapNodeUse::emplace_ref::<TreeNodeNodeUse, LiveRangeAndNextUseProcessorNodeUse>(
                    &raw mut (*loop_used_nodes).used_nodes,
                    &raw mut node,
                    &mut LiveRangeAndNextUseProcessorNodeUse {
                        first_register_use: INVALID_NODE_ID,
                        last_register_use: INVALID_NODE_ID,
                    },
                )
                .first;
                if (*ValueLocation::operand_mut(input as *mut ValueLocation)).is_unallocated() {
                    let operand = UnallocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(
                        input as *mut ValueLocation,
                    ));
                    if operand.has_register_policy()
                        || operand.has_fixed_register_policy()
                        || operand.has_fixed_fp_register_policy()
                    {
                        if (*__map_iterator::<TreeIteratorNodeUse>::arrow(&raw const it)).second.first_register_use
                            == INVALID_NODE_ID
                        {
                            (*__map_iterator::<TreeIteratorNodeUse>::arrow(&raw const it)).second.first_register_use =
                                use_id;
                        }
                        (*__map_iterator::<TreeIteratorNodeUse>::arrow(&raw const it)).second.last_register_use =
                            use_id;
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT> {
    pub count: *mut usize,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode) { *(*this).count = (*(*this).count).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT> {
    pub this_: *mut LiveRangeAndNextUseProcessor,
    pub use_id: *mut i32,
    pub input: *mut *mut InputLocation,
    pub loop_used_nodes: *mut *mut LoopUsedNodes,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        LiveRangeAndNextUseProcessor::mark_use(
            (*this).this_,
            node,
            *(*this).use_id as u32,
            *(*this).input,
            *(*this).loop_used_nodes,
        );
        *(*this).input = (*(*this).input).add(1);
    }
}

impl rt::Destroy for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeAndNextUseProcessor) { LiveRangeAndNextUseProcessor::destroy(this) }
}

impl PostProcessBasicBlock for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        LiveRangeAndNextUseProcessor::post_process_basic_block(this, block)
    }
}

impl PreProcessBasicBlock for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        LiveRangeAndNextUseProcessor::pre_process_basic_block(this, block)
    }
}

pub trait Process_21<NodeT, T, U>: Sized {
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult;
}

impl<NodeT: Copy, T: Copy, U: Copy> Process_21<NodeT, T, U> for LiveRangeAndNextUseProcessor
where
    U: KProperties,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        LiveRangeAndNextUseProcessor::process::<NodeT, T, U>(this, node, state)
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, p1: InputAllocationPolicy, input: Input);
}

impl<NodeT: Copy> Call for MarkInputUsesClosure<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: InputAllocationPolicy, input: Input) {
        MarkInputUsesClosure::<NodeT>::call(this, p1, input)
    }
}

pub trait MarkInputUses<T>: Sized {
    unsafe fn mark_input_uses(this: *mut LiveRangeAndNextUseProcessor, node: *mut T, state: *const ProcessingState);
}

impl MarkInputUses<JumpLoop> for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn mark_input_uses(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) {
        LiveRangeAndNextUseProcessor::mark_input_uses_jump_loop(this, node, state)
    }
}

impl MarkInputUses<Jump> for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn mark_input_uses(this: *mut Self, node: *mut Jump, state: *const ProcessingState) {
        LiveRangeAndNextUseProcessor::mark_input_uses_jump(this, node, state)
    }
}

impl MarkInputUses<CheckpointedJump> for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn mark_input_uses(this: *mut Self, node: *mut CheckpointedJump, state: *const ProcessingState) {
        LiveRangeAndNextUseProcessor::mark_input_uses_checkpointed_jump(this, node, state)
    }
}

impl ConstructCopy<*mut LoopUsedNodes, 0, (), (), (), (), (), (), (), (), (), (), 0> for LoopUsedNodes {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { LoopUsedNodes::construct_move(this, p1) }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for LoopUsedNodes {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LoopUsedNodes::destroy(this) }
}

impl<DeoptInfoT: Copy> maglev_code_generator::Call
    for LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<DeoptInfoT>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut ValueNode) {
        LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure::<DeoptInfoT>::call(this, p1)
    }
}

impl<DeoptInfoT: Copy> maglev_code_generator::Call
    for LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<DeoptInfoT>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2::<DeoptInfoT>::call(this, node)
    }
}
