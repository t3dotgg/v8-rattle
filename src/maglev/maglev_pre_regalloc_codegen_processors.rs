// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pre-regalloc-codegen-processors.h

use crate::lib::algorithm::SORT;
use crate::lib::functional::less;
use crate::lib::utility::pair;
use crate::src::base::logging::check_eq;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::backend::instruction::UnallocatedOperand;
use crate::src::copies::base::small_vector::{INLINE_SIZE_32, INLINE_SIZE_4};
use crate::src::execution::frames::{BuiltinContinuationFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, Process, ProcessAllocationBlock, ProcessBigintBinaryOperation, ProcessBranchIfRootConstant,
    ProcessCall, ProcessCallForwardVarargs, ProcessCallKnownApiFunction, ProcessCallKnownJsFunction, ProcessCall_2,
    ProcessCheckDerivedConstructResult, ProcessCheckHeapObject, ProcessCheckNotHole, ProcessCheckedInt32ToUint32,
    ProcessCheckedNumberOrOddballToHoleyFloat64, ProcessConstruct, ProcessCreateArrayLiteral,
    ProcessCreateObjectLiteral, ProcessDeleteProperty, ProcessFloat64Constant, ProcessFloat64Ieee754Binary,
    ProcessFunctionEntryStackCheck, ProcessGenericModulus, ProcessHandleNoHeapWritesInterrupt, ProcessJumpLoop_3,
    ProcessNodeBase, ProcessResult, ProcessStoreFloat64ContextCell, ProcessStringEqual, ProcessTestInstanceOf,
    ProcessThrowIfNotCallable, ProcessThrowSuperAlreadyCalledIfNotTdzHole, ProcessUnsafeSmiTagIntPtr, ProcessingState,
};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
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
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EagerDeoptInfo, EnsureWritableFastElements,
    ExtendPropertiesBackingStore, FastCreateClosure, FixedInputNodeTMixin, Float64Abs, Float64Add, Float64Compare,
    Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary,
    Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round,
    Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare,
    FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation, Input,
    InputAllocationPolicy, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement,
    Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, IntPtrConstant,
    IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, LazyDeoptInfo, LoadContextSlot, LoadContextSlotNoCells,
    LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField, LoadDoubleConstantTypedArrayElement,
    LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength, LoadFixedArrayElement,
    LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement, LoadInt32,
    LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric, LoadSignedIntConstantTypedArrayElement,
    LoadSignedIntTypedArrayElement, LoadTaggedField, LoadTaggedFieldByFieldIndex, LoadTypedArrayLength,
    LoadUint32DataViewElement, LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot,
    MajorGCForCompilerTesting, MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded,
    NewConsString, Node, NodeBase, NodeTMixin, NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, Properties,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return,
    ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal,
    StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement,
    StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier,
    StringAt, StringConcat, StringEqual, StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice,
    StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf,
    TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, VarargsNodeTMixin, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::maglev_regalloc::{RegallocBlockInfo, RegallocLoopInfo};
use crate::src::maglev::maglev_regalloc_data::{ALLOCATABLE_DOUBLE_REGISTER_COUNT, ALLOCATABLE_GENERAL_REGISTER_COUNT};
use crate::src::maglev::maglev_regalloc_node_info::{FIRST_VALID_NODE_ID, INVALID_NODE_ID, InputLocation, RegallocNodeInfo};
use crate::src::zone::zone::Zone;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfoAllocationProcessor {
    pub zone: Ptr<Zone>,
}

impl RegallocNodeInfoAllocationProcessor {
    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) { self.m().zone = graph.zone(); }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<ValueNode>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_regalloc_info(
            self.zone
                .make_regalloc_value_node_info(self.zone, node.input_count(), node.get_machine_representation())
                .cast(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_base(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_regalloc_info(self.zone.make(RegallocNodeInfo::new(self.zone, node.input_count())));
        ProcessResult::Continue
    }
}

rt::forward!(RegallocNodeInfoAllocationProcessor as ProcessNodeBase<ValueNode>: process(&self, node: Ptr<ValueNode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(RegallocNodeInfoAllocationProcessor as ProcessNodeBase<NodeBase>: process(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_node_base);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueLocationConstraintProcessor {
    pub _empty: u8,
}

impl ValueLocationConstraintProcessor {
    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_compare(
        &self,
        node: Ptr<Float64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_add(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_already_loaded_map(
        &self,
        node: Ptr<CheckMapsWithAlreadyLoadedMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int_ptr(
        &self,
        node: Ptr<UnsafeSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide_with_overflow(
        &self,
        node: Ptr<Int32DivideWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        &self,
        node: Ptr<BigIntBinaryOperation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_continuation_preserved_embedder_data(
        &self,
        node: Ptr<SetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_iterator(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        &self,
        node: Ptr<GenericLessThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_hole(
        &self,
        node: Ptr<BranchIfFloat64IsHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_to_boolean_true(
        &self,
        node: Ptr<BranchIfToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_int32(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, node: Ptr<AssumeMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_constant(
        &self,
        node: Ptr<Uint32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_compare(
        &self,
        node: Ptr<BranchIfInt32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        &self,
        node: Ptr<Float64Ieee754Unary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_global(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        &self,
        node: Ptr<GenericStrictEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_unsigned_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadUnsignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_abs_with_overflow(
        &self,
        node: Ptr<Int32AbsWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_uint8_clamped(
        &self,
        node: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        &self,
        node: Ptr<ConstructForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_receiver_or_null_or_undefined(
        &self,
        node: Ptr<CheckJSReceiverOrNullOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_symbol(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_hole(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_equal(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_is_undefined_or_hole(
        &self,
        node: Ptr<BranchIfFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot(
        &self,
        node: Ptr<LoadContextSlot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_store(
        &self,
        node: Ptr<GeneratorStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int_ptr_to_float64(
        &self,
        node: Ptr<ChangeIntPtrToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_int32(
        &self,
        node: Ptr<CheckValueEqualsInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int32(
        &self,
        node: Ptr<CheckedSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        &self,
        node: Ptr<CheckDerivedConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_constant_gap_move(
        &self,
        node: Ptr<ConstantGapMove>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_untag(
        &self,
        node: Ptr<UnsafeSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_holey_float64(
        &self,
        node: Ptr<ChangeUint32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        &self,
        node: Ptr<HandleNoHeapWritesInterrupt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_to_float64(
        &self,
        node: Ptr<UnsafeNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_constant_typed_array_element(
        &self,
        node: Ptr<LoadDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_typed_array_element(
        &self,
        node: Ptr<StoreIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trap(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_smi(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_closure(
        &self,
        node: Ptr<CreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        &self,
        node: Ptr<ObjectIsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        &self,
        node: Ptr<AllocationBlock>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_object(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_sqrt(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        &self,
        node: Ptr<CheckValueEqualsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_deopt(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_dynamic_value(
        &self,
        node: Ptr<CheckDynamicValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_next(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        &self,
        node: Ptr<GenericGreaterThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_heap_object(
        &self,
        node: Ptr<CheckHeapObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        &self,
        node: Ptr<CheckHomomorphicMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        &self,
        node: Ptr<CreateFunctionContext>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_silenced_float64(
        &self,
        node: Ptr<Float64ToSilencedFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_root_constant(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead_value(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_add(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_holey_double_array_element(
        &self,
        node: Ptr<StoreFixedHoleyDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_fast_array_elements(
        &self,
        node: Ptr<CreateFastArrayElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_negate(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undetectable(
        &self,
        node: Ptr<BranchIfUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        &self,
        node: Ptr<CallWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        &self,
        node: Ptr<GetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_uint32_is_smi(
        &self,
        node: Ptr<CheckUint32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        &self,
        node: Ptr<GenericShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_enum_cache_length(
        &self,
        node: Ptr<LoadEnumCacheLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_returned_value(
        &self,
        node: Ptr<ReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_substring(
        &self,
        node: Ptr<StringSubstring>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        &self,
        node: Ptr<ExtendPropertiesBackingStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_bounds(
        &self,
        node: Ptr<CheckTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        &self,
        node: Ptr<LoadNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_boolean(
        &self,
        node: Ptr<Float64ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(
        &self,
        node: Ptr<UpdateJSArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        &self,
        node: Ptr<ConvertReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement(
        &self,
        node: Ptr<Int32Decrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_constant_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        &self,
        node: Ptr<HoleyFloat64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int32_to_holey_float64(
        &self,
        node: Ptr<ChangeInt32ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        &self,
        node: Ptr<GenericShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_concat(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_typed_array_element(
        &self,
        node: Ptr<StoreDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        &self,
        node: Ptr<GenericLessThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        &self,
        node: Ptr<TruncateFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        &self,
        node: Ptr<GenericBitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_hole_to_undefined(
        &self,
        node: Ptr<ConvertHoleToUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        &self,
        node: Ptr<BuiltinStringFromCharCode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        &self,
        node: Ptr<MajorGCForCompilerTesting>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_decrement(
        &self,
        node: Ptr<CheckedSmiDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_switch(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        &self,
        node: Ptr<SetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_second_returned_value(
        &self,
        node: Ptr<GetSecondReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_register_input(
        &self,
        node: Ptr<RegisterInput>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        &self,
        node: Ptr<CreateShallowArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        &self,
        node: Ptr<GenericGreaterThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_rest_length(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_cons_string_map(
        &self,
        node: Ptr<ConsStringMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_constant(
        &self,
        node: Ptr<Float64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        &self,
        node: Ptr<DefineKeyedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_retain(&self, node: Ptr<Retain>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_length(
        &self,
        node: Ptr<ArgumentsLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_undetectable(
        &self,
        node: Ptr<TestUndetectable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_modulus_with_overflow(
        &self,
        node: Ptr<Int32ModulusWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_count_leading_zeros(
        &self,
        node: Ptr<Float64CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        &self,
        node: Ptr<GenericBitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_float64(
        &self,
        node: Ptr<CheckedNumberToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unwrap_string_wrapper(
        &self,
        node: Ptr<UnwrapStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_int32(
        &self,
        node: Ptr<AssertRangeInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_condition(
        &self,
        node: Ptr<CheckInt32Condition>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        &self,
        node: Ptr<Float64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_holey_float64(
        &self,
        node: Ptr<UnsafeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        &self,
        node: Ptr<GenericDivide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        &self,
        node: Ptr<IntPtrToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_initial_value(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_at(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_uint32_to_float64(
        &self,
        node: Ptr<ChangeUint32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_typed_array_bounds(
        &self,
        node: Ptr<BranchIfTypedArrayBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_count_leading_zeros(
        &self,
        node: Ptr<Int32CountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        &self,
        node: Ptr<Uint32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int_ptr_is_smi(
        &self,
        node: Ptr<CheckIntPtrIsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        &self,
        node: Ptr<CallKnownApiFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_is_undefined_or_hole(
        &self,
        node: Ptr<HoleyFloat64IsUndefinedOrHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        &self,
        node: Ptr<GenericIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_peeled(&self, node: Ptr<AssertPeeled>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_heap_constant(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        &self,
        node: Ptr<Int32ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64_context_cell(
        &self,
        node: Ptr<StoreFloat64ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        &self,
        node: Ptr<DefineNamedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        &self,
        node: Ptr<GenericBitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        &self,
        node: Ptr<LoadDictionaryField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abort(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        &self,
        node: Ptr<WeakMapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_or_oddball_to_float64(
        &self,
        node: Ptr<CheckedNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_holey_float64(
        &self,
        node: Ptr<CheckedSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_uint8_clamped(
        &self,
        node: Ptr<Uint32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_instance_type(
        &self,
        node: Ptr<CheckInstanceType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_slice(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_float64(
        &self,
        node: Ptr<CheckedSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_float64(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_constant(
        &self,
        node: Ptr<IntPtrConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract(
        &self,
        node: Ptr<Int32Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_uint32(
        &self,
        node: Ptr<CheckedIntPtrToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_internalized_string(
        &self,
        node: Ptr<CheckedInternalizedString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_negate_with_overflow(
        &self,
        node: Ptr<Int32NegateWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_uint32_to_int32(
        &self,
        node: Ptr<CheckedUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        &self,
        node: Ptr<StringLocaleCompareIntl>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_holey_fixed_double_array_element(
        &self,
        node: Ptr<LoadHoleyFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_construct_result(
        &self,
        node: Ptr<CheckConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        &self,
        node: Ptr<FunctionEntryStackCheck>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_sized_int32(
        &self,
        node: Ptr<CheckedSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_delete_property(
        &self,
        node: Ptr<DeleteProperty>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        &self,
        node: Ptr<Int32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_float64_to_holey_float64(
        &self,
        node: Ptr<ChangeFloat64ToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateFloat64AsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_runtime(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_string(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_typed_array_valid(
        &self,
        node: Ptr<CheckTypedArrayValid>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_turbofan_static_assert(
        &self,
        node: Ptr<TurbofanStaticAssert>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_float64_is_smi(
        &self,
        node: Ptr<CheckFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        &self,
        node: Ptr<UnsafeFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        &self,
        node: Ptr<CreateObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_not_hole_or_undefined(
        &self,
        node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_smi(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_uint8_clamped(
        &self,
        node: Ptr<Int32ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        &self,
        node: Ptr<CheckCacheIndicesNotCleared>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_equal(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_holey_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int32_to_uint32(
        &self,
        node: Ptr<CheckedInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        &self,
        node: Ptr<GetTemplateObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_uint32(
        &self,
        node: Ptr<UnsafeSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_number_to_int32(
        &self,
        node: Ptr<CheckedNumberToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        &self,
        node: Ptr<GenericMultiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_count_leading_zeros(
        &self,
        node: Ptr<TaggedCountLeadingZeros>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        &self,
        node: Ptr<GenericBitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        &self,
        node: Ptr<GenericShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        &self,
        node: Ptr<ArgumentsElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_to_boolean_true(
        &self,
        node: Ptr<BranchIfFloat64ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_int_ptr(
        &self,
        node: Ptr<CheckedSmiTagIntPtr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        &self,
        node: Ptr<SetPrototypeHas>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_float64(
        &self,
        node: Ptr<UnsafeSmiTagFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        &self,
        node: Ptr<LoadNamedFromSuperGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_gap_move(&self, node: Ptr<GapMove>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_int_ptr_to_int32(
        &self,
        node: Ptr<CheckedIntPtrToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_not_undefined(
        &self,
        node: Ptr<CheckNotUndefined>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_to_boolean_true(
        &self,
        node: Ptr<BranchIfInt32ToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        &self,
        node: Ptr<FastCreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment(
        &self,
        node: Ptr<Int32Increment>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_type_of(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_as_safe_int_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_self(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        &self,
        node: Ptr<AllocateElementsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_with_spread(
        &self,
        node: Ptr<ConstructWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_int32(
        &self,
        node: Ptr<CheckedFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_typed_array_element(
        &self,
        node: Ptr<LoadDoubleTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_debug_break(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_uint32_to_int32(
        &self,
        node: Ptr<TruncateUint32ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_number_or_oddball_to_holey_float64(
        &self,
        node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_data_view_element(
        &self,
        node: Ptr<StoreInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_not_equal(
        &self,
        node: Ptr<TaggedNotEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_constant(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_overflown_bits(
        &self,
        node: Ptr<Int32MultiplyOverflownBits>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_data_pointer(
        &self,
        node: Ptr<LoadDataViewDataPointer>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_negate(
        &self,
        node: Ptr<Float64Negate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_abs(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round_to_float32(
        &self,
        node: Ptr<Float64RoundToFloat32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_float64_same_value(
        &self,
        node: Ptr<CheckFloat64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_uint32_data_view_element(
        &self,
        node: Ptr<LoadUint32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        &self,
        node: Ptr<Float64ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        &self,
        node: Ptr<HasInPrototypeChain>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_decrement_with_overflow(
        &self,
        node: Ptr<Int32DecrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        &self,
        node: Ptr<CallForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        &self,
        node: Ptr<ThrowSuperNotCalledIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_trusted_constant(
        &self,
        node: Ptr<TrustedConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checkpointed_jump(
        &self,
        node: Ptr<CheckpointedJump>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_increment_with_overflow(
        &self,
        node: Ptr<Int32IncrementWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int_constant_typed_array_element(
        &self,
        node: Ptr<StoreIntConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_logical_not(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        &self,
        node: Ptr<ToNumberOrNumeric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot_no_cells(
        &self,
        node: Ptr<LoadContextSlotNoCells>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_oddball(
        &self,
        node: Ptr<CheckStringOrOddball>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        &self,
        node: Ptr<VirtualObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_float64_compare(
        &self,
        node: Ptr<BranchIfFloat64Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_name(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        &self,
        node: Ptr<BigIntCompare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_constant_typed_array_element(
        &self,
        node: Ptr<StoreDoubleConstantTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_holey_float64_is_smi(
        &self,
        node: Ptr<CheckHoleyFloat64IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        &self,
        node: Ptr<CreateArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_process_wasm_argument(
        &self,
        node: Ptr<ProcessWasmArgument>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_constant(
        &self,
        node: Ptr<HoleyFloat64Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int32_bitwise_and_non_zero(
        &self,
        node: Ptr<BranchIfInt32BitwiseAndNonZero>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_double_data_view_element(
        &self,
        node: Ptr<LoadDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_string_or_string_wrapper(
        &self,
        node: Ptr<CheckStringOrStringWrapper>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_data_view_byte_length(
        &self,
        node: Ptr<LoadDataViewByteLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        &self,
        node: Ptr<Float64Divide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        &self,
        node: Ptr<Float64Ieee754Binary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_detectable_callable(
        &self,
        node: Ptr<CheckDetectableCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_range_float64(
        &self,
        node: Ptr<AssertRangeFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        &self,
        node: Ptr<GenericSubtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_uint8_clamped(
        &self,
        node: Ptr<Float64ToUint8Clamped>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_holey_float64(
        &self,
        node: Ptr<UnsafeSmiTagHoleyFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        &self,
        node: Ptr<StringIndexOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        &self,
        node: Ptr<TestInstanceOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_tag_uint32(
        &self,
        node: Ptr<CheckedSmiTagUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_untag(
        &self,
        node: Ptr<CheckedSmiUntag>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        &self,
        node: Ptr<ThrowIfNotSuperConstructor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        &self,
        node: Ptr<CreateShallowObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_int_ptr_to_boolean_true(
        &self,
        node: Ptr<BranchIfIntPtrToBooleanTrue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        &self,
        node: Ptr<GenericModulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        &self,
        node: Ptr<InlinedAllocation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_modulus(
        &self,
        node: Ptr<Float64Modulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_round(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_max(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_equal(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        &self,
        node: Ptr<Float64Exponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_smi_tag_int32(
        &self,
        node: Ptr<UnsafeSmiTagInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_same_value(
        &self,
        node: Ptr<Float64SameValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_boolean(
        &self,
        node: Ptr<Int32ToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_restore_register(
        &self,
        node: Ptr<GeneratorRestoreRegister>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32_context_cell(
        &self,
        node: Ptr<StoreInt32ContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        &self,
        node: Ptr<NumberToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_js_data_view_bounds(
        &self,
        node: Ptr<CheckJSDataViewBounds>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_double_data_view_element(
        &self,
        node: Ptr<StoreDoubleDataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_float64_to_uint32(
        &self,
        node: Ptr<CheckedFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_int32_data_view_element(
        &self,
        node: Ptr<LoadInt32DataViewElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_smi_sized_int32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply(
        &self,
        node: Ptr<Int32Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        &self,
        node: Ptr<MapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_identity(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_checked_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateCheckedNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_constant(
        &self,
        node: Ptr<Int32Constant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        &self,
        node: Ptr<CheckMaglevType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        &self,
        node: Ptr<GenericExponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_compare(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_divide(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_continuation_preserved_embedder_data(
        &self,
        node: Ptr<GetContinuationPreservedEmbedderData>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_hole(
        &self,
        node: Ptr<StoreFixedDoubleArrayHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_float64(
        &self,
        node: Ptr<CheckedHoleyFloat64ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        &self,
        node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_undefined_or_null(
        &self,
        node: Ptr<BranchIfUndefinedOrNull>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_int32_is_smi(
        &self,
        node: Ptr<CheckInt32IsSmi>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        &self,
        node: Ptr<CheckedObjectToIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_boolean(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_smi_increment(
        &self,
        node: Ptr<CheckedSmiIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_new_cons_string(
        &self,
        node: Ptr<NewConsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_unsafe_number_or_oddball_to_int32(
        &self,
        node: Ptr<TruncateUnsafeNumberOrOddballToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_return(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_root_constant(
        &self,
        node: Ptr<BranchIfRootConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(
        &self,
        node: Ptr<FulfillPromise>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_number(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_global(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_js_receiver(
        &self,
        node: Ptr<BranchIfJSReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int32_to_float64(
        &self,
        node: Ptr<ChangeInt32ToFloat64>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get_int32_key(
        &self,
        node: Ptr<MapPrototypeGetInt32Key>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        &self,
        node: Ptr<GenericNegate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        &self,
        node: Ptr<SetNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_int32_to_uint32(
        &self,
        node: Ptr<UnsafeInt32ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        &self,
        node: Ptr<GenericDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_to_string(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        &self,
        node: Ptr<ReduceInterruptBudgetForReturn>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        &self,
        node: Ptr<StoreInArrayLiteralGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_length(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        &self,
        node: Ptr<ThrowIfNotCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_signed_int_typed_array_element(
        &self,
        node: Ptr<LoadSignedIntTypedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        &self,
        node: Ptr<CreateRegExpLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_boolean(
        &self,
        node: Ptr<IntPtrToBoolean>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_pending_message(
        &self,
        node: Ptr<SetPendingMessage>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        &self,
        node: Ptr<TransitionAndStoreArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_min(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_typed_array_length(
        &self,
        node: Ptr<LoadTypedArrayLength>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_tagged_index_constant(
        &self,
        node: Ptr<TaggedIndexConstant>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_not(
        &self,
        node: Ptr<Int32BitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_uint32_compare(
        &self,
        node: Ptr<BranchIfUint32Compare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_holey_float64_to_uint32(
        &self,
        node: Ptr<CheckedHoleyFloat64ToUint32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.set_value_location_constraints();
        ProcessResult::Continue
    }
}

rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Compare>: process(&self, node: Ptr<Float64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericAdd>: process(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_add);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckMapsWithAlreadyLoadedMap>: process(&self, node: Ptr<CheckMapsWithAlreadyLoadedMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_already_loaded_map);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeSmiTagIntPtr>: process(&self, node: Ptr<UnsafeSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int_ptr);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32DivideWithOverflow>: process(&self, node: Ptr<Int32DivideWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessTestInstanceOf<BigIntBinaryOperation>: process(&self, node: Ptr<BigIntBinaryOperation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_binary_operation);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<SetContinuationPreservedEmbedderData>: process(&self, node: Ptr<SetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_continuation_preserved_embedder_data);
rt::forward!(ValueLocationConstraintProcessor as ProcessStringEqual<GetIterator>: process(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_iterator);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericLessThanOrEqual>: process(&self, node: Ptr<GenericLessThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than_or_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfFloat64IsHole>: process(&self, node: Ptr<BranchIfFloat64IsHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfToBooleanTrue>: process(&self, node: Ptr<BranchIfToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_to_boolean_true);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<AssertInt32>: process(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<AssumeMap>: process(&self, node: Ptr<AssumeMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_map);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<Uint32Constant>: process(&self, node: Ptr<Uint32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfInt32Compare>: process(&self, node: Ptr<BranchIfInt32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadUnsignedIntTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<Float64Ieee754Unary>: process(&self, node: Ptr<Float64Ieee754Unary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_unary);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<LoadGlobal>: process(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_global);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericStrictEqual>: process(&self, node: Ptr<GenericStrictEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_strict_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadUnsignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_unsigned_int_constant_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32AbsWithOverflow>: process(&self, node: Ptr<Int32AbsWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_abs_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedNumberOrOddballToUint8Clamped>: process(&self, node: Ptr<CheckedNumberOrOddballToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_uint8_clamped);
rt::forward!(ValueLocationConstraintProcessor as ProcessCallKnownJsFunction<ConstructForwardVarargs>: process(&self, node: Ptr<ConstructForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_forward_varargs);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<TruncateHoleyFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_holey_float64_as_safe_int_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckJSReceiverOrNullOrUndefined>: process(&self, node: Ptr<CheckJSReceiverOrNullOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_receiver_or_null_or_undefined);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckSymbol>: process(&self, node: Ptr<CheckSymbol>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_symbol);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckNotHole>: process(&self, node: Ptr<CheckNotHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<TaggedEqual>: process(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfFloat64IsUndefinedOrHole>: process(&self, node: Ptr<BranchIfFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_is_undefined_or_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadContextSlot>: process(&self, node: Ptr<LoadContextSlot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<GeneratorStore>: process(&self, node: Ptr<GeneratorStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_store);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeIntPtrToFloat64>: process(&self, node: Ptr<ChangeIntPtrToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int_ptr_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckValueEqualsInt32>: process(&self, node: Ptr<CheckValueEqualsInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value_equals_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiTagInt32>: process(&self, node: Ptr<CheckedSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCallKnownJsFunction<CallKnownJSFunction>: process(&self, node: Ptr<CallKnownJSFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_js_function);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<CheckDerivedConstructResult>: process(&self, node: Ptr<CheckDerivedConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_derived_construct_result);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<ConstantGapMove>: process(&self, node: Ptr<ConstantGapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_constant_gap_move);
rt::forward!(ValueLocationConstraintProcessor as ProcessThrowSuperAlreadyCalledIfNotTdzHole<ThrowReferenceErrorIfTdzHole>: process(&self, node: Ptr<ThrowReferenceErrorIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_reference_error_if_tdz_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<UnsafeSmiUntag>: process(&self, node: Ptr<UnsafeSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_untag);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadInt32>: process(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeUint32ToHoleyFloat64>: process(&self, node: Ptr<ChangeUint32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_uint32_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessHandleNoHeapWritesInterrupt<HandleNoHeapWritesInterrupt>: process(&self, node: Ptr<HandleNoHeapWritesInterrupt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_handle_no_heap_writes_interrupt);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeNumberToFloat64>: process(&self, node: Ptr<UnsafeNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadDoubleConstantTypedArrayElement>: process(&self, node: Ptr<LoadDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_constant_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreIntTypedArrayElement>: process(&self, node: Ptr<StoreIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<Trap>: process(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trap);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckHeapObject<CheckSmi>: process(&self, node: Ptr<CheckSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<CreateClosure>: process(&self, node: Ptr<CreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_closure);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<ObjectIsArray>: process(&self, node: Ptr<ObjectIsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_object_is_array);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<AllocationBlock>: process(&self, node: Ptr<AllocationBlock>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocation_block);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_smi_sized_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<ToObject>: process(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_object);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Sqrt>: process(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_sqrt);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckHeapObject<Deopt>: process(&self, node: Ptr<Deopt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_deopt);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckHeapObject<CheckDynamicValue>: process(&self, node: Ptr<CheckDynamicValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_dynamic_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<ForInNext>: process(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_next);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericGreaterThanOrEqual>: process(&self, node: Ptr<GenericGreaterThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than_or_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckHeapObject<CheckHeapObject>: process(&self, node: Ptr<CheckHeapObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_heap_object);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<CreateFunctionContext>: process(&self, node: Ptr<CreateFunctionContext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_function_context);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64ToSilencedFloat64>: process(&self, node: Ptr<Float64ToSilencedFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_silenced_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<RootConstant>: process(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_root_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<DeadValue>: process(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32AddWithOverflow>: process(&self, node: Ptr<Int32AddWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Add>: process(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_add);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFixedHoleyDoubleArrayElement>: process(&self, node: Ptr<StoreFixedHoleyDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_holey_double_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<CreateFastArrayElements>: process(&self, node: Ptr<CreateFastArrayElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_fast_array_elements);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<BigIntNegate>: process(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_negate);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<BuiltinStringPrototypeCharCodeOrCodePointAt>: process(&self, node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreInt32>: process(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfUndetectable>: process(&self, node: Ptr<BranchIfUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undetectable);
rt::forward!(ValueLocationConstraintProcessor as ProcessConstruct<CallWithSpread>: process(&self, node: Ptr<CallWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_spread);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GetKeyedGeneric>: process(&self, node: Ptr<GetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_keyed_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckUint32IsSmi>: process(&self, node: Ptr<CheckUint32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_uint32_is_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericShiftRightLogical>: process(&self, node: Ptr<GenericShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right_logical);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Add>: process(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_add);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadEnumCacheLength>: process(&self, node: Ptr<LoadEnumCacheLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_enum_cache_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32MultiplyWithOverflow>: process(&self, node: Ptr<Int32MultiplyWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<StringSubstring>: process(&self, node: Ptr<StringSubstring>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_substring);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckTypedArrayBounds>: process(&self, node: Ptr<CheckTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_bounds);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32BitwiseAnd>: process(&self, node: Ptr<Int32BitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_and);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<LoadNamedGeneric>: process(&self, node: Ptr<LoadNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64ToBoolean>: process(&self, node: Ptr<Float64ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_boolean);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Subtract>: process(&self, node: Ptr<Float64Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_subtract);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UpdateJSArrayLength>: process(&self, node: Ptr<UpdateJSArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_update_js_array_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ConvertReceiver>: process(&self, node: Ptr<ConvertReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_receiver);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedHoleyFloat64ToInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Decrement>: process(&self, node: Ptr<Int32Decrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadSignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_constant_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<HoleyFloat64ToTagged>: process(&self, node: Ptr<HoleyFloat64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_to_tagged);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeInt32ToHoleyFloat64>: process(&self, node: Ptr<ChangeInt32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int32_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericShiftRight>: process(&self, node: Ptr<GenericShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckString>: process(&self, node: Ptr<CheckString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<StringConcat>: process(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_concat);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreDoubleTypedArrayElement>: process(&self, node: Ptr<StoreDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericLessThan>: process(&self, node: Ptr<GenericLessThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TruncateFloat64ToInt32>: process(&self, node: Ptr<TruncateFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericBitwiseOr>: process(&self, node: Ptr<GenericBitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_or);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ConvertHoleToUndefined>: process(&self, node: Ptr<ConvertHoleToUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_hole_to_undefined);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<BuiltinStringFromCharCode>: process(&self, node: Ptr<BuiltinStringFromCharCode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_from_char_code);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<MajorGCForCompilerTesting>: process(&self, node: Ptr<MajorGCForCompilerTesting>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_major_gc_for_compiler_testing);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiDecrement>: process(&self, node: Ptr<CheckedSmiDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_decrement);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<Switch>: process(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_switch);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<SetKeyedGeneric>: process(&self, node: Ptr<SetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_keyed_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<GetSecondReturnedValue>: process(&self, node: Ptr<GetSecondReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_second_returned_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<RegisterInput>: process(&self, node: Ptr<RegisterInput>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_register_input);
rt::forward!(ValueLocationConstraintProcessor as ProcessCreateObjectLiteral<CreateShallowArrayLiteral>: process(&self, node: Ptr<CreateShallowArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_array_literal);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericGreaterThan>: process(&self, node: Ptr<GenericGreaterThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<RestLength>: process(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_rest_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<ConsStringMap>: process(&self, node: Ptr<ConsStringMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_cons_string_map);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<Float64Constant>: process(&self, node: Ptr<Float64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<DefineKeyedOwnGeneric>: process(&self, node: Ptr<DefineKeyedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_keyed_own_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<Retain>: process(&self, node: Ptr<Retain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_retain);
rt::forward!(ValueLocationConstraintProcessor as ProcessConstruct<Construct>: process(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckMaps>: process(&self, node: Ptr<CheckMaps>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<ArgumentsLength>: process(&self, node: Ptr<ArgumentsLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessCall_2<CallKnownBuiltin>: process(&self, node: Ptr<CallKnownBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_builtin);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TestUndetectable>: process(&self, node: Ptr<TestUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_undetectable);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32ModulusWithOverflow>: process(&self, node: Ptr<Int32ModulusWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_modulus_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64CountLeadingZeros>: process(&self, node: Ptr<Float64CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_count_leading_zeros);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericBitwiseAnd>: process(&self, node: Ptr<GenericBitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_and);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedNumberToFloat64>: process(&self, node: Ptr<CheckedNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnwrapStringWrapper>: process(&self, node: Ptr<UnwrapStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unwrap_string_wrapper);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<AssertRangeInt32>: process(&self, node: Ptr<AssertRangeInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckInt32Condition>: process(&self, node: Ptr<CheckInt32Condition>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_condition);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64ToTagged>: process(&self, node: Ptr<Float64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_tagged);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeFloat64ToHoleyFloat64>: process(&self, node: Ptr<UnsafeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_float64_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericDivide>: process(&self, node: Ptr<GenericDivide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_divide);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<IntPtrToNumber>: process(&self, node: Ptr<IntPtrToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_number);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<TruncateCheckedNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateCheckedNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_as_safe_int_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<InitialValue>: process(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_initial_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<StringAt>: process(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_at);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreMap>: process(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_map);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeUint32ToFloat64>: process(&self, node: Ptr<ChangeUint32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_uint32_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfTypedArrayBounds>: process(&self, node: Ptr<BranchIfTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_typed_array_bounds);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32CountLeadingZeros>: process(&self, node: Ptr<Int32CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_count_leading_zeros);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Uint32ToNumber>: process(&self, node: Ptr<Uint32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_number);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32BitwiseOr>: process(&self, node: Ptr<Int32BitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_or);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckIntPtrIsSmi>: process(&self, node: Ptr<CheckIntPtrIsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int_ptr_is_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessConstruct<CallKnownApiFunction>: process(&self, node: Ptr<CallKnownApiFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_api_function);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<HoleyFloat64IsUndefinedOrHole>: process(&self, node: Ptr<HoleyFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_is_undefined_or_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericIncrement>: process(&self, node: Ptr<GenericIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_increment);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<AssertPeeled>: process(&self, node: Ptr<AssertPeeled>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_peeled);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedNumberOrOddballToHoleyFloat64<CheckedNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<HeapConstant>: process(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_heap_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<Int32ToString>: process(&self, node: Ptr<Int32ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFloat64ContextCell>: process(&self, node: Ptr<StoreFloat64ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64_context_cell);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<DefineNamedOwnGeneric>: process(&self, node: Ptr<DefineNamedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_named_own_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericBitwiseNot>: process(&self, node: Ptr<GenericBitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_not);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<LoadDictionaryField>: process(&self, node: Ptr<LoadDictionaryField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_dictionary_field);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<Abort>: process(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_abort);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<WeakMapPrototypeGet>: process(&self, node: Ptr<WeakMapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_weak_map_prototype_get);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedNumberOrOddballToHoleyFloat64<CheckedNumberOrOddballToFloat64>: process(&self, node: Ptr<CheckedNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_or_oddball_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiTagHoleyFloat64>: process(&self, node: Ptr<CheckedSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Uint32ToUint8Clamped>: process(&self, node: Ptr<Uint32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_uint8_clamped);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckInstanceType>: process(&self, node: Ptr<CheckInstanceType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_instance_type);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<StringSlice>: process(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_slice);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiTagFloat64>: process(&self, node: Ptr<CheckedSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ShiftLeft>: process(&self, node: Ptr<Int32ShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_left);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeHoleyFloat64ToFloat64>: process(&self, node: Ptr<UnsafeHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_holey_float64_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<IntPtrConstant>: process(&self, node: Ptr<IntPtrConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Subtract>: process(&self, node: Ptr<Int32Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract);
rt::forward!(ValueLocationConstraintProcessor as ProcessCall_2<Call>: process(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<UnsafeNumberOrOddballToFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedIntPtrToUint32>: process(&self, node: Ptr<CheckedIntPtrToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedInternalizedString>: process(&self, node: Ptr<CheckedInternalizedString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_internalized_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckHeapObject<CheckValue>: process(&self, node: Ptr<CheckValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32NegateWithOverflow>: process(&self, node: Ptr<Int32NegateWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_negate_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedUint32ToInt32>: process(&self, node: Ptr<CheckedUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_uint32_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<StringLocaleCompareIntl>: process(&self, node: Ptr<StringLocaleCompareIntl>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_locale_compare_intl);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadHoleyFixedDoubleArrayElement>: process(&self, node: Ptr<LoadHoleyFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_holey_fixed_double_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_double_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<CheckConstructResult>: process(&self, node: Ptr<CheckConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_construct_result);
rt::forward!(ValueLocationConstraintProcessor as ProcessHandleNoHeapWritesInterrupt<FunctionEntryStackCheck>: process(&self, node: Ptr<FunctionEntryStackCheck>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_function_entry_stack_check);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiSizedInt32>: process(&self, node: Ptr<CheckedSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_sized_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStringEqual<DeleteProperty>: process(&self, node: Ptr<DeleteProperty>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_delete_property);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32BitwiseXor>: process(&self, node: Ptr<Int32BitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_xor);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ToNumber>: process(&self, node: Ptr<Int32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_number);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ShiftRight>: process(&self, node: Ptr<Int32ShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeFloat64ToHoleyFloat64>: process(&self, node: Ptr<ChangeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_float64_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<TruncateFloat64AsSafeIntToInt32>: process(&self, node: Ptr<TruncateFloat64AsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_float64_as_safe_int_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCallKnownJsFunction<CallRuntime>: process(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_runtime);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<ToString>: process(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckTypedArrayValid>: process(&self, node: Ptr<CheckTypedArrayValid>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_typed_array_valid);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<TurbofanStaticAssert>: process(&self, node: Ptr<TurbofanStaticAssert>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_turbofan_static_assert);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckFloat64IsSmi>: process(&self, node: Ptr<CheckFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_float64_is_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Float64SpeculateSafeAdd>: process(&self, node: Ptr<Float64SpeculateSafeAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_speculate_safe_add);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeFloat64ToInt32>: process(&self, node: Ptr<UnsafeFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ToBooleanLogicalNot>: process(&self, node: Ptr<ToBooleanLogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean_logical_not);
rt::forward!(ValueLocationConstraintProcessor as ProcessCreateObjectLiteral<CreateObjectLiteral>: process(&self, node: Ptr<CreateObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_object_literal);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckHoleyFloat64NotHoleOrUndefined>: process(&self, node: Ptr<CheckHoleyFloat64NotHoleOrUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_holey_float64_not_hole_or_undefined);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<BranchIfSmi>: process(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ToUint8Clamped>: process(&self, node: Ptr<Int32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_uint8_clamped);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckCacheIndicesNotCleared>: process(&self, node: Ptr<CheckCacheIndicesNotCleared>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_cache_indices_not_cleared);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericEqual>: process(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfHoleyFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_holey_float64_to_boolean_true);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedInt32ToUint32>: process(&self, node: Ptr<CheckedInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int32_to_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GetTemplateObject>: process(&self, node: Ptr<GetTemplateObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_template_object);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeSmiTagUint32>: process(&self, node: Ptr<UnsafeSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedNumberToInt32>: process(&self, node: Ptr<CheckedNumberToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_number_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericMultiply>: process(&self, node: Ptr<GenericMultiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_multiply);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TaggedCountLeadingZeros>: process(&self, node: Ptr<TaggedCountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_count_leading_zeros);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericBitwiseXor>: process(&self, node: Ptr<GenericBitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_xor);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericShiftLeft>: process(&self, node: Ptr<GenericShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_left);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<ArgumentsElements>: process(&self, node: Ptr<ArgumentsElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_elements);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_to_boolean_true);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiTagIntPtr>: process(&self, node: Ptr<CheckedSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_int_ptr);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<SetPrototypeHas>: process(&self, node: Ptr<SetPrototypeHas>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_prototype_has);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeSmiTagFloat64>: process(&self, node: Ptr<UnsafeSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<LoadNamedFromSuperGeneric>: process(&self, node: Ptr<LoadNamedFromSuperGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_from_super_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TransitionElementsKind>: process(&self, node: Ptr<TransitionElementsKind>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_elements_kind);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<EnsureWritableFastElements>: process(&self, node: Ptr<EnsureWritableFastElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_ensure_writable_fast_elements);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<GapMove>: process(&self, node: Ptr<GapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_gap_move);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedIntPtrToInt32>: process(&self, node: Ptr<CheckedIntPtrToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_int_ptr_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckNotUndefined>: process(&self, node: Ptr<CheckNotUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_not_undefined);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfInt32ToBooleanTrue>: process(&self, node: Ptr<BranchIfInt32ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_to_boolean_true);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<FastCreateClosure>: process(&self, node: Ptr<FastCreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fast_create_closure);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Increment>: process(&self, node: Ptr<Int32Increment>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<TestTypeOf>: process(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_type_of);
rt::forward!(ValueLocationConstraintProcessor as ProcessJumpLoop_3<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump_loop);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<TruncateUnsafeNumberAsSafeIntToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberAsSafeIntToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_as_safe_int_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCallKnownJsFunction<CallSelf>: process(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_self);
rt::forward!(ValueLocationConstraintProcessor as ProcessConstruct<ConstructWithSpread>: process(&self, node: Ptr<ConstructWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_with_spread);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32SubtractWithOverflow>: process(&self, node: Ptr<Int32SubtractWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_subtract_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedFloat64ToInt32>: process(&self, node: Ptr<CheckedFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadDoubleTypedArrayElement>: process(&self, node: Ptr<LoadDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<DebugBreak>: process(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_debug_break);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TruncateHoleyFloat64ToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_holey_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<TruncateUint32ToInt32>: process(&self, node: Ptr<TruncateUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_uint32_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<UnsafeNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_number_or_oddball_to_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreInt32DataViewElement>: process(&self, node: Ptr<StoreInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_data_view_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<TaggedNotEqual>: process(&self, node: Ptr<TaggedNotEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_not_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<SmiConstant>: process(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32MultiplyOverflownBits>: process(&self, node: Ptr<Int32MultiplyOverflownBits>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply_overflown_bits);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ForInPrepare>: process(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_prepare);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadDataViewDataPointer>: process(&self, node: Ptr<LoadDataViewDataPointer>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_data_pointer);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Negate>: process(&self, node: Ptr<Float64Negate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_negate);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Abs>: process(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_abs);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64RoundToFloat32>: process(&self, node: Ptr<Float64RoundToFloat32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round_to_float32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckFloat64SameValue>: process(&self, node: Ptr<CheckFloat64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_float64_same_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadUint32DataViewElement>: process(&self, node: Ptr<LoadUint32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_uint32_data_view_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<Float64ToString>: process(&self, node: Ptr<Float64ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<HasInPrototypeChain>: process(&self, node: Ptr<HasInPrototypeChain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_has_in_prototype_chain);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32DecrementWithOverflow>: process(&self, node: Ptr<Int32DecrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_decrement_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessCallKnownJsFunction<CallForwardVarargs>: process(&self, node: Ptr<CallForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_forward_varargs);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessThrowSuperAlreadyCalledIfNotTdzHole<ThrowSuperNotCalledIfTdzHole>: process(&self, node: Ptr<ThrowSuperNotCalledIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_not_called_if_tdz_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<TrustedConstant>: process(&self, node: Ptr<TrustedConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_trusted_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessJumpLoop_3<CheckpointedJump>: process(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checkpointed_jump);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<Int32IncrementWithOverflow>: process(&self, node: Ptr<Int32IncrementWithOverflow>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_increment_with_overflow);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Multiply>: process(&self, node: Ptr<Float64Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_multiply);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreIntConstantTypedArrayElement>: process(&self, node: Ptr<StoreIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int_constant_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LogicalNot>: process(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_logical_not);
rt::forward!(ValueLocationConstraintProcessor as ProcessStringEqual<ToNumberOrNumeric>: process(&self, node: Ptr<ToNumberOrNumeric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_number_or_numeric);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadContextSlotNoCells>: process(&self, node: Ptr<LoadContextSlotNoCells>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot_no_cells);
rt::forward!(ValueLocationConstraintProcessor as ProcessJumpLoop_3<Jump>: process(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeHoleyFloat64ToInt32>: process(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_holey_float64_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckStringOrOddball>: process(&self, node: Ptr<CheckStringOrOddball>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_oddball);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfFloat64Compare>: process(&self, node: Ptr<BranchIfFloat64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_float64_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<ToName>: process(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_name);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<BigIntCompare>: process(&self, node: Ptr<BigIntCompare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreDoubleConstantTypedArrayElement>: process(&self, node: Ptr<StoreDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_constant_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckHoleyFloat64IsSmi>: process(&self, node: Ptr<CheckHoleyFloat64IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_holey_float64_is_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessCreateObjectLiteral<CreateArrayLiteral>: process(&self, node: Ptr<CreateArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_array_literal);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<ProcessWasmArgument>: process(&self, node: Ptr<ProcessWasmArgument>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_process_wasm_argument);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<HoleyFloat64Constant>: process(&self, node: Ptr<HoleyFloat64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfInt32BitwiseAndNonZero>: process(&self, node: Ptr<BranchIfInt32BitwiseAndNonZero>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int32_bitwise_and_non_zero);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadDoubleDataViewElement>: process(&self, node: Ptr<LoadDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_double_data_view_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckStringOrStringWrapper>: process(&self, node: Ptr<CheckStringOrStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_string_or_string_wrapper);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadDataViewByteLength>: process(&self, node: Ptr<LoadDataViewByteLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_data_view_byte_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<AssertEscapeAnalysisElided>: process(&self, node: Ptr<AssertEscapeAnalysisElided>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_escape_analysis_elided);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Divide>: process(&self, node: Ptr<Float64Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_divide);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<Float64Ieee754Binary>: process(&self, node: Ptr<Float64Ieee754Binary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_binary);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckDetectableCallable>: process(&self, node: Ptr<CheckDetectableCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_detectable_callable);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<AssertRangeFloat64>: process(&self, node: Ptr<AssertRangeFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_range_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericSubtract>: process(&self, node: Ptr<GenericSubtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_subtract);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64ToUint8Clamped>: process(&self, node: Ptr<Float64ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_uint8_clamped);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeSmiTagHoleyFloat64>: process(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_holey_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<StringIndexOf>: process(&self, node: Ptr<StringIndexOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_index_of);
rt::forward!(ValueLocationConstraintProcessor as ProcessTestInstanceOf<TestInstanceOf>: process(&self, node: Ptr<TestInstanceOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_instance_of);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiTagUint32>: process(&self, node: Ptr<CheckedSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_tag_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessThrowSuperAlreadyCalledIfNotTdzHole<ThrowIfNotSuperConstructor>: process(&self, node: Ptr<ThrowIfNotSuperConstructor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_super_constructor);
rt::forward!(ValueLocationConstraintProcessor as ProcessCreateObjectLiteral<CreateShallowObjectLiteral>: process(&self, node: Ptr<CreateShallowObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_object_literal);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfIntPtrToBooleanTrue>: process(&self, node: Ptr<BranchIfIntPtrToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_int_ptr_to_boolean_true);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericModulus>: process(&self, node: Ptr<GenericModulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_modulus);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<InlinedAllocation>: process(&self, node: Ptr<InlinedAllocation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_inlined_allocation);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Modulus>: process(&self, node: Ptr<Float64Modulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_modulus);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<Float64Round>: process(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_round);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Max>: process(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_max);
rt::forward!(ValueLocationConstraintProcessor as ProcessStringEqual<StringEqual>: process(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Exponentiate>: process(&self, node: Ptr<Float64Exponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_exponentiate);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeSmiTagInt32>: process(&self, node: Ptr<UnsafeSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_smi_tag_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64SameValue>: process(&self, node: Ptr<Float64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_same_value);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ToBoolean>: process(&self, node: Ptr<Int32ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_boolean);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<GeneratorRestoreRegister>: process(&self, node: Ptr<GeneratorRestoreRegister>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_restore_register);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreInt32ContextCell>: process(&self, node: Ptr<StoreInt32ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32_context_cell);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<NumberToString>: process(&self, node: Ptr<NumberToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_number_to_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckJSDataViewBounds>: process(&self, node: Ptr<CheckJSDataViewBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_js_data_view_bounds);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreDoubleDataViewElement>: process(&self, node: Ptr<StoreDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_double_data_view_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedFloat64ToUint32>: process(&self, node: Ptr<CheckedFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_float64_to_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<LoadInt32DataViewElement>: process(&self, node: Ptr<LoadInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_int32_data_view_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedHoleyFloat64ToSmiSizedInt32>: process(&self, node: Ptr<CheckedHoleyFloat64ToSmiSizedInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_smi_sized_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Multiply>: process(&self, node: Ptr<Int32Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_multiply);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<MapPrototypeGet>: process(&self, node: Ptr<MapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<Identity>: process(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_identity);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedNumberOrOddballToHoleyFloat64<TruncateCheckedNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateCheckedNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_checked_number_or_oddball_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessAllocationBlock<Int32Constant>: process(&self, node: Ptr<Int32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<CheckMaglevType>: process(&self, node: Ptr<CheckMaglevType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maglev_type);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericExponentiate>: process(&self, node: Ptr<GenericExponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_exponentiate);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Compare>: process(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32Divide>: process(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_divide);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<GetContinuationPreservedEmbedderData>: process(&self, node: Ptr<GetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_continuation_preserved_embedder_data);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFixedDoubleArrayHole>: process(&self, node: Ptr<StoreFixedDoubleArrayHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedHoleyFloat64ToFloat64>: process(&self, node: Ptr<CheckedHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessThrowSuperAlreadyCalledIfNotTdzHole<ThrowSuperAlreadyCalledIfNotTdzHole>: process(&self, node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_already_called_if_not_tdz_hole);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<BranchIfUndefinedOrNull>: process(&self, node: Ptr<BranchIfUndefinedOrNull>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_undefined_or_null);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckInt32IsSmi>: process(&self, node: Ptr<CheckInt32IsSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_int32_is_smi);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ToBoolean>: process(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_boolean);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedSmiIncrement>: process(&self, node: Ptr<CheckedSmiIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_smi_increment);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_reference_equal);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<NewConsString>: process(&self, node: Ptr<NewConsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_new_cons_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<TruncateUnsafeNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_truncate_unsafe_number_or_oddball_to_int32);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<Return>: process(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_return);
rt::forward!(ValueLocationConstraintProcessor as ProcessBranchIfRootConstant<BranchIfRootConstant>: process(&self, node: Ptr<BranchIfRootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_root_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<FulfillPromise>: process(&self, node: Ptr<FulfillPromise>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fulfill_promise);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckNotHole<CheckNumber>: process(&self, node: Ptr<CheckNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_number);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<StoreGlobal>: process(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_global);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfJSReceiver>: process(&self, node: Ptr<BranchIfJSReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_js_receiver);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<ChangeInt32ToFloat64>: process(&self, node: Ptr<ChangeInt32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_change_int32_to_float64);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<MapPrototypeGetInt32Key>: process(&self, node: Ptr<MapPrototypeGetInt32Key>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get_int32_key);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericNegate>: process(&self, node: Ptr<GenericNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_negate);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<SetNamedGeneric>: process(&self, node: Ptr<SetNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_named_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<UnsafeInt32ToUint32>: process(&self, node: Ptr<UnsafeInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_unsafe_int32_to_uint32);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32ShiftRightLogical>: process(&self, node: Ptr<Int32ShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_shift_right_logical);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<GenericDecrement>: process(&self, node: Ptr<GenericDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_decrement);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<SmiToString>: process(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_to_string);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<ReduceInterruptBudgetForReturn>: process(&self, node: Ptr<ReduceInterruptBudgetForReturn>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_return);
rt::forward!(ValueLocationConstraintProcessor as ProcessGenericModulus<StoreInArrayLiteralGeneric>: process(&self, node: Ptr<StoreInArrayLiteralGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_in_array_literal_generic);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<StringLength>: process(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessThrowSuperAlreadyCalledIfNotTdzHole<ThrowIfNotCallable>: process(&self, node: Ptr<ThrowIfNotCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_callable);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadSignedIntTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_signed_int_typed_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessCreateObjectLiteral<CreateRegExpLiteral>: process(&self, node: Ptr<CreateRegExpLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_regexp_literal);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<IntPtrToBoolean>: process(&self, node: Ptr<IntPtrToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_boolean);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<SetPendingMessage>: process(&self, node: Ptr<SetPendingMessage>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_pending_message);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<TransitionAndStoreArrayElement>: process(&self, node: Ptr<TransitionAndStoreArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_and_store_array_element);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Float64Min>: process(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_min);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Ieee754Binary<LoadTypedArrayLength>: process(&self, node: Ptr<LoadTypedArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_typed_array_length);
rt::forward!(ValueLocationConstraintProcessor as ProcessFloat64Constant<TaggedIndexConstant>: process(&self, node: Ptr<TaggedIndexConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_tagged_index_constant);
rt::forward!(ValueLocationConstraintProcessor as ProcessUnsafeSmiTagIntPtr<Int32BitwiseNot>: process(&self, node: Ptr<Int32BitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_bitwise_not);
rt::forward!(ValueLocationConstraintProcessor as ProcessStoreFloat64ContextCell<BranchIfUint32Compare>: process(&self, node: Ptr<BranchIfUint32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_uint32_compare);
rt::forward!(ValueLocationConstraintProcessor as ProcessCheckedInt32ToUint32<CheckedHoleyFloat64ToUint32>: process(&self, node: Ptr<CheckedHoleyFloat64ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_checked_holey_float64_to_uint32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressedUseMarkingProcessor {
    pub _empty: u8,
}

impl DecompressedUseMarkingProcessor {
    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, const N: usize, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>: MarkTaggedInputsAsDecompressing<T>,
    {
        <FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT> as MarkTaggedInputsAsDecompressing<T>>::mark_tagged_inputs_as_decompressing(&node.cast::<FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>>());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, const N: usize, T: Copy, U: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, T, NodeT>: MarkTaggedInputsAsDecompressing<U>,
    {
        <FixedInputNodeTMixin<N, T, NodeT> as MarkTaggedInputsAsDecompressing<U>>::mark_tagged_inputs_as_decompressing(
            &node.cast::<FixedInputNodeTMixin<N, T, NodeT>>(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy, const N: usize>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.cast::<VarargsNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>>().mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, const N: usize>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.cast::<VarargsNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>>().mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_type(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_returned_value(
        &self,
        node: Ptr<ReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.mark_tagged_inputs_as_decompressing();
        ProcessResult::Continue
    }
}

pub trait MarkTaggedInputsAsDecompressing<T>: Sized {
    unsafe fn mark_tagged_inputs_as_decompressing(&self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxCallDepthProcessor {
    pub max_call_stack_args: i32,
    pub max_deopted_stack_size: i32,
    /// Optimize update_max_deopted_stack_size to not re-calculate if it sees the same
    /// compilation unit multiple times in a row.
    pub last_seen_unit: Ptr<MaglevCompilationUnit>,
}

impl MaxCallDepthProcessor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { max_call_stack_args: 0, max_deopted_stack_size: 0, last_seen_unit: Ptr::null() }
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        graph.set_max_call_stack_args(self.max_call_stack_args as u32);
        graph.set_max_deopted_stack_size(self.max_deopted_stack_size as u32);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_abort(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(
        &self,
        node: Ptr<AllocateElementsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.eager_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocation_block(
        &self,
        node: Ptr<AllocationBlock>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_arguments_elements(
        &self,
        node: Ptr<ArgumentsElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.update_max_deopted_stack_size(node.cast::<NodeBase>().eager_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_binary_operation(
        &self,
        node: Ptr<BigIntBinaryOperation>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_compare(
        &self,
        node: Ptr<BigIntCompare>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_bigint_negate(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_from_char_code(
        &self,
        node: Ptr<BuiltinStringFromCharCode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_builtin_string_prototype_char_code_or_code_point_at(
        &self,
        node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.eager_deopt_info_mut().cast());
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_builtin(&self, node: Ptr<CallBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_forward_varargs(
        &self,
        node: Ptr<CallForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_api_function(
        &self,
        node: Ptr<CallKnownApiFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_builtin(
        &self,
        node: Ptr<CallKnownBuiltin>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.eager_deopt_info_mut().cast());
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_known_js_function(
        &self,
        node: Ptr<CallKnownJSFunction>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_runtime(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_self(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_array_like(
        &self,
        node: Ptr<CallWithArrayLike>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_call_with_spread(
        &self,
        node: Ptr<CallWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_derived_construct_result(
        &self,
        node: Ptr<CheckDerivedConstructResult>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_homomorphic_map(
        &self,
        node: Ptr<CheckHomomorphicMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maglev_type(
        &self,
        node: Ptr<CheckMaglevType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_value_equals_string(
        &self,
        node: Ptr<CheckValueEqualsString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_checked_object_to_index(
        &self,
        node: Ptr<CheckedObjectToIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_forward_varargs(
        &self,
        node: Ptr<ConstructForwardVarargs>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_construct_with_spread(
        &self,
        node: Ptr<ConstructWithSpread>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_convert_receiver(
        &self,
        node: Ptr<ConvertReceiver>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_array_literal(
        &self,
        node: Ptr<CreateArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_closure(
        &self,
        node: Ptr<CreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_function_context(
        &self,
        node: Ptr<CreateFunctionContext>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_object_literal(
        &self,
        node: Ptr<CreateObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_regexp_literal(
        &self,
        node: Ptr<CreateRegExpLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_array_literal(
        &self,
        node: Ptr<CreateShallowArrayLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_create_shallow_object_literal(
        &self,
        node: Ptr<CreateShallowObjectLiteral>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_keyed_own_generic(
        &self,
        node: Ptr<DefineKeyedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_define_named_own_generic(
        &self,
        node: Ptr<DefineNamedOwnGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_delete_property(
        &self,
        node: Ptr<DeleteProperty>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_ensure_writable_fast_elements(
        &self,
        node: Ptr<EnsureWritableFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_extend_properties_backing_store(
        &self,
        node: Ptr<ExtendPropertiesBackingStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fast_create_closure(
        &self,
        node: Ptr<FastCreateClosure>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_exponentiate(
        &self,
        node: Ptr<Float64Exponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(
        &self,
        node: Ptr<Float64Ieee754Binary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_unary(
        &self,
        node: Ptr<Float64Ieee754Unary>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_string(
        &self,
        node: Ptr<Float64ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_to_tagged(
        &self,
        node: Ptr<Float64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_next(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_for_in_prepare(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fulfill_promise(
        &self,
        node: Ptr<FulfillPromise>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_function_entry_stack_check(
        &self,
        node: Ptr<FunctionEntryStackCheck>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generator_store(
        &self,
        node: Ptr<GeneratorStore>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_add(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_and(
        &self,
        node: Ptr<GenericBitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_not(
        &self,
        node: Ptr<GenericBitwiseNot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_or(
        &self,
        node: Ptr<GenericBitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_bitwise_xor(
        &self,
        node: Ptr<GenericBitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_decrement(
        &self,
        node: Ptr<GenericDecrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_divide(
        &self,
        node: Ptr<GenericDivide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_equal(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_exponentiate(
        &self,
        node: Ptr<GenericExponentiate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than(
        &self,
        node: Ptr<GenericGreaterThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_greater_than_or_equal(
        &self,
        node: Ptr<GenericGreaterThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_increment(
        &self,
        node: Ptr<GenericIncrement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than(
        &self,
        node: Ptr<GenericLessThan>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_less_than_or_equal(
        &self,
        node: Ptr<GenericLessThanOrEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_modulus(
        &self,
        node: Ptr<GenericModulus>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_multiply(
        &self,
        node: Ptr<GenericMultiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_negate(
        &self,
        node: Ptr<GenericNegate>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_left(
        &self,
        node: Ptr<GenericShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right(
        &self,
        node: Ptr<GenericShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_shift_right_logical(
        &self,
        node: Ptr<GenericShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_strict_equal(
        &self,
        node: Ptr<GenericStrictEqual>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_generic_subtract(
        &self,
        node: Ptr<GenericSubtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_iterator(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_keyed_generic(
        &self,
        node: Ptr<GetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_get_template_object(
        &self,
        node: Ptr<GetTemplateObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_handle_no_heap_writes_interrupt(
        &self,
        node: Ptr<HandleNoHeapWritesInterrupt>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_has_in_prototype_chain(
        &self,
        node: Ptr<HasInPrototypeChain>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_holey_float64_to_tagged(
        &self,
        node: Ptr<HoleyFloat64ToTagged>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_number(
        &self,
        node: Ptr<Int32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_to_string(
        &self,
        node: Ptr<Int32ToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int_ptr_to_number(
        &self,
        node: Ptr<IntPtrToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_context_slot(
        &self,
        node: Ptr<LoadContextSlot>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_dictionary_field(
        &self,
        node: Ptr<LoadDictionaryField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_global(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_from_super_generic(
        &self,
        node: Ptr<LoadNamedFromSuperGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_named_generic(
        &self,
        node: Ptr<LoadNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field_by_field_index(
        &self,
        node: Ptr<LoadTaggedFieldByFieldIndex>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_major_gc_for_compiler_testing(
        &self,
        node: Ptr<MajorGCForCompilerTesting>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_map_prototype_get(
        &self,
        node: Ptr<MapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.eager_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_migrate_map_if_needed(
        &self,
        node: Ptr<MigrateMapIfNeeded>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_number_to_string(
        &self,
        node: Ptr<NumberToString>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_object_is_array(
        &self,
        node: Ptr<ObjectIsArray>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_return(
        &self,
        node: Ptr<ReduceInterruptBudgetForReturn>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_returned_value(
        &self,
        node: Ptr<ReturnedValue>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_keyed_generic(
        &self,
        node: Ptr<SetKeyedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_named_generic(
        &self,
        node: Ptr<SetNamedGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_set_prototype_has(
        &self,
        node: Ptr<SetPrototypeHas>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_smi_to_string(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_context_slot_with_write_barrier(
        &self,
        node: Ptr<StoreContextSlotWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_global(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_in_array_literal_generic(
        &self,
        node: Ptr<StoreInArrayLiteralGeneric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_smi_context_cell(
        &self,
        node: Ptr<StoreSmiContextCell>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_trusted_pointer_field_with_write_barrier(
        &self,
        node: Ptr<StoreTrustedPointerFieldWithWriteBarrier>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_at(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_concat(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_equal(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_index_of(
        &self,
        node: Ptr<StringIndexOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_locale_compare_intl(
        &self,
        node: Ptr<StringLocaleCompareIntl>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_slice(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_string_substring(
        &self,
        node: Ptr<StringSubstring>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_test_instance_of(
        &self,
        node: Ptr<TestInstanceOf>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw(&self, node: Ptr<Throw>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_callable(
        &self,
        node: Ptr<ThrowIfNotCallable>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_if_not_super_constructor(
        &self,
        node: Ptr<ThrowIfNotSuperConstructor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_reference_error_if_tdz_hole(
        &self,
        node: Ptr<ThrowReferenceErrorIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_already_called_if_not_tdz_hole(
        &self,
        node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_throw_super_not_called_if_tdz_hole(
        &self,
        node: Ptr<ThrowSuperNotCalledIfTdzHole>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_name(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_number_or_numeric(
        &self,
        node: Ptr<ToNumberOrNumeric>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(node.lazy_deopt_info_mut().cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_object(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_to_string(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::lazy_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_and_store_array_element(
        &self,
        node: Ptr<TransitionAndStoreArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind(
        &self,
        node: Ptr<TransitionElementsKind>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_transition_elements_kind_or_check_map(
        &self,
        node: Ptr<TransitionElementsKindOrCheckMap>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        self.update_max_deopted_stack_size(NodeBase::eager_deopt_info_mut(&*node).cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_uint32_to_number(
        &self,
        node: Ptr<Uint32ToNumber>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let mut node_stack_args = node.max_call_stack_args();
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(ALLOCATABLE_GENERAL_REGISTER_COUNT + ALLOCATABLE_DOUBLE_REGISTER_COUNT);
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_weak_map_prototype_get(
        &self,
        node: Ptr<WeakMapPrototypeGet>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let node_stack_args = node.max_call_stack_args();
        self.m().max_call_stack_args = self.max_call_stack_args.max(node_stack_args);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_max_deopted_stack_size(&self, deopt_info: Ptr<DeoptInfo>) {
        let mut deopt_frame = deopt_info.top_frame_mut();
        if matches!(deopt_frame.type_(), FrameType::InterpretedFrame) {
            if deopt_frame.as_interpreted().unit() == self.last_seen_unit {
                return;
            }
            self.m().last_seen_unit = deopt_frame.as_interpreted().unit();
        }
        let mut frame_size: i32 = 0;
        loop {
            if matches!(deopt_frame.type_(), FrameType::InterpretedFrame) {
                // Include the maximum outgoing arguments of each parent frame in the
                // deopt chain, which may be larger at another call site in that parent
                // frame than at the current inlined call site.
                frame_size =
                    frame_size.max(deopt_frame.as_interpreted().unit().max_arguments() as i32 * SYSTEM_POINTER_SIZE);
            }
            frame_size = frame_size.wrapping_add(self.conservative_frame_size(deopt_frame));
            deopt_frame = deopt_frame.parent();
            if deopt_frame.is_null() {
                break;
            }
        }
        self.m().max_deopted_stack_size = frame_size.max(self.max_deopted_stack_size);
    }

    #[inline]
    pub unsafe fn conservative_frame_size(&self, deopt_frame: Ptr<DeoptFrame>) -> i32 {
        match deopt_frame.type_() {
            FrameType::InterpretedFrame => {
                let info = UnoptimizedFrameInfo::conservative(
                    deopt_frame.as_interpreted().unit().parameter_count() as i32,
                    deopt_frame.as_interpreted().unit().register_count(),
                );
                info.frame_size_in_bytes() as i32
            }
            FrameType::ConstructInvokeStubFrame => {
                FastConstructStubFrameInfo::conservative().frame_size_in_bytes() as i32
            }
            FrameType::InlinedArgumentsFrame => (deopt_frame
                .as_inlined_arguments()
                .arguments()
                .size()
                .wrapping_sub(deopt_frame.as_inlined_arguments().unit().parameter_count() as usize)
                as i32)
                .wrapping_mul(SYSTEM_POINTER_SIZE)
                .max(0),
            FrameType::BuiltinContinuationFrame => {
                // PC + FP + Closure + Params + Context
                let frame = deopt_frame.as_builtin_continuation();
                let info = BuiltinContinuationFrameInfo::conservative(
                    frame.translation_height(),
                    Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(*frame.builtin_id())),
                    RegisterConfiguration::default(),
                );
                info.frame_size_in_bytes() as i32
            }
        }
    }
}

rt::forward!(MaxCallDepthProcessor as Process<Abort>: process(&self, node: Ptr<Abort>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_abort);
rt::forward!(MaxCallDepthProcessor as Process<AllocationBlock>: process(&self, node: Ptr<AllocationBlock>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_allocation_block);
rt::forward!(MaxCallDepthProcessor as Process<ArgumentsElements>: process(&self, node: Ptr<ArgumentsElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_arguments_elements);
rt::forward!(MaxCallDepthProcessor as Process<ArgumentsLength>: process(&self, node: Ptr<ArgumentsLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ArgumentsLength>);
rt::forward!(MaxCallDepthProcessor as Process<AssertEscapeAnalysisElided>: process(&self, node: Ptr<AssertEscapeAnalysisElided>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssertEscapeAnalysisElided>);
rt::forward!(MaxCallDepthProcessor as Process<AssertInt32>: process(&self, node: Ptr<AssertInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssertInt32>);
rt::forward!(MaxCallDepthProcessor as Process<AssertPeeled>: process(&self, node: Ptr<AssertPeeled>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssertPeeled>);
rt::forward!(MaxCallDepthProcessor as Process<AssertRangeFloat64>: process(&self, node: Ptr<AssertRangeFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssertRangeFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<AssertRangeInt32>: process(&self, node: Ptr<AssertRangeInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssertRangeInt32>);
rt::forward!(MaxCallDepthProcessor as Process<AssumeMap>: process(&self, node: Ptr<AssumeMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssumeMap>);
rt::forward!(MaxCallDepthProcessor as Process<AssumeType>: process(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<AssumeType>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfFloat64Compare>: process(&self, node: Ptr<BranchIfFloat64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfFloat64Compare>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfFloat64IsHole>: process(&self, node: Ptr<BranchIfFloat64IsHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfFloat64IsHole>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfFloat64IsUndefinedOrHole>: process(&self, node: Ptr<BranchIfFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfFloat64IsUndefinedOrHole>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfFloat64ToBooleanTrue>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfHoleyFloat64ToBooleanTrue>: process(&self, node: Ptr<BranchIfHoleyFloat64ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfHoleyFloat64ToBooleanTrue>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfInt32BitwiseAndNonZero>: process(&self, node: Ptr<BranchIfInt32BitwiseAndNonZero>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfInt32BitwiseAndNonZero>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfInt32Compare>: process(&self, node: Ptr<BranchIfInt32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfInt32Compare>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfInt32ToBooleanTrue>: process(&self, node: Ptr<BranchIfInt32ToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfInt32ToBooleanTrue>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfIntPtrToBooleanTrue>: process(&self, node: Ptr<BranchIfIntPtrToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfIntPtrToBooleanTrue>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfJSReceiver>: process(&self, node: Ptr<BranchIfJSReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfJSReceiver>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfReferenceEqual>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfRootConstant>: process(&self, node: Ptr<BranchIfRootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfRootConstant>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfSmi>: process(&self, node: Ptr<BranchIfSmi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfSmi>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfToBooleanTrue>: process(&self, node: Ptr<BranchIfToBooleanTrue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfToBooleanTrue>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfTypedArrayBounds>: process(&self, node: Ptr<BranchIfTypedArrayBounds>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfTypedArrayBounds>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfUint32Compare>: process(&self, node: Ptr<BranchIfUint32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfUint32Compare>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfUndefinedOrNull>: process(&self, node: Ptr<BranchIfUndefinedOrNull>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfUndefinedOrNull>);
rt::forward!(MaxCallDepthProcessor as Process<BranchIfUndetectable>: process(&self, node: Ptr<BranchIfUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<BranchIfUndetectable>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeFloat64ToHoleyFloat64>: process(&self, node: Ptr<ChangeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeFloat64ToHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeInt32ToFloat64>: process(&self, node: Ptr<ChangeInt32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeInt32ToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeInt32ToHoleyFloat64>: process(&self, node: Ptr<ChangeInt32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeInt32ToHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeIntPtrToFloat64>: process(&self, node: Ptr<ChangeIntPtrToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeIntPtrToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeUint32ToFloat64>: process(&self, node: Ptr<ChangeUint32ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeUint32ToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<ChangeUint32ToHoleyFloat64>: process(&self, node: Ptr<ChangeUint32ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ChangeUint32ToHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<CheckConstructResult>: process(&self, node: Ptr<CheckConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<CheckConstructResult>);
rt::forward!(MaxCallDepthProcessor as Process<CheckpointedJump>: process(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<CheckpointedJump>);
rt::forward!(MaxCallDepthProcessor as Process<ConsStringMap>: process(&self, node: Ptr<ConsStringMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ConsStringMap>);
rt::forward!(MaxCallDepthProcessor as Process<ConstantGapMove>: process(&self, node: Ptr<ConstantGapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ConstantGapMove>);
rt::forward!(MaxCallDepthProcessor as Process<ConvertHoleToUndefined>: process(&self, node: Ptr<ConvertHoleToUndefined>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ConvertHoleToUndefined>);
rt::forward!(MaxCallDepthProcessor as Process<CreateFastArrayElements>: process(&self, node: Ptr<CreateFastArrayElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<CreateFastArrayElements>);
rt::forward!(MaxCallDepthProcessor as Process<Dead>: process(&self, node: Ptr<Dead>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Dead>);
rt::forward!(MaxCallDepthProcessor as Process<DeadValue>: process(&self, node: Ptr<DeadValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<DeadValue>);
rt::forward!(MaxCallDepthProcessor as Process<DebugBreak>: process(&self, node: Ptr<DebugBreak>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<DebugBreak>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Abs>: process(&self, node: Ptr<Float64Abs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Abs>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Add>: process(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Add>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Compare>: process(&self, node: Ptr<Float64Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Compare>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Constant>: process(&self, node: Ptr<Float64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Constant>);
rt::forward!(MaxCallDepthProcessor as Process<Float64CountLeadingZeros>: process(&self, node: Ptr<Float64CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64CountLeadingZeros>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Divide>: process(&self, node: Ptr<Float64Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Divide>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Max>: process(&self, node: Ptr<Float64Max>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Max>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Min>: process(&self, node: Ptr<Float64Min>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Min>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Modulus>: process(&self, node: Ptr<Float64Modulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Modulus>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Multiply>: process(&self, node: Ptr<Float64Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Multiply>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Negate>: process(&self, node: Ptr<Float64Negate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Negate>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Round>: process(&self, node: Ptr<Float64Round>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Round>);
rt::forward!(MaxCallDepthProcessor as Process<Float64RoundToFloat32>: process(&self, node: Ptr<Float64RoundToFloat32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64RoundToFloat32>);
rt::forward!(MaxCallDepthProcessor as Process<Float64SameValue>: process(&self, node: Ptr<Float64SameValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64SameValue>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Sqrt>: process(&self, node: Ptr<Float64Sqrt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Sqrt>);
rt::forward!(MaxCallDepthProcessor as Process<Float64Subtract>: process(&self, node: Ptr<Float64Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64Subtract>);
rt::forward!(MaxCallDepthProcessor as Process<Float64ToBoolean>: process(&self, node: Ptr<Float64ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64ToBoolean>);
rt::forward!(MaxCallDepthProcessor as Process<Float64ToSilencedFloat64>: process(&self, node: Ptr<Float64ToSilencedFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64ToSilencedFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<Float64ToUint8Clamped>: process(&self, node: Ptr<Float64ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Float64ToUint8Clamped>);
rt::forward!(MaxCallDepthProcessor as Process<GapMove>: process(&self, node: Ptr<GapMove>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<GapMove>);
rt::forward!(MaxCallDepthProcessor as Process<GeneratorRestoreRegister>: process(&self, node: Ptr<GeneratorRestoreRegister>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<GeneratorRestoreRegister>);
rt::forward!(MaxCallDepthProcessor as Process<GetContinuationPreservedEmbedderData>: process(&self, node: Ptr<GetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<GetContinuationPreservedEmbedderData>);
rt::forward!(MaxCallDepthProcessor as Process<GetSecondReturnedValue>: process(&self, node: Ptr<GetSecondReturnedValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<GetSecondReturnedValue>);
rt::forward!(MaxCallDepthProcessor as Process<HeapConstant>: process(&self, node: Ptr<HeapConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<HeapConstant>);
rt::forward!(MaxCallDepthProcessor as Process<HoleyFloat64Constant>: process(&self, node: Ptr<HoleyFloat64Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<HoleyFloat64Constant>);
rt::forward!(MaxCallDepthProcessor as Process<HoleyFloat64IsUndefinedOrHole>: process(&self, node: Ptr<HoleyFloat64IsUndefinedOrHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<HoleyFloat64IsUndefinedOrHole>);
rt::forward!(MaxCallDepthProcessor as Process<Identity>: process(&self, node: Ptr<Identity>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Identity>);
rt::forward!(MaxCallDepthProcessor as Process<InitialValue>: process(&self, node: Ptr<InitialValue>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<InitialValue>);
rt::forward!(MaxCallDepthProcessor as Process<InlinedAllocation>: process(&self, node: Ptr<InlinedAllocation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<InlinedAllocation>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Add>: process(&self, node: Ptr<Int32Add>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Add>);
rt::forward!(MaxCallDepthProcessor as Process<Int32BitwiseAnd>: process(&self, node: Ptr<Int32BitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32BitwiseAnd>);
rt::forward!(MaxCallDepthProcessor as Process<Int32BitwiseNot>: process(&self, node: Ptr<Int32BitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32BitwiseNot>);
rt::forward!(MaxCallDepthProcessor as Process<Int32BitwiseOr>: process(&self, node: Ptr<Int32BitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32BitwiseOr>);
rt::forward!(MaxCallDepthProcessor as Process<Int32BitwiseXor>: process(&self, node: Ptr<Int32BitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32BitwiseXor>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Compare>: process(&self, node: Ptr<Int32Compare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Compare>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Constant>: process(&self, node: Ptr<Int32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Constant>);
rt::forward!(MaxCallDepthProcessor as Process<Int32CountLeadingZeros>: process(&self, node: Ptr<Int32CountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32CountLeadingZeros>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Decrement>: process(&self, node: Ptr<Int32Decrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Decrement>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Divide>: process(&self, node: Ptr<Int32Divide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Divide>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Increment>: process(&self, node: Ptr<Int32Increment>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Increment>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Multiply>: process(&self, node: Ptr<Int32Multiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Multiply>);
rt::forward!(MaxCallDepthProcessor as Process<Int32MultiplyOverflownBits>: process(&self, node: Ptr<Int32MultiplyOverflownBits>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32MultiplyOverflownBits>);
rt::forward!(MaxCallDepthProcessor as Process<Int32ShiftLeft>: process(&self, node: Ptr<Int32ShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32ShiftLeft>);
rt::forward!(MaxCallDepthProcessor as Process<Int32ShiftRight>: process(&self, node: Ptr<Int32ShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32ShiftRight>);
rt::forward!(MaxCallDepthProcessor as Process<Int32ShiftRightLogical>: process(&self, node: Ptr<Int32ShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32ShiftRightLogical>);
rt::forward!(MaxCallDepthProcessor as Process<Int32Subtract>: process(&self, node: Ptr<Int32Subtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32Subtract>);
rt::forward!(MaxCallDepthProcessor as Process<Int32ToBoolean>: process(&self, node: Ptr<Int32ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32ToBoolean>);
rt::forward!(MaxCallDepthProcessor as Process<Int32ToUint8Clamped>: process(&self, node: Ptr<Int32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Int32ToUint8Clamped>);
rt::forward!(MaxCallDepthProcessor as Process<IntPtrConstant>: process(&self, node: Ptr<IntPtrConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<IntPtrConstant>);
rt::forward!(MaxCallDepthProcessor as Process<IntPtrToBoolean>: process(&self, node: Ptr<IntPtrToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<IntPtrToBoolean>);
rt::forward!(MaxCallDepthProcessor as Process<Jump>: process(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Jump>);
rt::forward!(MaxCallDepthProcessor as Process<JumpLoop>: process(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<JumpLoop>);
rt::forward!(MaxCallDepthProcessor as Process<LoadContextSlotNoCells>: process(&self, node: Ptr<LoadContextSlotNoCells>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadContextSlotNoCells>);
rt::forward!(MaxCallDepthProcessor as Process<LoadDataViewByteLength>: process(&self, node: Ptr<LoadDataViewByteLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadDataViewByteLength>);
rt::forward!(MaxCallDepthProcessor as Process<LoadDataViewDataPointer>: process(&self, node: Ptr<LoadDataViewDataPointer>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadDataViewDataPointer>);
rt::forward!(MaxCallDepthProcessor as Process<LoadDoubleConstantTypedArrayElement>: process(&self, node: Ptr<LoadDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadDoubleConstantTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadDoubleDataViewElement>: process(&self, node: Ptr<LoadDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadDoubleDataViewElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadDoubleTypedArrayElement>: process(&self, node: Ptr<LoadDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadDoubleTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadEnumCacheLength>: process(&self, node: Ptr<LoadEnumCacheLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadEnumCacheLength>);
rt::forward!(MaxCallDepthProcessor as Process<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadFixedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadFixedDoubleArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<LoadHoleyFixedDoubleArrayElement>: process(&self, node: Ptr<LoadHoleyFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadHoleyFixedDoubleArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadInt32>: process(&self, node: Ptr<LoadInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadInt32>);
rt::forward!(MaxCallDepthProcessor as Process<LoadInt32DataViewElement>: process(&self, node: Ptr<LoadInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadInt32DataViewElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadSignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadSignedIntConstantTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadSignedIntTypedArrayElement>: process(&self, node: Ptr<LoadSignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadSignedIntTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadTaggedField>);
rt::forward!(MaxCallDepthProcessor as Process<LoadTypedArrayLength>: process(&self, node: Ptr<LoadTypedArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadTypedArrayLength>);
rt::forward!(MaxCallDepthProcessor as Process<LoadUint32DataViewElement>: process(&self, node: Ptr<LoadUint32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadUint32DataViewElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadUnsignedIntConstantTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadUnsignedIntConstantTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LoadUnsignedIntTypedArrayElement>: process(&self, node: Ptr<LoadUnsignedIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LoadUnsignedIntTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<LogicalNot>: process(&self, node: Ptr<LogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<LogicalNot>);
rt::forward!(MaxCallDepthProcessor as Process<MapPrototypeGetInt32Key>: process(&self, node: Ptr<MapPrototypeGetInt32Key>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<MapPrototypeGetInt32Key>);
rt::forward!(MaxCallDepthProcessor as Process<NewConsString>: process(&self, node: Ptr<NewConsString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<NewConsString>);
rt::forward!(MaxCallDepthProcessor as Process<Phi>: process(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Phi>);
rt::forward!(MaxCallDepthProcessor as Process<RegisterInput>: process(&self, node: Ptr<RegisterInput>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<RegisterInput>);
rt::forward!(MaxCallDepthProcessor as Process<RestLength>: process(&self, node: Ptr<RestLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<RestLength>);
rt::forward!(MaxCallDepthProcessor as Process<Retain>: process(&self, node: Ptr<Retain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Retain>);
rt::forward!(MaxCallDepthProcessor as Process<Return>: process(&self, node: Ptr<Return>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Return>);
rt::forward!(MaxCallDepthProcessor as Process<RootConstant>: process(&self, node: Ptr<RootConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<RootConstant>);
rt::forward!(MaxCallDepthProcessor as Process<SetContinuationPreservedEmbedderData>: process(&self, node: Ptr<SetContinuationPreservedEmbedderData>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<SetContinuationPreservedEmbedderData>);
rt::forward!(MaxCallDepthProcessor as Process<SetPendingMessage>: process(&self, node: Ptr<SetPendingMessage>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<SetPendingMessage>);
rt::forward!(MaxCallDepthProcessor as Process<SmiConstant>: process(&self, node: Ptr<SmiConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<SmiConstant>);
rt::forward!(MaxCallDepthProcessor as Process<StoreDoubleConstantTypedArrayElement>: process(&self, node: Ptr<StoreDoubleConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreDoubleConstantTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreDoubleDataViewElement>: process(&self, node: Ptr<StoreDoubleDataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreDoubleDataViewElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreDoubleTypedArrayElement>: process(&self, node: Ptr<StoreDoubleTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreDoubleTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreFixedDoubleArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreFixedDoubleArrayHole>: process(&self, node: Ptr<StoreFixedDoubleArrayHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreFixedDoubleArrayHole>);
rt::forward!(MaxCallDepthProcessor as Process<StoreFixedHoleyDoubleArrayElement>: process(&self, node: Ptr<StoreFixedHoleyDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreFixedHoleyDoubleArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<StoreFloat64ContextCell>: process(&self, node: Ptr<StoreFloat64ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreFloat64ContextCell>);
rt::forward!(MaxCallDepthProcessor as Process<StoreInt32>: process(&self, node: Ptr<StoreInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreInt32>);
rt::forward!(MaxCallDepthProcessor as Process<StoreInt32ContextCell>: process(&self, node: Ptr<StoreInt32ContextCell>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreInt32ContextCell>);
rt::forward!(MaxCallDepthProcessor as Process<StoreInt32DataViewElement>: process(&self, node: Ptr<StoreInt32DataViewElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreInt32DataViewElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreIntConstantTypedArrayElement>: process(&self, node: Ptr<StoreIntConstantTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreIntConstantTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StoreIntTypedArrayElement>: process(&self, node: Ptr<StoreIntTypedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StoreIntTypedArrayElement>);
rt::forward!(MaxCallDepthProcessor as Process<StringLength>: process(&self, node: Ptr<StringLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<StringLength>);
rt::forward!(MaxCallDepthProcessor as Process<Switch>: process(&self, node: Ptr<Switch>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Switch>);
rt::forward!(MaxCallDepthProcessor as Process<TaggedCountLeadingZeros>: process(&self, node: Ptr<TaggedCountLeadingZeros>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TaggedCountLeadingZeros>);
rt::forward!(MaxCallDepthProcessor as Process<TaggedEqual>: process(&self, node: Ptr<TaggedEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TaggedEqual>);
rt::forward!(MaxCallDepthProcessor as Process<TaggedIndexConstant>: process(&self, node: Ptr<TaggedIndexConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TaggedIndexConstant>);
rt::forward!(MaxCallDepthProcessor as Process<TaggedNotEqual>: process(&self, node: Ptr<TaggedNotEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TaggedNotEqual>);
rt::forward!(MaxCallDepthProcessor as Process<TestTypeOf>: process(&self, node: Ptr<TestTypeOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TestTypeOf>);
rt::forward!(MaxCallDepthProcessor as Process<TestUndetectable>: process(&self, node: Ptr<TestUndetectable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TestUndetectable>);
rt::forward!(MaxCallDepthProcessor as Process<ToBoolean>: process(&self, node: Ptr<ToBoolean>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ToBoolean>);
rt::forward!(MaxCallDepthProcessor as Process<ToBooleanLogicalNot>: process(&self, node: Ptr<ToBooleanLogicalNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<ToBooleanLogicalNot>);
rt::forward!(MaxCallDepthProcessor as Process<Trap>: process(&self, node: Ptr<Trap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Trap>);
rt::forward!(MaxCallDepthProcessor as Process<TruncateFloat64ToInt32>: process(&self, node: Ptr<TruncateFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TruncateFloat64ToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<TruncateHoleyFloat64ToInt32>: process(&self, node: Ptr<TruncateHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TruncateHoleyFloat64ToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<TruncateUint32ToInt32>: process(&self, node: Ptr<TruncateUint32ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TruncateUint32ToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<TruncateUnsafeNumberOrOddballToInt32>: process(&self, node: Ptr<TruncateUnsafeNumberOrOddballToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TruncateUnsafeNumberOrOddballToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<TrustedConstant>: process(&self, node: Ptr<TrustedConstant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TrustedConstant>);
rt::forward!(MaxCallDepthProcessor as Process<TurbofanStaticAssert>: process(&self, node: Ptr<TurbofanStaticAssert>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<TurbofanStaticAssert>);
rt::forward!(MaxCallDepthProcessor as Process<Uint32Constant>: process(&self, node: Ptr<Uint32Constant>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Uint32Constant>);
rt::forward!(MaxCallDepthProcessor as Process<Uint32ToUint8Clamped>: process(&self, node: Ptr<Uint32ToUint8Clamped>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<Uint32ToUint8Clamped>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeFloat64ToHoleyFloat64>: process(&self, node: Ptr<UnsafeFloat64ToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeFloat64ToHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeFloat64ToInt32>: process(&self, node: Ptr<UnsafeFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeFloat64ToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeHoleyFloat64ToFloat64>: process(&self, node: Ptr<UnsafeHoleyFloat64ToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeHoleyFloat64ToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeHoleyFloat64ToInt32>: process(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeHoleyFloat64ToInt32>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeInt32ToUint32>: process(&self, node: Ptr<UnsafeInt32ToUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeInt32ToUint32>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeNumberOrOddballToFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeNumberOrOddballToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeNumberOrOddballToHoleyFloat64>: process(&self, node: Ptr<UnsafeNumberOrOddballToHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeNumberOrOddballToHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeNumberToFloat64>: process(&self, node: Ptr<UnsafeNumberToFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeNumberToFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiTagFloat64>: process(&self, node: Ptr<UnsafeSmiTagFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiTagFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiTagHoleyFloat64>: process(&self, node: Ptr<UnsafeSmiTagHoleyFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiTagHoleyFloat64>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiTagInt32>: process(&self, node: Ptr<UnsafeSmiTagInt32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiTagInt32>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiTagIntPtr>: process(&self, node: Ptr<UnsafeSmiTagIntPtr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiTagIntPtr>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiTagUint32>: process(&self, node: Ptr<UnsafeSmiTagUint32>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiTagUint32>);
rt::forward!(MaxCallDepthProcessor as Process<UnsafeSmiUntag>: process(&self, node: Ptr<UnsafeSmiUntag>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnsafeSmiUntag>);
rt::forward!(MaxCallDepthProcessor as Process<UnwrapStringWrapper>: process(&self, node: Ptr<UnwrapStringWrapper>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UnwrapStringWrapper>);
rt::forward!(MaxCallDepthProcessor as Process<UpdateJSArrayLength>: process(&self, node: Ptr<UpdateJSArrayLength>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<UpdateJSArrayLength>);
rt::forward!(MaxCallDepthProcessor as Process<VirtualObject>: process(&self, node: Ptr<VirtualObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process::<VirtualObject>);
rt::forward!(MaxCallDepthProcessor as ProcessBigintBinaryOperation<BigIntBinaryOperation>: process(&self, node: Ptr<BigIntBinaryOperation>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_binary_operation);
rt::forward!(MaxCallDepthProcessor as Process<BigIntCompare>: process(&self, node: Ptr<BigIntCompare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_compare);
rt::forward!(MaxCallDepthProcessor as Process<BigIntNegate>: process(&self, node: Ptr<BigIntNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_bigint_negate);
rt::forward!(MaxCallDepthProcessor as Process<BuiltinStringFromCharCode>: process(&self, node: Ptr<BuiltinStringFromCharCode>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_from_char_code);
rt::forward!(MaxCallDepthProcessor as Process<BuiltinStringPrototypeCharCodeOrCodePointAt>: process(&self, node: Ptr<BuiltinStringPrototypeCharCodeOrCodePointAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_builtin_string_prototype_char_code_or_code_point_at);
rt::forward!(MaxCallDepthProcessor as ProcessCall<Call>: process(&self, node: Ptr<Call>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call);
rt::forward!(MaxCallDepthProcessor as ProcessCallForwardVarargs<CallForwardVarargs>: process(&self, node: Ptr<CallForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_forward_varargs);
rt::forward!(MaxCallDepthProcessor as ProcessCallKnownApiFunction<CallKnownApiFunction>: process(&self, node: Ptr<CallKnownApiFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_api_function);
rt::forward!(MaxCallDepthProcessor as ProcessCall<CallKnownBuiltin>: process(&self, node: Ptr<CallKnownBuiltin>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_builtin);
rt::forward!(MaxCallDepthProcessor as ProcessCallForwardVarargs<CallKnownJSFunction>: process(&self, node: Ptr<CallKnownJSFunction>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_known_js_function);
rt::forward!(MaxCallDepthProcessor as ProcessCallForwardVarargs<CallRuntime>: process(&self, node: Ptr<CallRuntime>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_runtime);
rt::forward!(MaxCallDepthProcessor as ProcessCallForwardVarargs<CallSelf>: process(&self, node: Ptr<CallSelf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_self);
rt::forward!(MaxCallDepthProcessor as ProcessCallKnownApiFunction<CallWithSpread>: process(&self, node: Ptr<CallWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_call_with_spread);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<CheckDerivedConstructResult>: process(&self, node: Ptr<CheckDerivedConstructResult>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_derived_construct_result);
rt::forward!(MaxCallDepthProcessor as Process<CheckMaglevType>: process(&self, node: Ptr<CheckMaglevType>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maglev_type);
rt::forward!(MaxCallDepthProcessor as ProcessCallKnownApiFunction<Construct>: process(&self, node: Ptr<Construct>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct);
rt::forward!(MaxCallDepthProcessor as ProcessCallForwardVarargs<ConstructForwardVarargs>: process(&self, node: Ptr<ConstructForwardVarargs>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_forward_varargs);
rt::forward!(MaxCallDepthProcessor as ProcessCallKnownApiFunction<ConstructWithSpread>: process(&self, node: Ptr<ConstructWithSpread>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_construct_with_spread);
rt::forward!(MaxCallDepthProcessor as Process<ConvertReceiver>: process(&self, node: Ptr<ConvertReceiver>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_convert_receiver);
rt::forward!(MaxCallDepthProcessor as ProcessCreateArrayLiteral<CreateArrayLiteral>: process(&self, node: Ptr<CreateArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_array_literal);
rt::forward!(MaxCallDepthProcessor as Process<CreateClosure>: process(&self, node: Ptr<CreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_closure);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<CreateFunctionContext>: process(&self, node: Ptr<CreateFunctionContext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_function_context);
rt::forward!(MaxCallDepthProcessor as ProcessCreateArrayLiteral<CreateObjectLiteral>: process(&self, node: Ptr<CreateObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_object_literal);
rt::forward!(MaxCallDepthProcessor as ProcessCreateArrayLiteral<CreateRegExpLiteral>: process(&self, node: Ptr<CreateRegExpLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_regexp_literal);
rt::forward!(MaxCallDepthProcessor as ProcessCreateArrayLiteral<CreateShallowArrayLiteral>: process(&self, node: Ptr<CreateShallowArrayLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_array_literal);
rt::forward!(MaxCallDepthProcessor as ProcessCreateArrayLiteral<CreateShallowObjectLiteral>: process(&self, node: Ptr<CreateShallowObjectLiteral>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_create_shallow_object_literal);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<DefineKeyedOwnGeneric>: process(&self, node: Ptr<DefineKeyedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_keyed_own_generic);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<DefineNamedOwnGeneric>: process(&self, node: Ptr<DefineNamedOwnGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_define_named_own_generic);
rt::forward!(MaxCallDepthProcessor as ProcessDeleteProperty<DeleteProperty>: process(&self, node: Ptr<DeleteProperty>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_delete_property);
rt::forward!(MaxCallDepthProcessor as Process<EnsureWritableFastElements>: process(&self, node: Ptr<EnsureWritableFastElements>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_ensure_writable_fast_elements);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<FastCreateClosure>: process(&self, node: Ptr<FastCreateClosure>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fast_create_closure);
rt::forward!(MaxCallDepthProcessor as Process<Float64Exponentiate>: process(&self, node: Ptr<Float64Exponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_exponentiate);
rt::forward!(MaxCallDepthProcessor as Process<Float64Ieee754Binary>: process(&self, node: Ptr<Float64Ieee754Binary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_binary);
rt::forward!(MaxCallDepthProcessor as Process<Float64Ieee754Unary>: process(&self, node: Ptr<Float64Ieee754Unary>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_ieee754_unary);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<Float64ToString>: process(&self, node: Ptr<Float64ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_string);
rt::forward!(MaxCallDepthProcessor as Process<Float64ToTagged>: process(&self, node: Ptr<Float64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_float64_to_tagged);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<ForInNext>: process(&self, node: Ptr<ForInNext>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_next);
rt::forward!(MaxCallDepthProcessor as Process<ForInPrepare>: process(&self, node: Ptr<ForInPrepare>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_for_in_prepare);
rt::forward!(MaxCallDepthProcessor as Process<FulfillPromise>: process(&self, node: Ptr<FulfillPromise>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_fulfill_promise);
rt::forward!(MaxCallDepthProcessor as ProcessFunctionEntryStackCheck<FunctionEntryStackCheck>: process(&self, node: Ptr<FunctionEntryStackCheck>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_function_entry_stack_check);
rt::forward!(MaxCallDepthProcessor as Process<GeneratorStore>: process(&self, node: Ptr<GeneratorStore>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generator_store);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericAdd>: process(&self, node: Ptr<GenericAdd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_add);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericBitwiseAnd>: process(&self, node: Ptr<GenericBitwiseAnd>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_and);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericBitwiseNot>: process(&self, node: Ptr<GenericBitwiseNot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_not);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericBitwiseOr>: process(&self, node: Ptr<GenericBitwiseOr>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_or);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericBitwiseXor>: process(&self, node: Ptr<GenericBitwiseXor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_bitwise_xor);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericDecrement>: process(&self, node: Ptr<GenericDecrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_decrement);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericDivide>: process(&self, node: Ptr<GenericDivide>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_divide);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericEqual>: process(&self, node: Ptr<GenericEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_equal);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericExponentiate>: process(&self, node: Ptr<GenericExponentiate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_exponentiate);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericGreaterThan>: process(&self, node: Ptr<GenericGreaterThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericGreaterThanOrEqual>: process(&self, node: Ptr<GenericGreaterThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_greater_than_or_equal);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericIncrement>: process(&self, node: Ptr<GenericIncrement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_increment);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericLessThan>: process(&self, node: Ptr<GenericLessThan>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericLessThanOrEqual>: process(&self, node: Ptr<GenericLessThanOrEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_less_than_or_equal);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericModulus>: process(&self, node: Ptr<GenericModulus>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_modulus);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericMultiply>: process(&self, node: Ptr<GenericMultiply>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_multiply);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericNegate>: process(&self, node: Ptr<GenericNegate>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_negate);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericShiftLeft>: process(&self, node: Ptr<GenericShiftLeft>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_left);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericShiftRight>: process(&self, node: Ptr<GenericShiftRight>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericShiftRightLogical>: process(&self, node: Ptr<GenericShiftRightLogical>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_shift_right_logical);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericStrictEqual>: process(&self, node: Ptr<GenericStrictEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_strict_equal);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GenericSubtract>: process(&self, node: Ptr<GenericSubtract>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_generic_subtract);
rt::forward!(MaxCallDepthProcessor as ProcessDeleteProperty<GetIterator>: process(&self, node: Ptr<GetIterator>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_iterator);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GetKeyedGeneric>: process(&self, node: Ptr<GetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_keyed_generic);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<GetTemplateObject>: process(&self, node: Ptr<GetTemplateObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_get_template_object);
rt::forward!(MaxCallDepthProcessor as ProcessFunctionEntryStackCheck<HandleNoHeapWritesInterrupt>: process(&self, node: Ptr<HandleNoHeapWritesInterrupt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_handle_no_heap_writes_interrupt);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<HasInPrototypeChain>: process(&self, node: Ptr<HasInPrototypeChain>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_has_in_prototype_chain);
rt::forward!(MaxCallDepthProcessor as Process<HoleyFloat64ToTagged>: process(&self, node: Ptr<HoleyFloat64ToTagged>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_holey_float64_to_tagged);
rt::forward!(MaxCallDepthProcessor as Process<Int32ToNumber>: process(&self, node: Ptr<Int32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_number);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<Int32ToString>: process(&self, node: Ptr<Int32ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int32_to_string);
rt::forward!(MaxCallDepthProcessor as Process<IntPtrToNumber>: process(&self, node: Ptr<IntPtrToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_int_ptr_to_number);
rt::forward!(MaxCallDepthProcessor as Process<LoadContextSlot>: process(&self, node: Ptr<LoadContextSlot>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_context_slot);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<LoadDictionaryField>: process(&self, node: Ptr<LoadDictionaryField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_dictionary_field);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<LoadGlobal>: process(&self, node: Ptr<LoadGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_global);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<LoadNamedFromSuperGeneric>: process(&self, node: Ptr<LoadNamedFromSuperGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_from_super_generic);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<LoadNamedGeneric>: process(&self, node: Ptr<LoadNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_named_generic);
rt::forward!(MaxCallDepthProcessor as Process<MajorGCForCompilerTesting>: process(&self, node: Ptr<MajorGCForCompilerTesting>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_major_gc_for_compiler_testing);
rt::forward!(MaxCallDepthProcessor as Process<MapPrototypeGet>: process(&self, node: Ptr<MapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_map_prototype_get);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<NumberToString>: process(&self, node: Ptr<NumberToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_number_to_string);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<ObjectIsArray>: process(&self, node: Ptr<ObjectIsArray>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_object_is_array);
rt::forward!(MaxCallDepthProcessor as Process<ReduceInterruptBudgetForReturn>: process(&self, node: Ptr<ReduceInterruptBudgetForReturn>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_reduce_interrupt_budget_for_return);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<SetKeyedGeneric>: process(&self, node: Ptr<SetKeyedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_keyed_generic);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<SetNamedGeneric>: process(&self, node: Ptr<SetNamedGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_named_generic);
rt::forward!(MaxCallDepthProcessor as Process<SetPrototypeHas>: process(&self, node: Ptr<SetPrototypeHas>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_set_prototype_has);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<SmiToString>: process(&self, node: Ptr<SmiToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_smi_to_string);
rt::forward!(MaxCallDepthProcessor as Process<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(MaxCallDepthProcessor as Process<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<StoreGlobal>: process(&self, node: Ptr<StoreGlobal>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_global);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<StoreInArrayLiteralGeneric>: process(&self, node: Ptr<StoreInArrayLiteralGeneric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_in_array_literal_generic);
rt::forward!(MaxCallDepthProcessor as Process<StoreMap>: process(&self, node: Ptr<StoreMap>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_map);
rt::forward!(MaxCallDepthProcessor as Process<StringAt>: process(&self, node: Ptr<StringAt>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_at);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<StringConcat>: process(&self, node: Ptr<StringConcat>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_concat);
rt::forward!(MaxCallDepthProcessor as ProcessDeleteProperty<StringEqual>: process(&self, node: Ptr<StringEqual>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_equal);
rt::forward!(MaxCallDepthProcessor as Process<StringIndexOf>: process(&self, node: Ptr<StringIndexOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_index_of);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<StringLocaleCompareIntl>: process(&self, node: Ptr<StringLocaleCompareIntl>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_locale_compare_intl);
rt::forward!(MaxCallDepthProcessor as Process<StringSlice>: process(&self, node: Ptr<StringSlice>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_slice);
rt::forward!(MaxCallDepthProcessor as Process<StringSubstring>: process(&self, node: Ptr<StringSubstring>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_string_substring);
rt::forward!(MaxCallDepthProcessor as ProcessBigintBinaryOperation<TestInstanceOf>: process(&self, node: Ptr<TestInstanceOf>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_test_instance_of);
rt::forward!(MaxCallDepthProcessor as ProcessThrowIfNotCallable<ThrowIfNotCallable>: process(&self, node: Ptr<ThrowIfNotCallable>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_callable);
rt::forward!(MaxCallDepthProcessor as ProcessThrowIfNotCallable<ThrowIfNotSuperConstructor>: process(&self, node: Ptr<ThrowIfNotSuperConstructor>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_if_not_super_constructor);
rt::forward!(MaxCallDepthProcessor as ProcessThrowIfNotCallable<ThrowReferenceErrorIfTdzHole>: process(&self, node: Ptr<ThrowReferenceErrorIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_reference_error_if_tdz_hole);
rt::forward!(MaxCallDepthProcessor as ProcessThrowIfNotCallable<ThrowSuperAlreadyCalledIfNotTdzHole>: process(&self, node: Ptr<ThrowSuperAlreadyCalledIfNotTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_already_called_if_not_tdz_hole);
rt::forward!(MaxCallDepthProcessor as ProcessThrowIfNotCallable<ThrowSuperNotCalledIfTdzHole>: process(&self, node: Ptr<ThrowSuperNotCalledIfTdzHole>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_throw_super_not_called_if_tdz_hole);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<ToName>: process(&self, node: Ptr<ToName>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_name);
rt::forward!(MaxCallDepthProcessor as ProcessDeleteProperty<ToNumberOrNumeric>: process(&self, node: Ptr<ToNumberOrNumeric>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_number_or_numeric);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<ToObject>: process(&self, node: Ptr<ToObject>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_object);
rt::forward!(MaxCallDepthProcessor as ProcessCheckDerivedConstructResult<ToString>: process(&self, node: Ptr<ToString>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_to_string);
rt::forward!(MaxCallDepthProcessor as Process<TransitionAndStoreArrayElement>: process(&self, node: Ptr<TransitionAndStoreArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_and_store_array_element);
rt::forward!(MaxCallDepthProcessor as Process<TransitionElementsKind>: process(&self, node: Ptr<TransitionElementsKind>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_transition_elements_kind);
rt::forward!(MaxCallDepthProcessor as Process<Uint32ToNumber>: process(&self, node: Ptr<Uint32ToNumber>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_uint32_to_number);
rt::forward!(MaxCallDepthProcessor as Process<WeakMapPrototypeGet>: process(&self, node: Ptr<WeakMapPrototypeGet>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_weak_map_prototype_get);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor {
    pub compilation_info: Ptr<MaglevCompilationInfo>,
    pub regalloc_block_info: Ptr<RegallocBlockInfo>,
    /// The open loops, and the nodes from outside that they use, both as stacks:
    /// the innermost loop is at the end.
    pub loop_used_nodes: SmallVector<LoopUsedNodes, 4>,
    pub used_nodes: SmallVector<UsedNode, 32>,
    pub next_node_id: u32,
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().compilation_info = other.compilation_info;
        self.m().regalloc_block_info = other.regalloc_block_info;
        self.loop_used_nodes.construct_move_small_vector_move::<{ INLINE_SIZE_4 }>(other.loop_used_nodes.p());
        self.used_nodes.construct_move_small_vector_move::<{ INLINE_SIZE_32 }>(other.used_nodes.p());
        self.m().next_node_id = other.next_node_id;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.used_nodes.destroy();
        self.loop_used_nodes.destroy();
    }
}

/// A node that is used in a loop, but was created before it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsedNode {
    pub node: Ptr<ValueNode>,
    /// First and last register use inside a loop.
    pub first_register_use: u32,
    pub last_register_use: u32,
    /// The node's loop_use_index before its first use in this loop.
    pub outer_index: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUsedNodes {
    /// The loop's nodes are those in used_nodes from here.
    pub begin: usize,
    pub first_call: u32,
    pub last_call: u32,
    pub header: Ptr<BasicBlock>,
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn construct(
        &self,
        compilation_info: Ptr<MaglevCompilationInfo>,
        graph: Ptr<Graph>,
        regalloc_block_info: Ptr<RegallocBlockInfo>,
    ) {
        self.m().compilation_info = compilation_info;
        self.m().regalloc_block_info = regalloc_block_info;
        self.loop_used_nodes.construct();
        self.used_nodes.construct();
        self.m().next_node_id = FIRST_VALID_NODE_ID;
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        if !block.has_state() {
            return BlockProcessResult::Continue;
        }
        if block.state().is_loop() {
            self.loop_used_nodes.push_back(LoopUsedNodes {
                begin: self.used_nodes.size(),
                first_call: INVALID_NODE_ID,
                last_call: INVALID_NODE_ID,
                header: block,
            });
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, T: Copy, U: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        U: Properties,
    {
        node.cast::<NodeBase>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<T, NodeT>>().properties::<U>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_9<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_2(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        T: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<T>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy, T: Copy, U: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        U: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<T, NodeT>>().properties::<U>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_11<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_4(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_12<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_4(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_3(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        T: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<T>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_3(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<NodeBase>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<T, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_2(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        T: Properties,
    {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().properties::<T>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_2(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_10<NodeT: Copy, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        T: Properties,
        Self: MarkInputUses<NodeT>,
    {
        node.cast::<NodeBase>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<UnconditionalControlNode, NodeT>>().properties::<T>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        <Self as MarkInputUses<NodeT>>::mark_input_uses(self, node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        NodeT: Properties,
    {
        node.cast::<NodeBase>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<T, NodeT>>().properties::<NodeT>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.cast::<NodeBase>().id();
            }
            loop_used_nodes.m().last_call = node.cast::<NodeBase>().id();
        }
        self.mark_input_uses_3(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_input_uses<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) {
        let loop_used_nodes = self.get_current_loop_used_nodes();
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        node.cast::<NodeBase>().for_all_inputs_in_regalloc_assignment_order(
            move |_: InputAllocationPolicy, input: Input| {
                self.mark_use(input.node(), node.cast::<NodeBase>().id(), input.location(), loop_used_nodes);
            },
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) {
        let loop_used_nodes = self.get_current_loop_used_nodes();
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        node.cast::<NodeBase>().for_all_inputs_in_regalloc_assignment_order(
            move |_: InputAllocationPolicy, input: Input| {
                self.mark_use(input.node(), node.cast::<NodeBase>().id(), input.location(), loop_used_nodes);
            },
        );
        self.mark_checkpoint_nodes_eager_deopt_info(
            node.cast(),
            node.cast::<NodeBase>().eager_deopt_info_mut(),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) {
        let loop_used_nodes = self.get_current_loop_used_nodes();
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        node.cast::<NodeBase>().for_all_inputs_in_regalloc_assignment_order(
            move |_: InputAllocationPolicy, input: Input| {
                self.mark_use(input.node(), node.cast::<NodeBase>().id(), input.location(), loop_used_nodes);
            },
        );
        self.mark_checkpoint_nodes_eager_deopt_info(
            node.cast(),
            node.cast::<NodeBase>().eager_deopt_info_mut(),
            loop_used_nodes,
            state,
        );
        self.mark_checkpoint_nodes_lazy_deopt_info(
            node.cast(),
            node.cast::<NodeBase>().lazy_deopt_info_mut(),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn mark_input_uses_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) {
        let loop_used_nodes = self.get_current_loop_used_nodes();
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        node.cast::<NodeBase>().for_all_inputs_in_regalloc_assignment_order(
            move |_: InputAllocationPolicy, input: Input| {
                self.mark_use(input.node(), node.cast::<NodeBase>().id(), input.location(), loop_used_nodes);
            },
        );
        self.mark_checkpoint_nodes_lazy_deopt_info(
            node.cast(),
            node.cast::<NodeBase>().lazy_deopt_info_mut(),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn process_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        node.cast::<ValueNode>().regalloc_info().set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && node.cast::<NodeTMixin<ValueNode, Phi>>().properties::<NodeBase>().is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.id();
            }
            loop_used_nodes.m().last_call = node.id();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        NodeBase::regalloc_info(&*node).set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && NodeTMixin::<NodeTMixin<Node, ReduceInterruptBudgetForLoop>, ReduceInterruptBudgetForLoop>::properties::<
                ReduceInterruptBudgetForLoop,
            >(&*node)
            .is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = NodeBase::id(&*node);
            }
            loop_used_nodes.m().last_call = NodeBase::id(&*node);
        }
        self.mark_input_uses_4(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_virtual_object(
        &self,
        node: Ptr<VirtualObject>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ValueNode::regalloc_info(&*node).set_id({
            let v = self.next_node_id;
            self.m().next_node_id = v.wrapping_add(1);
            v
        });
        let loop_used_nodes = self.get_current_loop_used_nodes();
        if !loop_used_nodes.is_null()
            && NodeTMixin::<NodeTMixin<ValueNode, VirtualObject>, VirtualObject>::properties::<NodeBase>(&*node)
                .is_call()
            && loop_used_nodes.header.has_state()
        {
            if loop_used_nodes.first_call == INVALID_NODE_ID {
                loop_used_nodes.m().first_call = node.id();
            }
            loop_used_nodes.m().last_call = node.id();
        }
        self.mark_input_uses_virtual_object(node, state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn mark_input_uses_virtual_object(&self, node: Ptr<VirtualObject>, state: Ptr<ProcessingState>) {
        let loop_used_nodes = self.get_current_loop_used_nodes();
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::assign_inputs).
        NodeBase::for_all_inputs_in_regalloc_assignment_order(&*node, move |_: InputAllocationPolicy, input: Input| {
            self.mark_use(input.node(), node.id(), input.location(), loop_used_nodes);
        });
    }

    // Specialize the two unconditional jumps to extend their Phis' inputs' live
    // ranges.

    #[inline]
    pub unsafe fn mark_input_uses_jump_loop(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) {
        let predecessor_id = state.block().predecessor_id();
        let target = node.target();
        let use_ = node.id();
        // DCHECK(!loop_used_nodes.empty());
        let loop_used_nodes = *self.loop_used_nodes.back_mut();
        self.loop_used_nodes.pop_back(1);
        rt::dcheck!(loop_used_nodes.header == target);
        // Take this loop's nodes from the stack, and let them find their uses in
        // the outer loops again.
        let used_nodes = vector_of::<_, UsedNode, SmallVector<UsedNode, 32>>(self.used_nodes.p())
            .sub_vector_from(loop_used_nodes.begin);
        let mut used_node_inputs = Vector::<pair<Ptr<ValueNode>, InputLocation>>::new();
        if !used_nodes.empty() {
            {
                for used in rt::each(used_nodes.begin(), used_nodes.end()) {
                    used.node.regalloc_info().set_loop_use_index(used.outer_index);
                }
            }
            SORT.call::<less<Ptr<ValueNode>>, _, _, _, _>(
                used_nodes,
                rt::zeroed!(less<Ptr<ValueNode>>),
                offset_of!(UsedNode, node) as isize,
            );
            used_node_inputs = self.finish_loop(loop_used_nodes.p(), used_nodes.to_vector());
            self.used_nodes.resize(loop_used_nodes.begin);
        }
        let outer_loop_used_nodes = self.get_current_loop_used_nodes();
        if target.has_phi() {
            let range = target.phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                rt::dcheck!(phi.cast::<ValueNode>().is_used());
                let input = phi.input_mut(predecessor_id);
                self.mark_use(input.node(), use_, input.location(), outer_loop_used_nodes);
                begin.inc();
            }
        }
        if !used_node_inputs.empty() {
            // Uses of nodes in this loop may need to propagate to an outer loop, so
            // that they're lifetime is extended there too.
            // TODO(leszeks): We only need to extend the lifetime in one outermost
            // loop, allow nodes to be "moved" between lifetime extensions.
            for at_3 in rt::each(used_node_inputs.begin(), used_node_inputs.end()) {
                let parts = at_3;
                let used_node = parts.first.p();
                let location = parts.second.p();
                self.mark_use(*used_node, use_, location, outer_loop_used_nodes);
            }
            node.set_used_nodes(used_node_inputs);
        }
    }

    #[inline]
    pub unsafe fn mark_input_uses_jump(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) {
        self.mark_jump_input_uses(node.id(), node.target(), state);
    }

    #[inline]
    pub unsafe fn mark_input_uses_checkpointed_jump(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) {
        self.mark_jump_input_uses(node.id(), node.target(), state);
    }

    #[inline]
    pub unsafe fn mark_jump_input_uses(&self, use_: u32, target: Ptr<BasicBlock>, state: Ptr<ProcessingState>) {
        let i = state.block().predecessor_id();
        if !target.has_phi() {
            return;
        }
        let loop_used_nodes = self.get_current_loop_used_nodes();
        let phis = target.phis();
        let mut it = phis.begin_mut();
        while !{
            let a = phis.end_mut();
            it.eq(a)
        } {
            let phi = *it.deref();
            if !phi.cast::<ValueNode>().is_used() {
                // Skip unused phis -- we're processing phis out of order with the dead
                // node sweeping processor, so we will still observe unused phis here.
                // We can eagerly remove them while we're at it so that the dead node
                // sweeping processor doesn't have to revisit them.
                it = phis.remove_at(it);
            } else {
                let input = phi.input_mut(i);
                self.mark_use(input.node(), use_, input.location(), loop_used_nodes);
                it.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn get_current_loop_used_nodes(&self) -> Ptr<LoopUsedNodes> {
        if self.loop_used_nodes.empty() {
            return Ptr::null();
        }
        self.loop_used_nodes.back_mut()
    }

    #[inline]
    pub unsafe fn mark_use(
        &self,
        node: Ptr<ValueNode>,
        use_id: u32,
        input: Ptr<InputLocation>,
        loop_used_nodes: Ptr<LoopUsedNodes>,
    ) {
        // DCHECK(!node->Is<Identity>());
        rt::dcheck!(!node.regalloc_info().is_null());
        node.regalloc_info().record_next_use(use_id, input);
        // If we are in a loop, loop_used_nodes is non-null. In this case, check if
        // the incoming node is from outside the loop, and make sure to extend its
        // lifetime to the loop end if yes.
        if !loop_used_nodes.is_null() {
            // If the node's id is smaller than the smallest id inside the loop, then
            // it must have been created before the loop. This means that it's alive
            // on loop entry, and therefore has to be alive across the loop back edge
            // too.
            if node.id() < loop_used_nodes.header.first_id() {
                let used = self.find_or_add_used_node(node, loop_used_nodes);
                if input.operand_mut().is_unallocated() {
                    let operand = UnallocatedOperand::cast_instruction_operand(input.operand_mut());
                    if operand.has_register_policy()
                        || operand.has_fixed_register_policy()
                        || operand.has_fixed_fp_register_policy()
                    {
                        if used.first_register_use == INVALID_NODE_ID {
                            used.m().first_register_use = use_id;
                        }
                        used.m().last_register_use = use_id;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn find_or_add_used_node(&self, node: Ptr<ValueNode>, loop_: Ptr<LoopUsedNodes>) -> Ptr<UsedNode> {
        let info = node.regalloc_info();
        let index = info.loop_use_index();
        if (index as usize) < loop_.begin
            || index as usize >= self.used_nodes.size()
            || self.used_nodes.index_mut(index as usize).node != node
        {
            // The node's first use in this loop. It may have uses in an outer loop,
            // to which this one gives them at its end.
            info.set_loop_use_index(self.used_nodes.size() as u32);
            self.used_nodes.push_back(UsedNode {
                node,
                first_register_use: INVALID_NODE_ID,
                last_register_use: INVALID_NODE_ID,
                outer_index: index,
            });
            return self.used_nodes.back_mut();
        }
        self.used_nodes.index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn finish_loop(
        &self,
        loop_: Ptr<LoopUsedNodes>,
        used_nodes: Vector<UsedNode>,
    ) -> Vector<pair<Ptr<ValueNode>, InputLocation>> {
        // Try to avoid unnecessary reloads or spills across the back-edge based
        // on use positions and calls inside the loop.
        let loop_info = raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::emplace::<
            u32,
            Ptr<Zone>,
            Ptr<Zone>,
            Hash<u32>,
        >(
            &self.regalloc_block_info.loop_info,
            Ptr::to(&mut loop_.header.id()),
            Ptr::to(&mut self.zone()),
        )
        .first
        .arrow()
        .second
        .p();
        let inputs = self.zone().allocate_vector::<pair<Ptr<ValueNode>, InputLocation>>(used_nodes.size());
        let mut i: i32 = 0;
        for used in rt::each(used_nodes.begin(), used_nodes.end()) {
            // If the node is used before the first call and after the last call,
            // keep it in a register across the back-edge.
            if used.first_register_use != INVALID_NODE_ID
                && (loop_.first_call == INVALID_NODE_ID
                    || (used.first_register_use <= loop_.first_call && used.last_register_use > loop_.last_call))
            {
                loop_info.reload_hints.add_2(used.node, self.zone());
            }
            // If the node is not used, or used after the first call and before the
            // last call, keep it spilled across the back-edge.
            if used.first_register_use == INVALID_NODE_ID
                || (loop_.first_call != INVALID_NODE_ID
                    && used.first_register_use > loop_.first_call
                    && used.last_register_use <= loop_.last_call)
            {
                loop_info.spill_hints.add_2(used.node, self.zone());
            }
            let input_pair = inputs.index(i as usize);
            i = i.wrapping_add(1);
            input_pair.m().first = used.node;
            rt::new_at(input_pair.second.p(), InputLocation::new());
        }
        inputs
    }

    #[inline]
    pub unsafe fn mark_checkpoint_nodes_eager_deopt_info(
        &self,
        node: Ptr<NodeBase>,
        deopt_info: Ptr<EagerDeoptInfo>,
        loop_used_nodes: Ptr<LoopUsedNodes>,
        state: Ptr<ProcessingState>,
    ) {
        let use_id = node.id() as i32;
        if !deopt_info.has_input_locations() {
            let mut count: usize = 0;
            deopt_info.for_each_input::<ValueNode>({
                let count = count.p();
                move |_: Ptr<ValueNode>| {
                    *count.m() = (*count).wrapping_add(1);
                }
            });
            deopt_info.initialize_input_locations(self.compilation_info.zone(), count);
        }
        let mut input = deopt_info.input_locations();
        deopt_info.for_each_input::<ValueNode>({
            let input = input.p();
            move |node: Ptr<ValueNode>| {
                self.mark_use(node, use_id as u32, *input, loop_used_nodes);
                *input.m() = (*input).add(1);
            }
        });
        check_eq!(input, deopt_info.input_locations_end(), c"input == deopt_info->input_locations_end()");
    }

    #[inline]
    pub unsafe fn mark_checkpoint_nodes_lazy_deopt_info(
        &self,
        node: Ptr<NodeBase>,
        deopt_info: Ptr<LazyDeoptInfo>,
        loop_used_nodes: Ptr<LoopUsedNodes>,
        state: Ptr<ProcessingState>,
    ) {
        let use_id = node.id() as i32;
        if !deopt_info.has_input_locations() {
            let mut count: usize = 0;
            deopt_info.for_each_input::<ValueNode>({
                let count = count.p();
                move |_: Ptr<ValueNode>| {
                    *count.m() = (*count).wrapping_add(1);
                }
            });
            deopt_info.initialize_input_locations(self.compilation_info.zone(), count);
        }
        let mut input = deopt_info.input_locations();
        deopt_info.for_each_input::<ValueNode>({
            let input = input.p();
            move |node: Ptr<ValueNode>| {
                self.mark_use(node, use_id as u32, *input, loop_used_nodes);
                *input.m() = (*input).add(1);
            }
        });
        check_eq!(input, deopt_info.input_locations_end(), c"input == deopt_info->input_locations_end()");
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.compilation_info.zone() }
}

impl rt::Destroy for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeAndNextUseProcessor) { LiveRangeAndNextUseProcessor::destroy(&*this) }
}

pub trait MarkInputUses<T>: Sized {
    unsafe fn mark_input_uses(&self, node: Ptr<T>, state: Ptr<ProcessingState>);
}

rt::forward!(LiveRangeAndNextUseProcessor as MarkInputUses<JumpLoop>: mark_input_uses(&self, node: Ptr<JumpLoop>, state: Ptr<ProcessingState>) = Self::mark_input_uses_jump_loop);
rt::forward!(LiveRangeAndNextUseProcessor as MarkInputUses<Jump>: mark_input_uses(&self, node: Ptr<Jump>, state: Ptr<ProcessingState>) = Self::mark_input_uses_jump);
rt::forward!(LiveRangeAndNextUseProcessor as MarkInputUses<CheckpointedJump>: mark_input_uses(&self, node: Ptr<CheckpointedJump>, state: Ptr<ProcessingState>) = Self::mark_input_uses_checkpointed_jump);
