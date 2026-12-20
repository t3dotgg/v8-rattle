// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-optimizer.cc, src/maglev/maglev-graph-optimizer.h

use crate::builtin_definitions::builtin;
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::src::base::discriminated_union::DiscriminatedUnion_FrameType_93eb;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_dc16f;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::base::vector::{VectorOf_Vector_ValueNode_ptr_ref, Vector_ValueNode_ptr};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::common::globals::{is_sloppy, variable_mode};
use crate::src::common::operation::{Operation, operation};
use crate::src::common::scoped_modification::ScopedModification_NodeBase_ptr;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{
    BytecodeArrayRef, FeedbackCellRef, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef,
    OptionalHeapObjectRef_ArrowOperatorHelper, OptionalJSFunctionRef_ArrowOperatorHelper, SharedFunctionInfoRef, op_eq,
    op_ne,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::bits::IsPowerOfTwo_isize;
use crate::src::copies::base::logging::CmpNEImpl_EnsureTypeResult_ef6b;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_KnownNodeAspects_Deleter;
use crate::src::copies::lib::__optional::comparison::{op_ge_isize_i32_0, op_le_isize_i32_0, op_lt_isize_i32_0};
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_PendingSplice_a3966, __Cr_optional_PendingSplice_15152, optional_Float64,
    optional_NodeType, optional_OpProperties, optional_ProcessResult, optional_Range, optional_bool, optional_isize,
    optional_u32,
};
use crate::src::copies::lib::__utility::swap::{swap_ZoneVector_Node_ptr, swap_ZoneVector_pair_i32_Node_ptr};
use crate::src::copies::lib::initializer_list::initializer_list_ValueNode_ptr;
use crate::src::copies::lib::map::{
    __map_iterator_d93b, map_ValueNode_ptr_2be6, op_eq___map_iterator_d93b_ref, op_ne___map_iterator_d93b_ref,
};
use crate::src::copies::lib::tuple::{
    get_0_DeoptFrame_ptr_Register_i32, get_1_DeoptFrame_ptr_Register_i32, get_2_DeoptFrame_ptr_Register_i32,
    tuple_DeoptFrame_ptr_Register_i32,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{
    CatchBlockDetails, MaglevCallSiteInfo, MaglevCallerDetails, MaglevGraphBuilder,
};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, PrintNodeLabel};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    InterpreterFrameState, LoopEffects, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertCondition,
    AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType,
    BasicBlockRef, BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode, BranchIfFloat64Compare,
    BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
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
    ConstructForwardVarargs, ConstructWithSpread, ControlNode, ConvertHoleToUndefined, ConvertReceiver,
    CreateArrayLiteral, CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral,
    CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak,
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo,
    EnsureWritableFastElements, ExceptionHandlerInfo, ExtendPropertiesBackingStore, FastCreateClosure, Float64Abs,
    Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate,
    Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate,
    Float64Round, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract,
    Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext,
    ForInPrepare, FromConstantToBool, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister,
    GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor,
    GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual,
    GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate,
    GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation, Input,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, IsConstantNode, Jump,
    JumpLoop, LazyDeoptInfo, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer,
    LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement,
    LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal,
    LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NodeTMixin_8185, NumberToString, ObjectIsArray, Opcode, Phi, ProcessWasmArgument, PropertyKey,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return,
    ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayElementT_8af5, StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3,
    StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal,
    StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement,
    StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier,
    StringAt, StringConcat, StringEqual, StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice,
    StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf,
    TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, Throw_Function, ToBoolean, ToBooleanLogicalNot,
    ToName, ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, UseRepresentation, ValueNode, ValueRepresentation,
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call, VarargsNodeTMixin_4_b56e, VirtualObject, VirtualObjectList,
    WeakMapPrototypeGet, assert_condition, deopt_frame_frame_type, float64_round_kind, number_conversion_mode, opcode,
    tribool, use_representation, value_representation,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_ZoneCompactSet_MapRef, KnownNodeAspects, NodeInfo, NodeInfo_AlternativeNodes, ensure_type_result,
};
use crate::src::maglev::maglev_node_type::{NodeType, NodeTypeIs, node_type, node_type_is_variant};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{
    BasicBlockPosition, CallArguments, MaglevReducer_MaglevGraphOptimizer,
    MaglevReducer_MaglevGraphOptimizer_EagerDeoptFrameScope, MaglevReducer_MaglevGraphOptimizer_LazyDeoptFrameScope,
    MaglevReducer_MaglevGraphOptimizer_PendingSplice, MaybeReduceResult, ReduceResult, SubgraphBase_56a2,
    SubgraphBase_56a2_Label,
};
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer, trace_color};
use crate::src::numbers::conversions::IsSmiDouble;
use crate::src::objects::elements_kind::IsRabGsabTypedArrayElementsKind;
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    FIRST_JS_FUNCTION_TYPE, FIRST_JS_RECEIVER_TYPE, LAST_JS_FUNCTION_TYPE, LAST_JS_RECEIVER_TYPE,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{PropertyConstness, property_constness};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::root_index;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneMap_ValueNode_ptr_Range, ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr, ZoneVector_Identity_ptr,
    ZoneVector_pair_i32_Node_ptr, internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_61005,
};
use std::mem::offset_of;

// The scope's captured nodes become inputs of the cloned deopt frame, so they
// need a deopt use each. Without it, reducing the current node can drop their
// last regular use, letting dead node sweeping remove a node that the frame
// still references.
pub unsafe fn AddDeoptUseToScopeData(
    data: *const DiscriminatedUnion_FrameType_93eb,
    virtual_objects: *const VirtualObjectList,
) {
    match DiscriminatedUnion_FrameType_93eb::tag(data) {
        deopt_frame_frame_type::kInterpretedFrame | deopt_frame_frame_type::kInlinedArgumentsFrame => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        deopt_frame_frame_type::kConstructInvokeStubFrame => {
            ValueNode::AddDeoptUse(
                (*DiscriminatedUnion_FrameType_93eb::get_ConstructInvokeStubFrameData_const(data)).receiver,
                virtual_objects,
            );
            ValueNode::AddDeoptUse(
                (*DiscriminatedUnion_FrameType_93eb::get_ConstructInvokeStubFrameData_const(data)).context,
                virtual_objects,
            );
        }
        deopt_frame_frame_type::kBuiltinContinuationFrame => {
            ValueNode::AddDeoptUse(
                (*DiscriminatedUnion_FrameType_93eb::get_BuiltinContinuationFrameData_const(data)).context,
                virtual_objects,
            );
            let range_1: *const Vector_ValueNode_ptr =
                &raw const (*DiscriminatedUnion_FrameType_93eb::get_BuiltinContinuationFrameData_const(data))
                    .parameters;
            for node in rt::values((*range_1).begin(), (*range_1).end()) {
                ValueNode::AddDeoptUse(node, virtual_objects);
            }
        }
        _ => {}
    }
}

pub unsafe fn GetDeoptFrameForLazyDeoptHelper(
    zone: *mut Zone,
    scope: *mut MaglevReducer_MaglevGraphOptimizer_LazyDeoptFrameScope,
    parent: *mut DeoptFrame,
    virtual_objects: *const VirtualObjectList,
) -> *mut DeoptFrame {
    if scope.is_null() {
        return parent;
    }
    let mut new_parent = GetDeoptFrameForLazyDeoptHelper(
        zone,
        MaglevReducer_MaglevGraphOptimizer_LazyDeoptFrameScope::parent(scope),
        parent,
        virtual_objects,
    );
    AddDeoptUseToScopeData(MaglevReducer_MaglevGraphOptimizer_LazyDeoptFrameScope::data(scope), virtual_objects);
    Zone::New_DeoptFrame_6636(
        zone,
        MaglevReducer_MaglevGraphOptimizer_LazyDeoptFrameScope::data(scope),
        &raw mut new_parent,
    )
}

impl MaglevGraphOptimizer {
    pub unsafe fn GetDeoptFrameForLazyDeopt(this: *mut Self, can_throw: bool) -> tuple_DeoptFrame_ptr_Register_i32 {
        rt::check!(
            NodeBase::properties(Self::current_node(this)).can_lazy_deopt(),
            V8_Fatal,
            c"current_node()->properties().can_lazy_deopt()"
        );
        let mut parts = LazyDeoptInfo::GetFrameForCloning(NodeBase::lazy_deopt_info(Self::current_node(this)));
        let frame: *mut *mut DeoptFrame = get_0_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_location: *mut Register = get_1_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_size: *mut i32 = get_2_DeoptFrame_ptr_Register_i32(&raw mut parts);
        if !MaglevReducer_MaglevGraphOptimizer::current_lazy_deopt_scope(&raw const (*this).reducer_).is_null() {
            *frame = GetDeoptFrameForLazyDeoptHelper(
                Graph::zone(Self::graph(this)),
                MaglevReducer_MaglevGraphOptimizer::current_lazy_deopt_scope(&raw const (*this).reducer_),
                *frame,
                &DeoptFrame::GetVirtualObjects(*frame),
            );
            *result_location = Register::virtual_accumulator();
            *result_size = 1;
        }
        tuple_DeoptFrame_ptr_Register_i32::new_23ed(*frame, *result_location, *result_size)
    }

    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame {
        rt::check!(Self::CanEagerDeopt(this), V8_Fatal, c"CanEagerDeopt()");
        let mut frame = DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo);
        let eager_scope = MaglevReducer_MaglevGraphOptimizer::current_eager_deopt_scope(&raw const (*this).reducer_);
        if !eager_scope.is_null() {
            let virtual_objects = DeoptFrame::GetVirtualObjects(frame);
            frame = GetDeoptFrameForLazyDeoptHelper(
                Graph::zone(Self::graph(this)),
                MaglevReducer_MaglevGraphOptimizer_EagerDeoptFrameScope::parent(eager_scope),
                frame,
                &raw const virtual_objects,
            );
            AddDeoptUseToScopeData(
                MaglevReducer_MaglevGraphOptimizer_EagerDeoptFrameScope::data(eager_scope),
                &raw const virtual_objects,
            );
            frame = Zone::New_DeoptFrame_6636(
                Graph::zone(Self::graph(this)),
                MaglevReducer_MaglevGraphOptimizer_EagerDeoptFrameScope::data(eager_scope),
                &raw mut frame,
            );
        }
        frame
    }
}

pub unsafe fn IsDoneWithValue_MaybeReduceResult(result: MaybeReduceResult) -> bool { result.IsDoneWithValue() }

pub unsafe fn IsDoneWithValue(node: *mut ValueNode) -> bool { !node.is_null() }

pub unsafe fn IsDoneWithAbort_MaybeReduceResult(result: MaybeReduceResult) -> bool { result.IsDoneWithAbort() }

pub unsafe fn IsDoneWithAbort(node: *mut ValueNode) -> bool { false }

pub unsafe fn Value_MaybeReduceResult(result: MaybeReduceResult) -> *mut ValueNode { result.value() }

pub unsafe fn Value(node: *mut ValueNode) -> *mut ValueNode { node }

pub unsafe fn AssertConditionFromOperation(op: Operation, is_unsigned: bool) -> AssertCondition {
    match op {
        operation::kEqual | operation::kStrictEqual => assert_condition::kEqual,
        operation::kLessThan => {
            if is_unsigned {
                assert_condition::kUnsignedLessThan
            } else {
                assert_condition::kLessThan
            }
        }
        operation::kLessThanOrEqual => {
            if is_unsigned {
                assert_condition::kUnsignedLessThanEqual
            } else {
                assert_condition::kLessThanEqual
            }
        }
        operation::kGreaterThan => {
            if is_unsigned {
                assert_condition::kUnsignedGreaterThan
            } else {
                assert_condition::kGreaterThan
            }
        }
        operation::kGreaterThanOrEqual => {
            if is_unsigned {
                assert_condition::kUnsignedGreaterThanEqual
            } else {
                assert_condition::kGreaterThanEqual
            }
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn TryFoldCompareWithRanges(condition: AssertCondition, r1: Range, r2: Range) -> optional_bool {
    match condition {
        assert_condition::kUnsignedLessThan
        | assert_condition::kUnsignedLessThanEqual
        | assert_condition::kUnsignedGreaterThan
        | assert_condition::kUnsignedGreaterThanEqual => {
            if !r1.IsUint32() || !r2.IsUint32() {
                return optional_bool::new();
            }
        }
        _ => {}
    }
    match condition {
        assert_condition::kLessThan | assert_condition::kUnsignedLessThan => {
            if r1.op_lt(r2) {
                return optional_bool::new_bool_0(true);
            }
            if r1.op_ge(r2) {
                return optional_bool::new_bool_0(false);
            }
        }
        assert_condition::kLessThanEqual | assert_condition::kUnsignedLessThanEqual => {
            if r1.op_le(r2) {
                return optional_bool::new_bool_0(true);
            }
            if r1.op_gt(r2) {
                return optional_bool::new_bool_0(false);
            }
        }
        assert_condition::kGreaterThan | assert_condition::kUnsignedGreaterThan => {
            if r1.op_gt(r2) {
                return optional_bool::new_bool_0(true);
            }
            if r1.op_le(r2) {
                return optional_bool::new_bool_0(false);
            }
        }
        assert_condition::kGreaterThanEqual | assert_condition::kUnsignedGreaterThanEqual => {
            if r1.op_ge(r2) {
                return optional_bool::new_bool_0(true);
            }
            if r1.op_lt(r2) {
                return optional_bool::new_bool_0(false);
            }
        }
        assert_condition::kEqual => {
            if r1.op_lt(r2) || r1.op_gt(r2) {
                return optional_bool::new_bool_0(false);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(&raw const r1))
                    == *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(&raw const r2))
            {
                return optional_bool::new_bool_0(true);
            }
        }
        assert_condition::kNotEqual => {
            if r1.op_lt(r2) || r1.op_gt(r2) {
                return optional_bool::new_bool_0(true);
            }
            if r1.is_constant()
                && r2.is_constant()
                && *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(&raw const r1))
                    == *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(&raw const r2))
            {
                return optional_bool::new_bool_0(false);
            }
        }
        _ => {}
    }
    optional_bool::new()
}

#[inline]
pub unsafe fn ValueRepresentationFromUse(repr: UseRepresentation) -> ValueRepresentation {
    match repr {
        use_representation::kTagged | use_representation::kTaggedForNumberToString => {
            return value_representation::kTagged;
        }
        use_representation::kInt32 | use_representation::kTruncatedInt32 => return value_representation::kInt32,
        use_representation::kUint32 => return value_representation::kUint32,
        use_representation::kFloat64 => return value_representation::kFloat64,
        use_representation::kHoleyFloat64 => return value_representation::kHoleyFloat64,
        use_representation::kNonTruncated => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Subgraph_MaglevGraphOptimizer {
    pub unsafe fn ctor(this: *mut Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, variable_count: i32) {
        *(this as *mut SubgraphBase_56a2) = SubgraphBase_56a2::new(
            reducer,
            MaglevCompilationUnit::NewDummy(
                MaglevReducer_MaglevGraphOptimizer::zone(reducer),
                MaglevCompilationInfo::toplevel_compilation_unit(Graph::compilation_info(
                    MaglevReducer_MaglevGraphOptimizer::graph(reducer),
                )),
                variable_count,
                0,
                0,
            ),
        );
        (*this).zone_ = MaglevReducer_MaglevGraphOptimizer::zone(reducer);
        (*this).blocks_ = internal_ZoneVector_BasicBlock_ptr_8d3f0::new((*this).zone_);
        (*this).saved_block_ = MaglevReducer_MaglevGraphOptimizer::current_block(reducer);
        (*this).saved_position_ = MaglevReducer_MaglevGraphOptimizer::current_block_position(reducer);
        (*this).saved_kna_ = MaglevReducer_MaglevGraphOptimizer::TakeKnownNodeAspects(reducer);
        (*this).parent_ = (*reducer).active_subgraph_;
        (*this).stashed_nodes_at_ = ZoneVector_pair_i32_Node_ptr::new((*this).zone_);
        (*this).stashed_nodes_at_end_ = internal_ZoneVector_Node_ptr_61005::new((*this).zone_);
        (*(*this).base.reducer_).active_subgraph_ = this;
        if (*this).parent_.is_null() {
            swap_ZoneVector_pair_i32_Node_ptr(
                &raw mut (*this).stashed_nodes_at_,
                &raw mut (*(*this).base.reducer_).new_nodes_at_,
            );
            swap_ZoneVector_Node_ptr(
                &raw mut (*this).stashed_nodes_at_end_,
                &raw mut (*(*this).base.reducer_).new_nodes_at_end_,
            );
        } else {
            MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
        }
        // Create entry block.
        let entry = Zone::New_BasicBlock_mutrtcvoid_Zone_ptr(
            MaglevReducer_MaglevGraphOptimizer::zone((*this).base.reducer_),
            &mut std::ptr::null_mut::<rt::c_void>(),
            &mut MaglevReducer_MaglevGraphOptimizer::zone((*this).base.reducer_),
        );
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const entry);
        MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, entry);
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, BasicBlockPosition::End());
        // Active KNA = clone of parent, so refinements inside the subgraph don't
        // leak back. Restored to parent_kna_ in the destructor.
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer_,
            KnownNodeAspects::Clone_((*this).saved_kna_.op_arrow()),
        );
        // We need to set a context, since this is unconditioned in the frame state.
        // It should never be used, since this will never be executed. Use a DeadValue
        // placeholder: frame-state bookkeeping can inspect it, but any attempt to
        // materialize or use it as a real operand hits UNREACHABLE.
        InterpreterFrameState::set(
            &raw mut (*this).base.variable_frame_,
            Register::current_context(),
            &raw mut (*Graph::GetDeadValue(MaglevReducer_MaglevGraphOptimizer::graph((*this).base.reducer_)))
                .base
                .base
                .base
                .base,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            // Pop self off the active-subgraph stack; parent_ is the enclosing subgraph.
            (*(*this).base.reducer_).active_subgraph_ = (*this).parent_;
            // A null exit block means every path through the subgraph ended abruptly
            // (deopt/throw), so there is no live exit to continue building from. Such a
            // subgraph is spliced in with a null exit and consumed as a truncating
            // splice.
            let exit_block = MaglevReducer_MaglevGraphOptimizer::current_block((*this).base.reducer_);
            let mut entry_block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(&raw mut (*this).blocks_, 0);
            // A live exit block may still hold new nodes the reducer buffered (e.g. a
            // constant-folded Select that emitted its taken arm inline); flush them into
            // the block before we inspect or splice it. An abrupt (null) exit already
            // flushed on its way out.
            if !exit_block.is_null() {
                MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
            }
            let is_empty: bool =
                entry_block == exit_block && internal_ZoneVector_Node_ptr_61005::empty(BasicBlock::nodes(entry_block));
            // Jumps `from` (which must be live and control-less) into this subgraph's
            // entry block.
            let connect = Subgraph_MaglevGraphOptimizer_dtor_Lambda { this_: this, entry_block: &raw mut entry_block };
            if !is_empty {
                if !(*this).parent_.is_null() {
                    // Nested subgraph: splice directly into the enclosing subgraph, which
                    // continues building from our exit.
                    Subgraph_MaglevGraphOptimizer_dtor_Lambda::call(&raw const connect, (*this).saved_block_);
                    internal_ZoneVector_BasicBlock_ptr_8d3f0::insert_6e33(
                        &raw mut (*(*this).parent_).blocks_,
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*(*this).parent_).blocks_),
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*this).blocks_),
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*this).blocks_),
                    );
                    MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, exit_block);
                    MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition(
                        (*this).base.reducer_,
                        BasicBlockPosition::End(),
                    );
                    break 'body;
                }
                if __Cr___optional_storage_base_PendingSplice_a3966::has_value(
                    &raw const (*(*this).base.reducer_).pending_splice_.base.base.base.base.base,
                ) {
                    // Sequential sibling within the same reduced node: chain onto the pending
                    // splice so it remains a single splice with one insertion point.
                    let pending: *mut MaglevReducer_MaglevGraphOptimizer_PendingSplice =
                        __Cr_optional_PendingSplice_15152::__Cr_op_deref_3b6c4(
                            &raw mut (*(*this).base.reducer_).pending_splice_,
                        );
                    Subgraph_MaglevGraphOptimizer_dtor_Lambda::call(&raw const connect, (*pending).exit);
                    internal_ZoneVector_BasicBlock_ptr_8d3f0::insert_6e33(
                        &raw mut (*pending).all_blocks,
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*pending).all_blocks),
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*this).blocks_),
                        internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*this).blocks_),
                    );
                    (*pending).exit = exit_block;
                } else {
                    {
                        let mut t_1 = rt::room!(internal_ZoneVector_BasicBlock_ptr_8d3f0);
                        MaglevReducer_MaglevGraphOptimizer::RecordPendingSplice(
                            (*this).base.reducer_,
                            entry_block,
                            exit_block,
                            {
                                internal_ZoneVector_BasicBlock_ptr_8d3f0::internal_ctor_ZoneVector_BasicBlock_ptr_ref_bbe78(&raw mut t_1, &raw const (*this).blocks_);
                                &raw mut t_1
                            },
                        );
                    }
                }
            }
            MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, (*this).saved_block_);
            MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, (*this).saved_position_);
            MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
                (*this).base.reducer_,
                unique_ptr_KnownNodeAspects_Deleter::new(&raw mut (*this).saved_kna_),
            );
            if (*this).parent_.is_null() {
                swap_ZoneVector_pair_i32_Node_ptr(
                    &raw mut (*this).stashed_nodes_at_,
                    &raw mut (*(*this).base.reducer_).new_nodes_at_,
                );
                swap_ZoneVector_Node_ptr(
                    &raw mut (*this).stashed_nodes_at_end_,
                    &raw mut (*(*this).base.reducer_).new_nodes_at_end_,
                );
                if !is_empty {
                    MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
                }
            }
        }
        unique_ptr_KnownNodeAspects_Deleter::dtor(&raw mut (*this).saved_kna_);
        SubgraphBase_56a2::dtor(this as *mut SubgraphBase_56a2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subgraph_MaglevGraphOptimizer_dtor_Lambda {
    pub this_: *mut Subgraph_MaglevGraphOptimizer,
    pub entry_block: *mut *mut BasicBlock,
}

impl Subgraph_MaglevGraphOptimizer_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, from: *mut BasicBlock) {
        let mut jump_ref = Zone::New_BasicBlockRef((*(*this).this_).zone_);
        let jump = NodeBase::New_Jump_BasicBlockRef_ptr_ref((*(*this).this_).zone_, 0, &raw mut jump_ref);
        BasicBlockRef::Bind(jump_ref, *(*this).entry_block);
        NodeBase::set_owner(&raw mut (*jump).base.base.base.base.base.base, from);
        BasicBlock::set_control_node(from, &raw mut (*jump).base.base.base.base.base);
        BasicBlock::set_predecessor(*(*this).entry_block, from);
    }
}

impl Subgraph_MaglevGraphOptimizer {
    pub unsafe fn MergeIntoLabel(this: *mut Self, label: *mut SubgraphBase_56a2_Label, predecessor: *mut BasicBlock) {
        // Borrow active KNA into variable_frame_ so the merge sees it.
        InterpreterFrameState::set_known_node_aspects(
            &raw mut (*this).base.variable_frame_,
            MaglevReducer_MaglevGraphOptimizer::TakeKnownNodeAspects((*this).base.reducer_),
        );
        if (*label).variable_merge_state_.is_null() {
            (*label).variable_merge_state_ = MergePointInterpreterFrameState::New(
                (*this).base.dummy_unit_,
                &raw const (*this).base.variable_frame_,
                0,
                SubgraphBase_56a2_Label::predecessor_count(label),
                predecessor,
                (*label).variable_liveness_,
                ContextScopeInfo::new_nullopt_t(nullopt),
            );
        } else {
            MergePointInterpreterFrameState::Merge(
                (*label).variable_merge_state_,
                MaglevReducer_MaglevGraphOptimizer::graph((*this).base.reducer_),
                MaglevReducer_MaglevGraphOptimizer::is_tracing((*this).base.reducer_),
                (*this).base.dummy_unit_,
                &raw mut (*this).base.variable_frame_,
                predecessor,
                ContextScopeInfo::new_nullopt_t(nullopt),
            );
        }
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer_,
            InterpreterFrameState::TakeKnownNodeAspects(&raw mut (*this).base.variable_frame_),
        );
    }

    pub unsafe fn Goto(this: *mut Self, label: *mut SubgraphBase_56a2_Label) {
        let prev = MaglevReducer_MaglevGraphOptimizer::current_block((*this).base.reducer_);
        rt::check!(
            !MaglevReducer_MaglevGraphOptimizer::AddNewControlNode_Jump_BasicBlockRef_ptr(
                (*this).base.reducer_,
                initializer_list_ValueNode_ptr::new(),
                &mut SubgraphBase_56a2_Label::ref_(label)
            )
            .base
            .IsDoneWithAbort(),
            V8_Fatal,
            c"!reducer_->AddNewControlNode<Jump>( {}, label->ref()) .IsDoneWithAbort()"
        );
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
        Self::MergeIntoLabel(this, label, prev);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(
            (*this).base.reducer_,
            std::ptr::null_mut::<BasicBlock>(),
        );
    }

    pub unsafe fn Bind(this: *mut Self, label: *mut SubgraphBase_56a2_Label) {
        rt::check!(!(*label).variable_merge_state_.is_null(), V8_Fatal, c"(label->variable_merge_state_) != nullptr");
        let mut merge_state = (*label).variable_merge_state_;
        (*label).variable_merge_state_ = std::ptr::null_mut::<MergePointInterpreterFrameState>();
        // Materialize the merge block and stitch up Phis.
        let block = Zone::New_BasicBlock_ece2((*this).zone_, &raw mut merge_state, &raw mut (*this).zone_);
        BasicBlockRef::Bind(&raw mut (*label).ref_, block);
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const block);
        MergePointInterpreterFrameState::InitializeWithBasicBlock(merge_state, block);
        // Pull merged frame state + cloned KNA into variable_frame_, then move the
        // cloned KNA onto the reducer as the active aspects while preserving
        // merge_state's unpolluted KNA for RecomputeKnownNodeAspectsProcessor when it
        // later walks the spliced blocks.
        InterpreterFrameState::CopyFrom(
            &raw mut (*this).base.variable_frame_,
            (*this).base.dummy_unit_,
            merge_state,
            true,
        );
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            (*this).base.reducer_,
            InterpreterFrameState::TakeKnownNodeAspects(&raw mut (*this).base.variable_frame_),
        );
        // Set predecessor IDs on the predecessor blocks' control nodes.
        if (*label).predecessor_count_ > 1 {
            let mut p: i32 = 0;
            while p < (*label).predecessor_count_ {
                BasicBlock::set_predecessor_id(MergePointInterpreterFrameState::predecessor_at(merge_state, p), p);
                p = p.wrapping_add(1);
            }
        }
        MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, block);
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, BasicBlockPosition::End());
    }

    pub unsafe fn GotoIfImpl_BranchIfFloat64Compare_Operation(
        this: *mut Self,
        jump_target: *mut SubgraphBase_56a2_Label,
        jump_on_true: bool,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        let prev = MaglevReducer_MaglevGraphOptimizer::current_block((*this).base.reducer_);
        let fallthrough =
            Zone::New_BasicBlock_2fc7((*this).zone_, &mut std::ptr::null_mut::<rt::c_void>(), &raw mut (*this).zone_);
        let fallthrough_ref = Zone::New_BasicBlockRef((*this).zone_);
        let mut true_ref: *mut BasicBlockRef =
            if jump_on_true { SubgraphBase_56a2_Label::ref_(jump_target) } else { fallthrough_ref };
        let mut false_ref: *mut BasicBlockRef =
            if jump_on_true { fallthrough_ref } else { SubgraphBase_56a2_Label::ref_(jump_target) };
        let r = MaglevReducer_MaglevGraphOptimizer::AddNewControlNode_368a(
            (*this).base.reducer_,
            control_inputs,
            args,
            &raw mut true_ref,
            &raw mut false_ref,
        );
        if r.base.IsDoneWithAbort() {
            return r;
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
        BasicBlockRef::Bind(fallthrough_ref, fallthrough);
        BasicBlock::set_predecessor(fallthrough, prev);
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const fallthrough);
        Self::MergeIntoLabel(this, jump_target, prev);
        MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, fallthrough);
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, BasicBlockPosition::End());
        ReduceResult::Done()
    }

    pub unsafe fn GotoIfImpl_c7db(
        this: *mut Self,
        jump_target: *mut SubgraphBase_56a2_Label,
        jump_on_true: bool,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        let prev = MaglevReducer_MaglevGraphOptimizer::current_block((*this).base.reducer_);
        let fallthrough =
            Zone::New_BasicBlock_2fc7((*this).zone_, &mut std::ptr::null_mut::<rt::c_void>(), &raw mut (*this).zone_);
        let fallthrough_ref = Zone::New_BasicBlockRef((*this).zone_);
        let mut true_ref: *mut BasicBlockRef =
            if jump_on_true { SubgraphBase_56a2_Label::ref_(jump_target) } else { fallthrough_ref };
        let mut false_ref: *mut BasicBlockRef =
            if jump_on_true { fallthrough_ref } else { SubgraphBase_56a2_Label::ref_(jump_target) };
        let r = MaglevReducer_MaglevGraphOptimizer::AddNewControlNode_0c3e(
            (*this).base.reducer_,
            control_inputs,
            args,
            &raw mut true_ref,
            &raw mut false_ref,
        );
        if r.base.IsDoneWithAbort() {
            return r;
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
        BasicBlockRef::Bind(fallthrough_ref, fallthrough);
        BasicBlock::set_predecessor(fallthrough, prev);
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const fallthrough);
        Self::MergeIntoLabel(this, jump_target, prev);
        MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, fallthrough);
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, BasicBlockPosition::End());
        ReduceResult::Done()
    }

    pub unsafe fn GotoIfImpl_7473(
        this: *mut Self,
        jump_target: *mut SubgraphBase_56a2_Label,
        jump_on_true: bool,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        let prev = MaglevReducer_MaglevGraphOptimizer::current_block((*this).base.reducer_);
        let fallthrough =
            Zone::New_BasicBlock_2fc7((*this).zone_, &mut std::ptr::null_mut::<rt::c_void>(), &raw mut (*this).zone_);
        let fallthrough_ref = Zone::New_BasicBlockRef((*this).zone_);
        let mut true_ref: *mut BasicBlockRef =
            if jump_on_true { SubgraphBase_56a2_Label::ref_(jump_target) } else { fallthrough_ref };
        let mut false_ref: *mut BasicBlockRef =
            if jump_on_true { fallthrough_ref } else { SubgraphBase_56a2_Label::ref_(jump_target) };
        let r = MaglevReducer_MaglevGraphOptimizer::AddNewControlNode_c98b(
            (*this).base.reducer_,
            control_inputs,
            args,
            &raw mut true_ref,
            &raw mut false_ref,
        );
        if r.base.IsDoneWithAbort() {
            return r;
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock((*this).base.reducer_);
        BasicBlockRef::Bind(fallthrough_ref, fallthrough);
        BasicBlock::set_predecessor(fallthrough, prev);
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).blocks_, &raw const fallthrough);
        Self::MergeIntoLabel(this, jump_target, prev);
        MaglevReducer_MaglevGraphOptimizer::set_current_block((*this).base.reducer_, fallthrough);
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition((*this).base.reducer_, BasicBlockPosition::End());
        ReduceResult::Done()
    }

    pub unsafe fn GotoIfTrue_BranchIfFloat64Compare_Operation(
        this: *mut Self,
        true_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_BranchIfFloat64Compare_Operation(this, true_target, true, control_inputs, args)
    }

    pub unsafe fn GotoIfTrue_d24e(
        this: *mut Self,
        true_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_c7db(this, true_target, true, control_inputs, args)
    }

    pub unsafe fn GotoIfTrue_ea00(
        this: *mut Self,
        true_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_7473(this, true_target, true, control_inputs, args)
    }

    pub unsafe fn GotoIfFalse_BranchIfFloat64Compare_Operation(
        this: *mut Self,
        false_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_BranchIfFloat64Compare_Operation(this, false_target, false, control_inputs, args)
    }

    pub unsafe fn GotoIfFalse_65a7(
        this: *mut Self,
        false_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_c7db(this, false_target, false, control_inputs, args)
    }

    pub unsafe fn GotoIfFalse_ae90(
        this: *mut Self,
        false_target: *mut SubgraphBase_56a2_Label,
        control_inputs: initializer_list_ValueNode_ptr,
        args: *mut Operation,
    ) -> ReduceResult {
        Self::GotoIfImpl_7473(this, false_target, false, control_inputs, args)
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn ctor(
        this: *mut Self,
        graph: *mut Graph,
        kna_processor: *mut RecomputeKnownNodeAspectsProcessor,
        ranges: *mut NodeRanges,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ctor(
            &raw mut (*this).reducer_,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).kna_processor_ = kna_processor;
        (*this).ranges_ = ranges;
        (*this).loop_depth_ = 0;
        ZoneMap_ValueNode_ptr_Range::ctor(&raw mut (*this).block_range_refinements_, Graph::zone(graph));
        (*this).removed_identities_ = ZoneVector_Identity_ptr::new(Graph::zone(graph));
    }

    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        // Only drop the Identity's forwarding use when nothing references it
        // anymore, otherwise the unwrapped node would be left without a use and
        // could be swept by dead node elimination.
        for identity in rt::values(
            ZoneVector_Identity_ptr::begin(&raw mut (*this).removed_identities_),
            ZoneVector_Identity_ptr::end(&raw mut (*this).removed_identities_),
        ) {
            if ValueNode::is_used(&raw const (*identity).base.base.base.base) {
                continue;
            }
            ValueNode::remove_use(NodeBase::input_node(&raw mut (*identity).base.base.base.base.base.base, 0));
        }
        ZoneVector_Identity_ptr::clear(&raw mut (*this).removed_identities_);
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(olivf): Support allocation folding across control flow.
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(&raw mut (*this).reducer_, block);
        // TODO(victorgomes): Consider propagating refinements downstream the control
        // flow graph.
        map_ValueNode_ptr_2be6::clear(&raw mut (*this).block_range_refinements_.base);
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_u32(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                        TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kYellow),
                        c"Entering block b".as_ptr() as *const [i8; 17],
                    ),
                    BasicBlock::id(block),
                )
            };
        }
        if BasicBlock::is_loop(block) {
            (*this).loop_depth_ = (*this).loop_depth_.wrapping_add(1);
        }
        block_process_result::kContinue
    }

    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    pub unsafe fn PreProcessNode_Node_ptr(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_PrintNode(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_34f55(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6eb97(
                                TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkCyan),
                                c"Processing ".as_ptr() as *const [i8; 12],
                            ),
                            &PrintNodeLabel::new(node as *const NodeBase),
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                )
            };
        }
        MaglevReducer_MaglevGraphOptimizer::ResetPeriodThrowingNode(&raw mut (*this).reducer_);
        if MaglevReducer_MaglevGraphOptimizer::has_graph_labeller(&raw const (*this).reducer_) {
            MaglevReducer_MaglevGraphOptimizer::SetCurrentProvenance(
                &raw mut (*this).reducer_,
                *MaglevGraphLabeller::GetNodeProvenance(
                    MaglevReducer_MaglevGraphOptimizer::graph_labeller(&raw const (*this).reducer_),
                    Self::current_node(this),
                ),
            );
        }
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition(
            &raw mut (*this).reducer_,
            BasicBlockPosition::At(ProcessingState::node_index(state)),
        );
    }

    pub unsafe fn PostProcessNode_Node_ptr(this: *mut Self, node: *mut Node) {
        let allocation_block = NodeBase::TryCast_AllocationBlock(node as *mut NodeBase);
        if !allocation_block.is_null() {
            // This allocation is now the most recent young allocation, so it is the
            // only block that subsequent allocations may be folded into.
            MaglevReducer_MaglevGraphOptimizer::SetCurrentAllocationBlock(&raw mut (*this).reducer_, allocation_block);
        } else if NodeBase::properties(node as *const NodeBase).can_allocate()
            || NodeBase::properties(node as *const NodeBase).can_deopt()
            || NodeBase::properties(node as *const NodeBase).can_throw()
        {
            MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
        }
    }

    pub unsafe fn PreProcessNode(this: *mut Self, phi: *mut Phi, state: *const ProcessingState) {
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_PrintNode(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_34f55(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6eb97(
                                TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkCyan),
                                c"Processing ".as_ptr() as *const [i8; 12],
                            ),
                            &PrintNodeLabel::new(&raw const (*phi).base.base),
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    &PrintNode::new(&raw const (*phi).base.base, false, false),
                )
            };
        }
    }

    pub unsafe fn PostProcessNode(this: *mut Self, p1: *mut Phi) {}

    pub unsafe fn PreProcessNode_ControlNode_ptr(
        this: *mut Self,
        node: *mut ControlNode,
        state: *const ProcessingState,
    ) {
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition(&raw mut (*this).reducer_, BasicBlockPosition::End());
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_PrintNode(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_34f55(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6eb97(
                                TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkCyan),
                                c"Processing ".as_ptr() as *const [i8; 12],
                            ),
                            &PrintNodeLabel::new(node as *const NodeBase),
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                )
            };
        }
    }

    pub unsafe fn PostProcessNode_ControlNode_ptr(this: *mut Self, p1: *mut ControlNode) {}

    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker {
        MaglevReducer_MaglevGraphOptimizer::broker(&raw const (*this).reducer_)
    }

    pub unsafe fn GetRange(this: *mut Self, node: *mut ValueNode) -> optional_Range {
        if (*this).ranges_.is_null() {
            return optional_Range::new();
        }
        let range = NodeRanges::Get(
            (*this).ranges_,
            MaglevReducer_MaglevGraphOptimizer::current_block(&raw const (*this).reducer_),
            node,
        );
        let it = map_ValueNode_ptr_2be6::find(&raw mut (*this).block_range_refinements_.base, &raw const node);
        if op_eq___map_iterator_d93b_ref(
            it,
            map_ValueNode_ptr_2be6::end(&raw mut (*this).block_range_refinements_.base),
        ) {
            return optional_Range::new_Range_0(range);
        }
        let refined = Range::Intersect(range, (*__map_iterator_d93b::op_arrow(&raw const it)).second);
        optional_Range::new_Range_ref_0(if refined.is_empty() { range } else { refined })
    }

    pub unsafe fn RecordBoundsCheckRefinement(
        this: *mut Self,
        condition: AssertCondition,
        index: *mut ValueNode,
        length: *mut ValueNode,
    ) {
        if condition != assert_condition::kUnsignedLessThan {
            return;
        }
        if (*this).ranges_.is_null() {
            return;
        }
        if IsConstantNode(NodeBase::opcode(&raw const (*index).base.base)) {
            return;
        }
        let length_range = NodeRanges::Get(
            (*this).ranges_,
            MaglevReducer_MaglevGraphOptimizer::current_block(&raw const (*this).reducer_),
            length,
        );
        if !length_range.IsInt32() {
            return;
        }
        let mut min = Range::min(&raw const length_range);
        let mut max = Range::max(&raw const length_range);
        if optional_isize::value_or_i32(&raw const min, &mut -1) < 0
            || optional_isize::value_or_i32(&raw const max, &mut 0) < 1
        {
            return;
        }
        if !min.to_bool()
            || !max.to_bool()
            || *optional_isize::__Cr_op_deref_fbba5(&raw mut min) < 0
            || *optional_isize::__Cr_op_deref_fbba5(&raw mut max) < 1
        {
            return;
        }
        let mut refined = Range::new_isize(0, (*optional_isize::__Cr_op_deref_fbba5(&raw mut max)).wrapping_sub(1));
        let it = map_ValueNode_ptr_2be6::find(&raw mut (*this).block_range_refinements_.base, &raw const index);
        if op_ne___map_iterator_d93b_ref(
            it,
            map_ValueNode_ptr_2be6::end(&raw mut (*this).block_range_refinements_.base),
        ) {
            let narrower = Range::Intersect((*__map_iterator_d93b::op_arrow(&raw const it)).second, refined);
            if !narrower.is_empty() {
                refined = narrower;
            }
        }
        map_ValueNode_ptr_2be6::insert_or_assign_Range_ref(
            &raw mut (*this).block_range_refinements_.base,
            &raw const index,
            &raw mut refined,
        );
    }

    pub unsafe fn IsRangeLessEqual(this: *mut Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        if (*this).ranges_.is_null() {
            return false;
        }
        NodeRanges::IsLessEqualConstraint(
            (*this).ranges_,
            MaglevReducer_MaglevGraphOptimizer::current_block(&raw const (*this).reducer_),
            lhs,
            rhs,
        )
    }

    pub unsafe fn OverwriteWith(this: *mut Self, opcode: Opcode) -> ProcessResult {
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_Opcode(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a01b7(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_b0744(
                                TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                                c"Overwriting ".as_ptr() as *const [i8; 13],
                            ),
                            &PrintNodeLabel::new(Self::current_node(this)),
                        ),
                        c" with ".as_ptr() as *const [i8; 7],
                    ),
                    opcode,
                )
            };
        }
        NodeBase::OverwriteWith(Self::current_node(this), opcode, optional_OpProperties::new(nullopt));
        // Since we've changed the type of the node, we need to trigger a revisit,
        // otherwise the next processors would see a stale static type for this node
        // and will thus wrongly treat it as a node of the old type instead of the new
        // one.
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        if MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(&raw const (*this).reducer_) {
            if Self::is_tracing(this) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6aff1(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Splicing subgraph into ".as_ptr() as *const [i8; 24],
                        ),
                        &PrintNodeLabel::new(Self::current_node(this)),
                    )
                };
            }
        }
        if NodeBase::properties(Self::current_node(this)).can_throw() {
            // Merge the throwing-edge known-node-aspects into the catch handler, which
            // may still be reachable via other throwing nodes. But only keep it
            // reachable through this reduction if a node emitted while lowering can
            // still throw to it (e.g. lowering to `if (c) { throw } return Bar`).
            // Otherwise it is now dead and must not be force-kept reachable.
            RecomputeKnownNodeAspectsProcessor::ProcessThrowingNode(
                (*this).kna_processor_,
                Self::current_node(this),
                MaglevReducer_MaglevGraphOptimizer::period_added_throwing_node(&raw const (*this).reducer_),
            );
        }
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_4, Tracer);
                rt::large_temp!(t_3, TraceLogger);
                TraceLogger::ctor(t_3.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_4.p(), &raw const (*this).reducer_);
                    t_4.live()
                });
                TraceLogger::op_shl_PrintNode(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_34f55(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a01b7(
                                TraceLogger::op_shl_PrintNodeLabel(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                                        TraceLogger::op_shl_TraceColor(t_3.live(), trace_color::kDarkGreen),
                                        c"Replacing ".as_ptr() as *const [i8; 11],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*current_value).base.base),
                                ),
                                c" with ".as_ptr() as *const [i8; 7],
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    &PrintNode::new(&raw const (*node).base.base, false, false),
                )
            };
        }
        // Automatically convert node to the same representation of current_node.
        let result = MaglevReducer_MaglevGraphOptimizer::ConvertInputTo_0(
            &raw mut (*this).reducer_,
            node,
            NodeBase::properties(&raw const (*current_value).base.base).value_representation(),
        );
        if result.base.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        NodeBase::OverwriteWithIdentityTo(&raw mut (*current_value).base.base, result.base.value());
        process_result::kRemove
    }

    pub unsafe fn ReplaceWith_Int32Add(this: *mut Self, inputs: initializer_list_ValueNode_ptr) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32Add(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32Add_bde1(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_Int32BitwiseAnd(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32BitwiseAnd(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32BitwiseAnd_a9bb(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_Int32Decrement(this: *mut Self, inputs: initializer_list_ValueNode_ptr) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32Decrement(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32Decrement_9655(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_Int32Increment(this: *mut Self, inputs: initializer_list_ValueNode_ptr) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32Increment(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32Increment_2c83(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_Int32Multiply(this: *mut Self, inputs: initializer_list_ValueNode_ptr) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32Multiply(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32Multiply_be45(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_Int32Subtract(this: *mut Self, inputs: initializer_list_ValueNode_ptr) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_Int32Subtract(&raw mut (*current_value).base.base);
        let result = MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_Int32Subtract_539a(
            &raw mut (*this).reducer_,
            new_node,
            inputs,
        );
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_TruncateUint32ToInt32(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_TruncateUint32ToInt32(&raw mut (*current_value).base.base);
        let result =
            MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_c0a8(&raw mut (*this).reducer_, new_node, inputs);
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_UnsafeInt32ToUint32(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_UnsafeInt32ToUint32(&raw mut (*current_value).base.base);
        let result =
            MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_4934(&raw mut (*this).reducer_, new_node, inputs);
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn ReplaceWith_UnsafeSmiTagInt32(
        this: *mut Self,
        inputs: initializer_list_ValueNode_ptr,
    ) -> ProcessResult {
        rt::check!(
            !NodeBase::Cast_ValueNode(Self::current_node(this)).is_null(),
            V8_Fatal,
            c"current_node()->Cast<ValueNode>()"
        );
        let current_value = NodeBase::Cast_ValueNode(Self::current_node(this));
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                            c"Replacing ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*current_value).base.base),
                    ),
                    c" with a new node".as_ptr() as *const [i8; 17],
                )
            };
        }
        NodeBase::ClearInputs(&raw mut (*current_value).base.base);
        let new_node = NodeBase::OverwriteWith_UnsafeSmiTagInt32(&raw mut (*current_value).base.base);
        let result =
            MaglevReducer_MaglevGraphOptimizer::SetNodeInputs_cf4d(&raw mut (*this).reducer_, new_node, inputs);
        if result.base.IsDoneWithAbort() {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kUnknown);
        }
        process_result::kRevisit
    }

    pub unsafe fn RemoveCurrentNode(this: *mut Self) -> ProcessResult {
        NodeBase::ClearInputs(Self::current_node(this));
        process_result::kRemove
    }

    pub unsafe fn UnwrapInputs(this: *mut Self) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(Self::current_node(this)) {
            'next: {
                let input: *mut ValueNode = NodeBase::input(Self::current_node(this), i).node();
                if input.is_null() {
                    break 'next;
                }
                NodeBase::change_input(Self::current_node(this), i, ValueNode::UnwrapIdentitiesAndPhis(input));
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetConstantWithRepresentation(
        this: *mut Self,
        node: *mut ValueNode,
        use_repr: UseRepresentation,
        mut assumed_input_type: optional_NodeType,
    ) -> *mut ValueNode {
        match use_repr {
            use_representation::kInt32 | use_representation::kTruncatedInt32 => {
                let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(&raw mut (*this).reducer_, node);
                if cst.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                    return MaglevReducer_MaglevGraphOptimizer::GetInt32Constant(
                        &raw mut (*this).reducer_,
                        *optional_i32::value(&raw mut cst),
                    ) as *mut ValueNode;
                }
                std::ptr::null_mut::<ValueNode>()
            }
            use_representation::kFloat64 => {
                let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
                    &raw mut (*this).reducer_,
                    node,
                    *optional_NodeType::op_deref(&raw mut assumed_input_type),
                );
                if cst.base.base.base.base.base.has_value() {
                    return &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant_Float64(
                        &raw mut (*this).reducer_,
                        *optional_Float64::value(&raw mut cst),
                    ))
                    .base
                    .base
                    .base
                    .base;
                }
                std::ptr::null_mut::<ValueNode>()
            }
            use_representation::kHoleyFloat64 => {
                let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
                    &raw mut (*this).reducer_,
                    node,
                    *optional_NodeType::op_deref(&raw mut assumed_input_type),
                );
                if cst.base.base.base.base.base.has_value() {
                    return &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetHoleyFloat64Constant(
                        &raw mut (*this).reducer_,
                        *optional_Float64::value(&raw mut cst),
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

// Returns the type check that `alt` is guaranteed to have already performed
// on its tagged input node.
pub unsafe fn GuaranteedInputType(repr: UseRepresentation, alt: *mut ValueNode) -> NodeType {
    match repr {
        use_representation::kInt32 | use_representation::kFloat64 => return node_type::kNumber,
        use_representation::kHoleyFloat64 => return node_type::kNumberOrUndefined,
        use_representation::kTruncatedInt32 => {
            let t = NodeBase::TryCast_7415(&raw mut (*alt).base.base);
            if !t.is_null() {
                return TruncateCheckedNumberOrOddballToInt32::assumed_input_type(t);
            }
            let t = NodeBase::TryCast_ad80(&raw mut (*alt).base.base);
            if !t.is_null() {
                return TruncateUnsafeNumberOrOddballToInt32::assumed_input_type(t);
            }
            return node_type::kNumberOrOddball;
        }
        use_representation::kTagged
        | use_representation::kTaggedForNumberToString
        | use_representation::kUint32
        | use_representation::kNonTruncated => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl MaglevGraphOptimizer {
    pub unsafe fn CanReuseAlternative(
        this: *mut Self,
        node: *mut ValueNode,
        alt: *mut ValueNode,
        repr: UseRepresentation,
        mut assumed_input_type: optional_NodeType,
    ) -> bool {
        if !assumed_input_type.base.base.base.base.base.has_value() {
            return true;
        }
        // We cannot replace a stricter check with a weaker one, as subsequent
        // operations might rely on this node to deopt invalid inputs.
        MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            node,
            *optional_NodeType::op_deref(&raw mut assumed_input_type),
            std::ptr::null_mut::<NodeType>(),
        ) || NodeTypeIs(
            GuaranteedInputType(repr, alt),
            *optional_NodeType::op_deref(&raw mut assumed_input_type),
            node_type_is_variant::kAllowNone,
        )
    }

    pub unsafe fn GetUntaggedValueWithRepresentation(
        this: *mut Self,
        mut node: *mut ValueNode,
        use_repr: UseRepresentation,
        mut assumed_input_type: optional_NodeType,
    ) -> MaybeReduceResult {
        if ValueNode::value_representation(node) == ValueRepresentationFromUse(use_repr)
            && Self::CanReuseAlternative(this, node, node, use_repr, assumed_input_type)
        {
            return MaybeReduceResult::new_Node_ptr(node as *mut Node);
        }
        if NodeBase::Is_ReturnedValue(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, 0);
            return Self::GetUntaggedValueWithRepresentation(this, input, use_repr, assumed_input_type);
        }
        // We try getting constant before bailing out and/or calling the reducer,
        // since it does not emit a conversion node.
        let cst = Self::GetConstantWithRepresentation(this, node, use_repr, assumed_input_type);
        if !cst.is_null() {
            return MaybeReduceResult::new_Node_ptr(cst as *mut Node);
        }
        if ValueNode::is_tagged(node) {
            // Check if we already have a canonical conversion.
            let node_info =
                KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), node);
            let alternative = NodeInfo_AlternativeNodes::get(NodeInfo::alternative(node_info), use_repr);
            if !alternative.is_null()
                && Self::CanReuseAlternative(this, node, alternative, use_repr, assumed_input_type)
            {
                return MaybeReduceResult::new_Node_ptr(alternative as *mut Node);
            }
            // If `node` is itself tagging an untagged value, convert that value
            // directly instead of untagging the tagged result.
            if NodeBase::is_conversion(&raw const (*node).base.base) {
                return Self::GetUntaggedValueWithRepresentation(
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
        // current_node_ does not have a deopt info.
        if !Self::CanEagerDeopt(this) {
            return MaybeReduceResult::new();
        }
        if ValueNode::is_holey_float64(node)
            && assumed_input_type.base.base.base.base.base.has_value()
            && NodeTypeIs(
                *optional_NodeType::op_deref(&raw mut assumed_input_type),
                node_type::kNumberOrBoolean,
                node_type_is_variant::kAllowNone,
            )
        {
            let res = MaglevReducer_MaglevGraphOptimizer::GetFloat64ForToNumber(
                &raw mut (*this).reducer_,
                node,
                *optional_NodeType::op_deref(&raw mut assumed_input_type),
            )
            .base;
            if res.IsDoneWithAbort() {
                return ReduceResult::DoneWithAbort().base;
            }
            node = NodeBase::Cast_ValueNode(&raw mut (*res.value()).base.base);
        }
        match use_repr {
            use_representation::kInt32 => {
                MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, node, false).base
            }
            use_representation::kTruncatedInt32 => {
                MaglevReducer_MaglevGraphOptimizer::GetTruncatedInt32ForToNumber(
                    &raw mut (*this).reducer_,
                    node,
                    *optional_NodeType::op_deref(&raw mut assumed_input_type),
                )
                .base
            }
            use_representation::kFloat64 => {
                MaglevReducer_MaglevGraphOptimizer::GetFloat64ForToNumber(
                    &raw mut (*this).reducer_,
                    node,
                    *optional_NodeType::op_deref(&raw mut assumed_input_type),
                )
                .base
            }
            use_representation::kHoleyFloat64 => {
                MaglevReducer_MaglevGraphOptimizer::GetHoleyFloat64ForToNumber(
                    &raw mut (*this).reducer_,
                    node,
                    *optional_NodeType::op_deref(&raw mut assumed_input_type),
                )
                .base
            }
            _ => MaybeReduceResult::new(),
        }
    }

    pub unsafe fn TrySmiTag_UnsafeSmiTagInt32(this: *mut Self, input: Input) -> *mut ValueNode {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(&raw mut (*this).reducer_, input.node());
        if cst.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Smi::IsValid_i32(*optional_i32::value(&raw mut cst))
        {
            return &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetSmiConstant(
                &raw const (*this).reducer_,
                *optional_i32::value(&raw mut cst),
            ))
            .base
            .base
            .base
            .base;
        }
        let mut range = Self::GetRange(this, input.node());
        if optional_Range::to_bool(&raw const range) {
            if (*optional_Range::op_arrow(&raw mut range)).IsSmi() {
                return &raw mut (*MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_UnsafeSmiTagInt32(
                    &raw mut (*this).reducer_,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[input.node()] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ))
                .base
                .base
                .base
                .base;
            }
        }
        std::ptr::null_mut::<ValueNode>()
    }

    pub unsafe fn TrySmiTag_UnsafeSmiTagIntPtr(this: *mut Self, input: Input) -> *mut ValueNode {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(&raw mut (*this).reducer_, input.node());
        if cst.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Smi::IsValid_i32(*optional_i32::value(&raw mut cst))
        {
            return &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetSmiConstant(
                &raw const (*this).reducer_,
                *optional_i32::value(&raw mut cst),
            ))
            .base
            .base
            .base
            .base;
        }
        let mut range = Self::GetRange(this, input.node());
        if optional_Range::to_bool(&raw const range) {
            if (*optional_Range::op_arrow(&raw mut range)).IsSmi() {
                return &raw mut (*MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_UnsafeSmiTagIntPtr(
                    &raw mut (*this).reducer_,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[input.node()] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ))
                .base
                .base
                .base
                .base;
            }
        }
        std::ptr::null_mut::<ValueNode>()
    }

    pub unsafe fn TrySmiTag_UnsafeSmiTagUint32(this: *mut Self, input: Input) -> *mut ValueNode {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(&raw mut (*this).reducer_, input.node());
        if cst.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && Smi::IsValid_i32(*optional_i32::value(&raw mut cst))
        {
            return &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetSmiConstant(
                &raw const (*this).reducer_,
                *optional_i32::value(&raw mut cst),
            ))
            .base
            .base
            .base
            .base;
        }
        let mut range = Self::GetRange(this, input.node());
        if optional_Range::to_bool(&raw const range) {
            if (*optional_Range::op_arrow(&raw mut range)).IsSmi() {
                return &raw mut (*MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_UnsafeSmiTagUint32(
                    &raw mut (*this).reducer_,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[input.node()] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ))
                .base
                .base
                .base
                .base;
            }
        }
        std::ptr::null_mut::<ValueNode>()
    }

    pub unsafe fn TryFoldInt32Operation_0(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_0_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_6(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_6_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_12(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32UnaryOperation_12(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_7(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_7_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_8(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_8_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_15(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32UnaryOperation_15(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_3(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_3_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_14(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32UnaryOperation_14(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_4(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_4_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_2(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_2_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_13(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32UnaryOperation_13(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_9(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_9_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_10(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_10_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldInt32Operation_11(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_11_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        rt::check!(
            NodeBase::Is_Uint32Constant(&raw const (*result.value()).base.base),
            V8_Fatal,
            c"result.value()->Is<Uint32Constant>()"
        );
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, result.value()))
    }

    pub unsafe fn TryFoldInt32Operation_1(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32BinaryOperation_1_ValueNode_ptr_ValueNode_ptr_3606(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let int32_result =
            MaglevReducer_MaglevGraphOptimizer::GetInt32(&raw mut (*this).reducer_, result.value(), false);
        if int32_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, int32_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_0(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_0_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_3(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_3_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_5(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_5_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_4(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_4_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_2(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_2_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_13(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64UnaryOperationForToNumber_13(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn TryFoldFloat64Operation_1(this: *mut Self, node: *mut ValueNode) -> optional_ProcessResult {
        let mut result = MaybeReduceResult::new();
        result = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64BinaryOperationForToNumber_1_ValueNode_ptr(
            &raw mut (*this).reducer_,
            node_type::kNumber,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if !result.IsDone() {
            return optional_ProcessResult::new();
        }
        if result.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        let float64_result = MaglevReducer_MaglevGraphOptimizer::GetFloat64(&raw mut (*this).reducer_, result.value());
        if float64_result.base.IsDoneWithAbort() {
            return optional_ProcessResult::new_ProcessResult_0(process_result::kTruncateBlock);
        }
        optional_ProcessResult::new_ProcessResult_0(Self::ReplaceWith(this, float64_result.base.value()))
    }

    pub unsafe fn FoldBranch(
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
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                    TraceLogger::op_shl_u32(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                            TraceLogger::op_shl_u32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_12d0b(
                                    TraceLogger::op_shl_PrintNodeLabel(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kGreen),
                                            c"Folding branch ".as_ptr() as *const [i8; 16],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*branch_node).base.base.base),
                                    ),
                                    c" to b".as_ptr() as *const [i8; 6],
                                ),
                                BasicBlock::id(target),
                            ),
                            c" (unreachable b".as_ptr() as *const [i8; 16],
                        ),
                        BasicBlock::id(unreachable_block),
                    ),
                    c")".as_ptr() as *const [i8; 2],
                )
            };
        }
        // Remove predecessor from unreachable block.
        if !BasicBlock::has_state(unreachable_block) {
            BasicBlock::set_predecessor(unreachable_block, std::ptr::null_mut::<BasicBlock>());
        } else {
            MergePointInterpreterFrameState::RemovePredecessorAt(BasicBlock::state(unreachable_block), 0);
        }
        // Update control node.
        let new_control_node = NodeBase::OverwriteWith_Jump(&raw mut (*branch_node).base.base.base);
        UnconditionalControlNode::set_target(&raw mut (*new_control_node).base.base.base.base, target);
        // Cache predecessor id from the target in the unconditional jump.
        let kPredecessorId: i32 = 0;
        UnconditionalControlNode::set_predecessor_id(&raw mut (*new_control_node).base.base.base.base, kPredecessorId);
        Graph::set_may_have_unreachable_blocks(
            MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_),
            true,
        );
        new_control_node
    }

    pub unsafe fn AbortBlock(this: *mut Self, block: *mut BasicBlock, reason: AbortReason) -> ProcessResult {
        BasicBlock::OverwriteControlWithAbort(block, reason);
        Graph::set_may_have_unreachable_blocks(
            MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_),
            true,
        );
        process_result::kRevisit
    }

    pub unsafe fn AttachExceptionHandlerInfo(this: *mut Self, node: *mut NodeBase) {
        let info = NodeBase::exception_handler_info(Self::current_node(this));
        if ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::new(ExceptionHandlerInfo::kLazyDeopt),
            );
        } else if !ExceptionHandlerInfo::HasExceptionHandler(info) {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::new(ExceptionHandlerInfo::kNoExceptionHandler),
            );
        } else {
            rt::new_at(
                NodeBase::exception_handler_info(node),
                ExceptionHandlerInfo::new_BasicBlock_ptr(
                    ExceptionHandlerInfo::catch_block(info),
                    ExceptionHandlerInfo::depth(info),
                ),
            );
        }
    }

    pub unsafe fn ProcessLoadContextSlot_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryGetConstantContextValue(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            LoadContextSlot::offset(node),
            LoadContextSlot::maybe_assigned(node),
            variable_mode::kVar,
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        let res = KnownNodeAspects::TryGetContextCachedValue(
            Self::known_node_aspects(this),
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            LoadContextSlot::offset(node),
            LoadContextSlot::maybe_assigned(node),
        );
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessLoadContextSlot_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryGetConstantContextValue(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            LoadContextSlotNoCells::offset(node),
            LoadContextSlotNoCells::maybe_assigned(node),
            variable_mode::kVar,
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        let res = KnownNodeAspects::TryGetContextCachedValue(
            Self::known_node_aspects(this),
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            LoadContextSlotNoCells::offset(node),
            LoadContextSlotNoCells::maybe_assigned(node),
        );
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitAssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitCheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.__Cr_to_bool_const_7d003() {
            if Smi::IsValid_i32(*optional_i32::value(&raw mut cst)) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, deoptimize_reason::kNotASmi);
        }
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if Range::Smi().contains(*optional_Range::op_deref(&raw mut range)) {
                return Self::RemoveCurrentNode(this);
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetUint32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::IsValid_u32(*optional_u32::value(&raw mut cst)) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, deoptimize_reason::kNotASmi);
        }
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if Range::Smi().contains(*optional_Range::op_deref(&raw mut range)) {
                return Self::RemoveCurrentNode(this);
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetIntPtrConstant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            if Smi::IsValid_isize(*optional_isize::__Cr_value_db83f(&raw mut cst)) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, deoptimize_reason::kNotASmi);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            if IsSmiDouble(Float64::get_scalar(optional_Float64::value(&raw mut cst))) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, deoptimize_reason::kNotASmi);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            if IsSmiDouble(Float64::get_scalar(optional_Float64::value(&raw mut cst))) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, deoptimize_reason::kNotASmi);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::EnsureType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kAnyHeapObject,
            deoptimize_reason::kSmi,
            std::ptr::null_mut::<NodeType>(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let lhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let rhs = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 1);
        let mut result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32Condition(
            &raw mut (*this).reducer_,
            CheckInt32Condition::condition(node),
            lhs,
            rhs,
        );
        if result.to_bool() {
            return Self::RemoveCheckOrDeopt(
                this,
                *optional_bool::__Cr_value_e195a(&raw mut result),
                CheckInt32Condition::deoptimize_reason(node),
            );
        }
        let r1 = Self::GetRange(this, lhs);
        let r2 = Self::GetRange(this, rhs);
        if optional_Range::to_bool(&raw const r1) && optional_Range::to_bool(&raw const r2) {
            let mut result = TryFoldCompareWithRanges(
                CheckInt32Condition::condition(node),
                *optional_Range::op_deref_const(&raw const r1),
                *optional_Range::op_deref_const(&raw const r2),
            );
            if result.to_bool() {
                return Self::RemoveCheckOrDeopt(
                    this,
                    *optional_bool::value_const(&raw const result),
                    CheckInt32Condition::deoptimize_reason(node),
                );
            }
            if CheckInt32Condition::condition(node) == assert_condition::kUnsignedLessThan
                && (*optional_Range::op_arrow_const(&raw const r1)).IsUint32()
                && (*optional_Range::op_arrow_const(&raw const r2)).IsUint32()
                && Self::IsRangeLessEqual(this, lhs, rhs)
            {
                return Self::RemoveCurrentNode(this);
            }
        }
        Self::RecordBoundsCheckRefinement(this, CheckInt32Condition::condition(node), lhs, rhs);
        process_result::kContinue
    }

    pub unsafe fn VisitCheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn ProcessCheckMaps_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        object_map: *mut ValueNode,
    ) -> ProcessResult {
        let object = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut merger = KnownMapsMerger_ZoneCompactSet_MapRef::new(
            Self::broker(this),
            MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
            CheckMaps::maps(node),
        );
        let result = MaglevReducer_MaglevGraphOptimizer::TryFoldCheckMaps_ZoneCompactSet_MapRef(
            &raw mut (*this).reducer_,
            object,
            object_map,
            CheckMaps::maps(node),
            &raw mut merger,
        );
        if result.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if result.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        let known_info =
            KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), object);
        CheckMaps::set_check_type(node, MaglevReducer_MaglevGraphOptimizer::GetCheckType(NodeInfo::type_(known_info)));
        if !KnownMapsMerger_ZoneCompactSet_MapRef::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kWrongValue);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessCheckMaps_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        object_map: *mut ValueNode,
    ) -> ProcessResult {
        let object = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut merger = KnownMapsMerger_ZoneCompactSet_MapRef::new(
            Self::broker(this),
            MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
            CheckMapsWithAlreadyLoadedMap::maps(node),
        );
        let result = MaglevReducer_MaglevGraphOptimizer::TryFoldCheckMaps_ZoneCompactSet_MapRef(
            &raw mut (*this).reducer_,
            object,
            object_map,
            CheckMapsWithAlreadyLoadedMap::maps(node),
            &raw mut merger,
        );
        if result.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if result.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        if !KnownMapsMerger_ZoneCompactSet_MapRef::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kWrongValue);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessCheckMaps_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        object_map: *mut ValueNode,
    ) -> ProcessResult {
        let object = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut merger = KnownMapsMerger_ZoneCompactSet_MapRef::new(
            Self::broker(this),
            MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
            CheckMapsWithMigration::maps(node),
        );
        let result = MaglevReducer_MaglevGraphOptimizer::TryFoldCheckMaps_ZoneCompactSet_MapRef(
            &raw mut (*this).reducer_,
            object,
            object_map,
            CheckMapsWithMigration::maps(node),
            &raw mut merger,
        );
        if result.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if result.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        let known_info =
            KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), object);
        CheckMapsWithMigration::set_check_type(
            node,
            MaglevReducer_MaglevGraphOptimizer::GetCheckType(NodeInfo::type_(known_info)),
        );
        if !KnownMapsMerger_ZoneCompactSet_MapRef::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kWrongValue);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessCheckMaps_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        object_map: *mut ValueNode,
    ) -> ProcessResult {
        let object = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut merger = KnownMapsMerger_ZoneCompactSet_MapRef::new(
            Self::broker(this),
            MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
            CheckMapsWithMigrationAndDeopt::maps(node),
        );
        let result = MaglevReducer_MaglevGraphOptimizer::TryFoldCheckMaps_ZoneCompactSet_MapRef(
            &raw mut (*this).reducer_,
            object,
            object_map,
            CheckMapsWithMigrationAndDeopt::maps(node),
            &raw mut merger,
        );
        if result.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if result.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        let known_info =
            KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), object);
        CheckMapsWithMigrationAndDeopt::set_check_type(
            node,
            MaglevReducer_MaglevGraphOptimizer::GetCheckType(NodeInfo::type_(known_info)),
        );
        if !KnownMapsMerger_ZoneCompactSet_MapRef::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::DeoptAndTruncate(this, deoptimize_reason::kWrongValue);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessCheckMaps_CheckMaps(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn VisitCheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitCheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessCheckMaps_CheckMapsWithMigrationAndDeopt(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn VisitCheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessCheckMaps_CheckMapsWithMigration(this, node, std::ptr::null_mut::<ValueNode>())
    }

    pub unsafe fn VisitCheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessCheckMaps_CheckMapsWithAlreadyLoadedMap(
            this,
            node,
            CheckMapsWithAlreadyLoadedMap::MapInput(node).node(),
        )
    }

    pub unsafe fn VisitCheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let res = MaglevReducer_MaglevGraphOptimizer::EnsureType(
            &raw mut (*this).reducer_,
            input,
            node_type::kJSReceiverOrNullOrUndefined,
            deoptimize_reason::kNotAJavaScriptObjectOrNullOrUndefined,
            std::ptr::null_mut::<NodeType>(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldCheckNotHole(
            &raw mut (*this).reducer_,
            CheckNotHole::ObjectInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckHoleyFloat64NotHoleOrUndefined(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
            &raw mut (*this).reducer_,
            input,
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            return Self::RemoveCheckOrDeopt(
                this,
                !(*optional_Float64::op_arrow(&raw mut cst)).is_undefined_or_hole_nan(),
                deoptimize_reason::kHoleOrUndefined,
            );
        }
        let res = MaglevReducer_MaglevGraphOptimizer::EnsureType(
            &raw mut (*this).reducer_,
            input,
            node_type::kNumber,
            deoptimize_reason::kHoleOrUndefined,
            std::ptr::null_mut::<NodeType>(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckSmi(this: *mut Self, node: *mut CheckSmi, state: *const ProcessingState) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kSmi,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kNumber,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kString,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kStringOrStringWrapper,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kStringOrOddball,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeTypeIs(
            MaglevReducer_MaglevGraphOptimizer::GetType(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            ),
            node_type::kSymbol,
            node_type_is_variant::kAllowNone,
        ) {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        let constant = NodeBase::TryCast_HeapConstant(&raw mut (*input).base.base);
        if !constant.is_null() {
            return Self::RemoveCheckOrDeopt(
                this,
                op_eq(HeapConstant::object(constant).base, CheckValue::value(node).base),
                CheckValue::deoptimize_reason(node),
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
        );
        if cst.__Cr_to_bool_const_7d003() {
            if *optional_i32::value(&raw mut cst) == CheckValueEqualsInt32::value(node) {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, CheckValueEqualsInt32::deoptimize_reason(node));
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let left = Float64::get_scalar(optional_Float64::value(&raw mut cst));
            let right = Float64::get_scalar(&CheckFloat64SameValue::value(node));
            let mut same_value: bool = false;
            if isnan_f64(left) && isnan_f64(right) {
                same_value = true;
            } else {
                same_value = bit_cast_usize_f64(&raw const left) == bit_cast_usize_f64(&raw const right);
            }
            if same_value {
                return Self::RemoveCurrentNode(this);
            }
            return Self::DeoptAndTruncate(this, CheckFloat64SameValue::deoptimize_reason(node));
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0);
        if NodeBase::Is_FastCreateClosure(&raw const (*input).base.base) {
            if CheckInstanceType::first_instance_type(node) == FIRST_JS_FUNCTION_TYPE
                && CheckInstanceType::last_instance_type(node) == LAST_JS_FUNCTION_TYPE
            {
                // Don't need to emit this check, we know it is a closure.
                return Self::RemoveCurrentNode(this);
            }
        }
        if CheckInstanceType::first_instance_type(node) == FIRST_JS_RECEIVER_TYPE
            && CheckInstanceType::last_instance_type(node) == LAST_JS_RECEIVER_TYPE
        {
            let res = MaglevReducer_MaglevGraphOptimizer::EnsureType(
                &raw mut (*this).reducer_,
                input,
                node_type::kJSReceiver,
                deoptimize_reason::kWrongInstanceType,
                std::ptr::null_mut::<NodeType>(),
            );
            if res.IsDoneWithAbort() {
                return process_result::kTruncateBlock;
            } else if res.IsDone() {
                return Self::RemoveCurrentNode(this);
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitDead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitAssumeMap(this: *mut Self, p1: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitAssumeType(this: *mut Self, p1: *mut AssumeType, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitRetain(this: *mut Self, p1: *mut Retain, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitTurbofanStaticAssert(
        this: *mut Self,
        p1: *mut TurbofanStaticAssert,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitAssertPeeled(
        this: *mut Self,
        p1: *mut AssertPeeled,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitAssertEscapeAnalysisElided(
        this: *mut Self,
        p1: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitMajorGCForCompilerTesting(
        this: *mut Self,
        p1: *mut MajorGCForCompilerTesting,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitDebugBreak(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreMap(this: *mut Self, node: *mut StoreMap, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFixedArrayElementWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            StoreFixedArrayElementWithWriteBarrier::IndexInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFixedArrayElementNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            StoreFixedArrayElementNoWriteBarrier::IndexInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFixedHoleyDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedDoubleArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            StoreFixedDoubleArrayElementT_8af5::IndexInput(node as *mut StoreFixedDoubleArrayElementT_8af5).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedDoubleArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3::IndexInput(
                node as *mut StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3,
            )
            .node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        // A reduction can have replaced the value with one that carries the hole or
        // undefined NaN since the store chose not to canonicalize.
        let value: *mut ValueNode = StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3::ValueInput(
            node as *mut StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3,
        )
        .node();
        if ValueNode::MayBeHoleOrUndefinedNan(value) {
            NodeBase::change_input(
                &raw mut (*node).base.base.base.base.base.base,
                StoreFixedDoubleArrayElementT_StoreFixedDoubleArrayElement_3::kValueIndex,
                &raw mut (*MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_Float64ToSilencedFloat64(
                    &raw mut (*this).reducer_,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[value] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ))
                .base
                .base
                .base
                .base,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedDoubleArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            StoreFixedDoubleArrayHole::IndexInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreIntConstantTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreDoubleConstantTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreTrustedPointerFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitHandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::IsTdzHole(ThrowReferenceErrorIfTdzHole::ValueInput(node).node()) {
            tribool::kTrue => {
                return Self::ThrowAndTruncate(
                    this,
                    Throw::kThrowAccessedUninitializedVariable,
                    MaglevReducer_MaglevGraphOptimizer::GetConstant(
                        &raw mut (*this).reducer_,
                        ThrowReferenceErrorIfTdzHole::name(node).base.base,
                    ),
                );
            }
            tribool::kFalse => {
                // Not the hole; removing.
                return Self::RemoveCurrentNode(this);
            }
            tribool::kMaybe => return process_result::kContinue,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::IsTdzHole(ThrowSuperNotCalledIfTdzHole::ValueInput(node).node()) {
            tribool::kTrue => {
                return Self::ThrowAndTruncate(this, Throw::kThrowSuperNotCalled, std::ptr::null_mut::<ValueNode>());
            }
            tribool::kFalse => {
                // Not the hole; removing.
                return Self::RemoveCurrentNode(this);
            }
            tribool::kMaybe => return process_result::kContinue,
            _ => {}
        }
        process_result::kContinue
    }

    pub unsafe fn VisitThrowSuperAlreadyCalledIfNotTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::IsTdzHole(ThrowSuperAlreadyCalledIfNotTdzHole::ValueInput(node).node()) {
            tribool::kTrue => {
                // It is the hole; removing.
                return Self::RemoveCurrentNode(this);
            }
            tribool::kFalse => {
                return Self::ThrowAndTruncate(
                    this,
                    Throw::kThrowSuperAlreadyCalledError,
                    std::ptr::null_mut::<ValueNode>(),
                );
            }
            tribool::kMaybe => return process_result::kContinue,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitSetContinuationPreservedEmbedderData(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitIdentity(this: *mut Self, node: *mut Identity, state: *const ProcessingState) -> ProcessResult {
        // If a non-eager inlined function returns a tagged value, the call is
        // substituted with an Identity. The node is then removed from the graph here.
        // All references to it will be removed in this graph optimizer pass, except
        // frame state uses. The forwarding use can thus only be dropped once it is
        // certain that no frame state references this Identity, which is done lazily
        // at the end of the pass.
        //
        // TODO(b/542023485): This is only needed because use counts are an
        // overapproximation. Once they are exact, this can simply return kContinue
        // and let dead node elimination sweep the Identity once its use count reaches
        // zero, which makes the deferral below unnecessary.
        ZoneVector_Identity_ptr::push_back(&raw mut (*this).removed_identities_, &raw const node);
        process_result::kRemove
    }

    pub unsafe fn VisitAllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitArgumentsLength(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitRestLength(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCall(this: *mut Self, mut node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        let mut target: *mut ValueNode = Call::TargetInput(node).node();
        let target_function = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_JSFunction(
            &raw mut (*this).reducer_,
            target,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if !target_function.has_value() {
            return process_result::kContinue;
        }
        // Don't inline CallFunction stub across native contexts.
        if op_ne(
            JSFunctionRef::native_context(
                OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(&mut target_function.op_arrow()),
                Self::broker(this),
            )
            .base
            .base
            .base,
            JSHeapBroker::target_native_context(Self::broker(this)).base.base.base,
        ) {
            return process_result::kContinue;
        }
        let mut shared = JSFunctionRef::shared(
            OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(&mut target_function.op_arrow()),
            Self::broker(this),
        );
        if IsClassConstructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            // If we have a class constructor, we should raise an exception.
            return Self::ThrowAndTruncate(this, Throw::kThrowConstructorNonCallableError, target);
        }
        // Do not reduce calls to functions with break points.
        if SharedFunctionInfoRef::HasBreakInfo(&raw const shared, Self::broker(this)) {
            return process_result::kContinue;
        }
        // Call's varargs slots are [receiver, arg0, arg1, ...]; CallKnownBuiltin
        // pulls receiver into a fixed input slot.
        if VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::num_args(
            node as *const VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
        ) < 1
        {
            return process_result::kContinue;
        }
        let receiver: *mut ValueNode = VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::arg(
            node as *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
            0,
        )
        .node();
        let mut positional_arg_count: i32 = VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::num_args(
            node as *const VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
        )
        .wrapping_sub(1);
        // Receiver conversion: CallKnownBuiltin expects a pre-converted receiver.
        // For native or strict callees, no conversion is needed. For sloppy
        // callees, kNullOrUndefined receivers are replaced by the global proxy;
        // otherwise we emit a runtime ConvertReceiver. Already-known JSReceivers
        // pass through unchanged.
        if ValueNode::IsAnyHoleConstant(receiver) {
            return Self::AbortAndTruncate(this, abort_reason::kUnreachable);
        }
        let receiver_mode = Call::receiver_mode(node);
        let converted_receiver_result = MaglevReducer_MaglevGraphOptimizer::GetConvertReceiver(
            &raw mut (*this).reducer_,
            shared,
            receiver,
            receiver_mode,
        );
        if converted_receiver_result.base.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if !converted_receiver_result.base.IsDoneWithValue() {
            return process_result::kContinue;
        }
        let mut converted_receiver: *mut ValueNode = converted_receiver_result.base.value();
        let mut context = MaglevReducer_MaglevGraphOptimizer::GetConstant(
            &raw mut (*this).reducer_,
            JSFunctionRef::context(
                OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(&mut target_function.op_arrow()),
                Self::broker(this),
            )
            .base
            .base,
        );
        let mut new_target =
            MaglevReducer_MaglevGraphOptimizer::GetRootConstant(&raw mut (*this).reducer_, root_index::kUndefinedValue)
                as *mut ValueNode;
        if SharedFunctionInfoRef::HasBuiltinId(&raw const shared) {
            let mut builtin_id = SharedFunctionInfoRef::builtin_id(&raw const shared);
            if MaglevGraphBuilder::IsReducibleBuiltin(builtin_id) {
                rt::large!(args, CallArguments);
                CallArguments::ctor(args, node);
                let _args = rt::guard(args);
                let reduction = MaglevReducer_MaglevGraphOptimizer::TryReduceBuiltin(
                    &raw mut (*this).reducer_,
                    builtin_id,
                    Call::ContextInput(node).node(),
                    target_function.op_deref(),
                    args,
                    Call::feedback(node),
                );
                if reduction.IsDoneWithAbort() {
                    return process_result::kTruncateBlock;
                }
                if reduction.IsDoneWithValue() {
                    if Self::is_tracing(this) {
                        {
                            rt::temp!(t_2, Tracer);
                            rt::large_temp!(t_1, TraceLogger);
                            TraceLogger::ctor(t_1.p(), {
                                MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                                t_2.live()
                            });
                            TraceLogger::op_shl_const_i8_ptr(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_99585(
                                    TraceLogger::op_shl_PrintNodeLabel(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_45071(
                                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                                            c"Reducing ".as_ptr() as *const [i8; 10],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*node).base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                Builtins::name(builtin_id),
                            )
                        };
                    }
                    return Self::ReplaceWith(this, reduction.value());
                }
                let input_count: usize =
                    (positional_arg_count as usize).wrapping_add(VarargsNodeTMixin_4_b56e::kFixedInputCount);
                let new_call = MaglevReducer_MaglevGraphOptimizer::AddNewNode_CallKnownBuiltin_8a55(
                    &raw mut (*this).reducer_,
                    input_count,
                    &mut MaglevGraphOptimizer_VisitCall_Lambda_1704 {
                        positional_arg_count: &raw mut positional_arg_count,
                        node: &raw mut node,
                    },
                    &raw mut builtin_id,
                    &mut JSFunctionRef::dispatch_handle(OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(
                        &mut target_function.op_arrow(),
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
                        rt::temp!(t_5, Tracer);
                        rt::large_temp!(t_4, TraceLogger);
                        TraceLogger::ctor(t_4.p(), {
                            MaglevReducer_MaglevGraphOptimizer::tracer(t_5.p(), &raw const (*this).reducer_);
                            t_5.live()
                        });
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                            TraceLogger::op_shl_const_i8_ptr(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_cb9da(
                                    TraceLogger::op_shl_PrintNodeLabel(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                                            TraceLogger::op_shl_TraceColor(t_4.live(), trace_color::kDarkGreen),
                                            c"Promoting ".as_ptr() as *const [i8; 11],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*node).base.base),
                                    ),
                                    c" to CallKnownBuiltin(".as_ptr() as *const [i8; 22],
                                ),
                                Builtins::name(builtin_id),
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        )
                    };
                }
                return Self::ReplaceWith(this, new_call.base.value());
            }
        }
        // Promote to CallKnownJSFunction.
        let new_call = MaglevReducer_MaglevGraphOptimizer::BuildCallKnownJSFunction(
            &raw mut (*this).reducer_,
            JSFunctionRef::dispatch_handle(OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(
                &mut target_function.op_arrow(),
            )),
            shared,
            target,
            context,
            converted_receiver,
            new_target,
            positional_arg_count,
            base_FunctionRef_fn_dc16f::base_new_Lambda_Lambda_ref_102_ebbe4(
                &MaglevGraphOptimizer_VisitCall_Lambda_1724 { node: &raw mut node },
            ),
            Call::feedback(node),
        );
        let mut new_call_node = NodeBase::Cast_CallKnownJSFunction(&raw mut (*new_call.base.value()).base.base);
        let mut feedback_cell = JSFunctionRef::raw_feedback_cell(
            OptionalJSFunctionRef_ArrowOperatorHelper::op_arrow(&mut target_function.op_arrow()),
            Self::broker(this),
        );
        if !FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).to_bool() {
            return Self::ReplaceWith(this, new_call_node as *mut ValueNode);
        }
        // TODO(victorgomes): Should we propagate call frequency from feedback?
        let call_frequency: f32 = 1.0;
        let mut current_unit: *const MaglevCompilationUnit = std::ptr::null::<MaglevCompilationUnit>();
        if (*NodeTMixin_8185::properties(new_call_node as *const NodeTMixin_8185)).can_lazy_deopt() {
            current_unit = DeoptFrame::GetCompilationUnit(DeoptInfo::top_frame(NodeBase::lazy_deopt_info(
                &raw mut (*new_call_node).base.base,
            ) as *mut DeoptInfo));
        }
        // Create and push MaglevCallSiteInfo
        // TODO(victorgomes): Investigate if we can avoid this copy.
        let arguments = Zone::AllocateVector_ValueNode_ptr_a64d(
            MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
            VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::num_args(
                node as *const VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
            ) as usize,
        );
        *arguments.op_index(0) = converted_receiver;
        let mut i: i32 = 1;
        while i < VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::num_args(
            node as *const VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
        ) {
            *arguments.op_index(i as usize) = VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::arg(
                node as *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
                i,
            )
            .node();
            i = i.wrapping_add(1);
        }
        if !MaglevReducer_MaglevGraphOptimizer::CanInlineCall(
            &raw mut (*this).reducer_,
            current_unit,
            shared,
            feedback_cell,
            call_frequency,
            arguments,
            CallKnownJSFunction::use_repr_hints(new_call_node),
        ) {
            return Self::ReplaceWith(this, new_call_node as *mut ValueNode);
        }
        let mut catch_details = CatchBlockDetails::new();
        if ExceptionHandlerInfo::HasExceptionHandler(NodeBase::exception_handler_info(&raw mut (*node).base.base)) {
            let depth: i32 = if ExceptionHandlerInfo::ShouldLazyDeopt(NodeBase::exception_handler_info(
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
                exception_handler_was_used: !ExceptionHandlerInfo::ShouldLazyDeopt(NodeBase::exception_handler_info(
                    &raw mut (*node).base.base,
                )),
                block_already_exists: true,
                deopt_frame_distance: depth,
            };
        }
        let mut bytecode_length =
            BytecodeArrayRef::length(&SharedFunctionInfoRef::GetBytecodeArray(&raw const shared, Self::broker(this)));
        let mut score =
            ((call_frequency / bytecode_length as f32) as f64 * if (*this).loop_depth_ > 0 { 1.5 } else { 1.0 }) as f32;
        let is_small_function: bool = bytecode_length
            < (*MaglevCompilationInfo::flags(Graph::compilation_info(MaglevReducer_MaglevGraphOptimizer::graph(
                &raw const (*this).reducer_,
            ))))
            .max_eager_inlined_bytecode;
        let mut call_aspects = KnownNodeAspects::Clone_(Self::known_node_aspects(this));
        let _call_aspects = rt::guard(&raw mut call_aspects);
        *KnownNodeAspects::virtual_objects(call_aspects.op_arrow()) = DeoptFrame::GetVirtualObjects(
            DeoptInfo::top_frame(NodeBase::lazy_deopt_info(&raw mut (*new_call_node).base.base) as *mut DeoptInfo),
        );
        let call_site: *mut MaglevCallSiteInfo = {
            rt::large_temp!(t_7, MaglevCallerDetails);
            Zone::New_b111(
                MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
                {
                    let v_8 = t_7.p();
                    (*v_8).arguments = VectorOf_Vector_ValueNode_ptr_ref(arguments);
                    (*v_8).deopt_frame = DeoptInfo::top_frame(NodeBase::lazy_deopt_info(
                        &raw mut (*new_call_node).base.base,
                    ) as *mut DeoptInfo);
                    (*v_8).known_node_aspects = unique_ptr_KnownNodeAspects_Deleter::new(&raw mut call_aspects);
                    (*v_8).loop_effects = std::ptr::null_mut::<LoopEffects>();
                    ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr::ctor_Zone_ptr(
                        &raw mut (*v_8).unobserved_context_slot_stores,
                        MaglevReducer_MaglevGraphOptimizer::zone(&raw const (*this).reducer_),
                        0,
                    );
                    (*v_8).catch_block = catch_details;
                    (*v_8).loop_depth = (*this).loop_depth_;
                    (*v_8).peeled_iteration_count = 0;
                    (*v_8).is_eager_inline = false;
                    (*v_8).is_small_function = is_small_function;
                    (*v_8).call_frequency = call_frequency;
                    (*v_8).parent_inlining_tree_debug_info = Graph::inlining_tree_debug_info(
                        MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_),
                    );
                    t_7.live()
                },
                &raw mut new_call_node,
                &raw mut feedback_cell,
                &raw mut score,
                &raw mut bytecode_length,
            )
        };
        MaglevReducer_MaglevGraphOptimizer::PushInlineCandidate(&raw mut (*this).reducer_, call_site);
        if Self::is_tracing(this) {
            {
                rt::temp!(t_10, Tracer);
                rt::large_temp!(t_9, TraceLogger);
                TraceLogger::ctor(t_9.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_10.p(), &raw const (*this).reducer_);
                    t_10.live()
                });
                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6aff1(
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_df0ee(
                            TraceLogger::op_shl_TraceColor(t_9.live(), trace_color::kDarkGreen),
                            c"Promoting ".as_ptr() as *const [i8; 11],
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c" to CallKnownJSFunction".as_ptr() as *const [i8; 24],
                )
            };
        }
        Self::ReplaceWith(this, new_call_node as *mut ValueNode)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizer_VisitCall_Lambda_1704 {
    pub positional_arg_count: *mut i32,
    pub node: *mut *mut Call,
}

impl MaglevGraphOptimizer_VisitCall_Lambda_1704 {
    #[inline]
    pub unsafe fn call(this: *const Self, call: *mut CallKnownBuiltin) -> ReduceResult {
        let mut i: i32 = 0;
        while i < *(*this).positional_arg_count {
            VarargsNodeTMixin_4_b56e::set_arg(
                call as *mut VarargsNodeTMixin_4_b56e,
                i,
                VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::arg(
                    *(*this).node as *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
                    i.wrapping_add(1),
                )
                .node(),
            );
            i = i.wrapping_add(1);
        }
        ReduceResult::Done()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizer_VisitCall_Lambda_1724 {
    pub node: *mut *mut Call,
}

impl MaglevGraphOptimizer_VisitCall_Lambda_1724 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> ReduceResult {
        ReduceResult::Done_Node_ptr(
            VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call::arg(
                *(*this).node as *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call,
                i.wrapping_add(1),
            )
            .node() as *mut Node,
        )
    }
}

impl MaglevGraphOptimizer {
    pub unsafe fn VisitCallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match CallBuiltin::builtin(node) {
            builtin::InstanceOf => {
                let object = NodeBase::input_node(&raw mut (*node).base.base, 0);
                let callable = NodeBase::input_node(&raw mut (*node).base.base, 1);
                let context = NodeBase::input_node(&raw mut (*node).base.base, 2);
                let callable_cst = NodeBase::TryCast_HeapConstant(&raw mut (*callable).base.base);
                if !callable_cst.is_null() {
                    if ObjectRef::IsJSObject(&HeapConstant::object(callable_cst).base) {
                        let res = MaglevReducer_MaglevGraphOptimizer::TryBuildFastInstanceOf(
                            &raw mut (*this).reducer_,
                            context,
                            object,
                            ObjectRef::AsJSObject(&HeapConstant::object(callable_cst).base),
                            std::ptr::null_mut::<ValueNode>(),
                            MaglevReducer_MaglevGraphOptimizer::kMaxBoundFunctionDepth,
                        );
                        if IsDoneWithValue_MaybeReduceResult(res) {
                            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
                        } else if IsDoneWithAbort_MaybeReduceResult(res) {
                            return process_result::kTruncateBlock;
                        }
                    }
                }
            }
            builtin::OrdinaryHasInstance => {
                let callable = NodeBase::input_node(&raw mut (*node).base.base, 0);
                let object = NodeBase::input_node(&raw mut (*node).base.base, 1);
                let context = NodeBase::input_node(&raw mut (*node).base.base, 2);
                let callable_cst = NodeBase::TryCast_HeapConstant(&raw mut (*callable).base.base);
                if !callable_cst.is_null() {
                    if ObjectRef::IsJSObject(&HeapConstant::object(callable_cst).base) {
                        let res = MaglevReducer_MaglevGraphOptimizer::TryBuildFastOrdinaryHasInstance(
                            &raw mut (*this).reducer_,
                            context,
                            object,
                            ObjectRef::AsJSObject(&HeapConstant::object(callable_cst).base),
                            std::ptr::null_mut::<ValueNode>(),
                            MaglevReducer_MaglevGraphOptimizer::kMaxBoundFunctionDepth,
                        );
                        if IsDoneWithValue_MaybeReduceResult(res) {
                            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
                        } else if IsDoneWithAbort_MaybeReduceResult(res) {
                            return process_result::kTruncateBlock;
                        }
                    }
                }
            }
            _ => {}
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if !ValueNode::IsUndefinedValue(CallKnownJSFunction::NewTargetInput(node).node())
            && SharedFunctionInfo::construct_as_builtin(
                SharedFunctionInfoRef::object(&CallKnownJSFunction::shared_function_info(node)).op_arrow().op_arrow(),
            )
        {
            let _cmp = CmpNEImpl_EnsureTypeResult_ef6b(
                KnownNodeAspects::EnsureType(
                    Self::known_node_aspects(this),
                    Self::broker(this),
                    node as *mut ValueNode,
                    node_type::kJSReceiver,
                    std::ptr::null_mut::<NodeType>(),
                ),
                ensure_type_result::kContradiction,
            );
            rt::check!(_cmp, V8_Fatal, c"known_node_aspects().EnsureType(broker(), node, NodeType::kJSReceiver) != EnsureTypeResult::kContradiction");
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let target: *mut ValueNode = CallKnownBuiltin::TargetInput(node).node();
        let target_function = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_JSFunction(
            &raw mut (*this).reducer_,
            target,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if !target_function.has_value() {
            return process_result::kContinue;
        }
        rt::large!(args, CallArguments);
        CallArguments::ctor_CallKnownBuiltin_ptr(args, node);
        let _args = rt::guard(args);
        let reduction = MaglevReducer_MaglevGraphOptimizer::TryReduceBuiltin(
            &raw mut (*this).reducer_,
            CallKnownBuiltin::builtin_id(node),
            CallKnownBuiltin::ContextInput(node).node(),
            target_function.op_deref(),
            args,
            CallKnownBuiltin::feedback_source(node),
        );
        if !reduction.IsDone() {
            return process_result::kContinue;
        }
        if reduction.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if Self::is_tracing(this) {
            {
                rt::temp!(t_2, Tracer);
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), {
                    MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), &raw const (*this).reducer_);
                    t_2.live()
                });
                TraceLogger::op_shl_const_i8_ptr(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_45071(
                        TraceLogger::op_shl_PrintNodeLabel(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_45071(
                                TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kDarkGreen),
                                c"Reducing ".as_ptr() as *const [i8; 10],
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c" builtin ".as_ptr() as *const [i8; 10],
                    ),
                    Builtins::name(CallKnownBuiltin::builtin_id(node)),
                )
            };
        }
        Self::ReplaceWith(this, reduction.value())
    }

    pub unsafe fn VisitReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCallSelf(this: *mut Self, node: *mut CallSelf, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConstruct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckConstructResult(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Consider optimizing other cases, too.
        if ValueNode::IsUndefinedValue(CheckConstructResult::ConstructResultInput(node).node()) {
            return Self::ReplaceWith(this, CheckConstructResult::ImplicitReceiverInput(node).node());
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConvertHoleToUndefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitDeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitEnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitInlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGetSecondReturnedValue(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitHasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let prototype = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_HeapObject(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, HasInPrototypeChain::kPrototypeIndex),
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if prototype.to_bool() {
            let res = MaglevReducer_MaglevGraphOptimizer::TryBuildFastHasInPrototypeChain(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, HasInPrototypeChain::kObjectIndex),
                prototype.op_deref(),
            );
            if IsDoneWithValue_MaybeReduceResult(res) {
                return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
            } else if IsDoneWithAbort_MaybeReduceResult(res) {
                return process_result::kTruncateBlock;
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInitialValue(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Set the type for the `this` register in sloppy mode.
        let unit = MaglevCompilationInfo::toplevel_compilation_unit(Graph::compilation_info(
            MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_),
        )) as *const MaglevCompilationUnit;
        if InitialValue::source(node).op_eq(Register::FromParameterIndex(0))
            && is_sloppy(SharedFunctionInfoRef::language_mode(&MaglevCompilationUnit::shared_function_info(unit)))
        {
            let node_info = KnownNodeAspects::GetOrCreateInfoFor(
                Self::known_node_aspects(this),
                Self::broker(this),
                node as *mut ValueNode,
            );
            NodeInfo::IntersectType(node_info, node_type::kJSReceiver);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if LoadTaggedField::offset(node) as usize == offset_of!(HeapObject, map_) {
            let constant = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_HeapObject(
                &raw mut (*this).reducer_,
                NodeBase::input_node(&raw mut (*node).base.base, 0),
                std::ptr::null_mut::<*mut ValueNode>(),
            );
            if constant.to_bool() {
                let map = HeapObjectRef::map(
                    OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut constant.op_arrow()),
                    Self::broker(this),
                );
                if MapRef::is_stable(&raw const map) {
                    CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies(Self::broker(this)), map);
                    return Self::ReplaceWith(
                        this,
                        MaglevReducer_MaglevGraphOptimizer::GetConstant(&raw mut (*this).reducer_, map.base.base),
                    );
                }
            }
        }
        if LoadTaggedField::offset(node) as usize == offset_of!(JSFunction, feedback_cell_) {
            let input = NodeBase::TryCast_FastCreateClosure(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::ReplaceWith(
                    this,
                    MaglevReducer_MaglevGraphOptimizer::GetConstant(
                        &raw mut (*this).reducer_,
                        FastCreateClosure::feedback_cell(input).base.base,
                    ),
                );
            }
            let input = NodeBase::TryCast_CreateClosure(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::ReplaceWith(
                    this,
                    MaglevReducer_MaglevGraphOptimizer::GetConstant(
                        &raw mut (*this).reducer_,
                        CreateClosure::feedback_cell(input).base.base,
                    ),
                );
            }
        }
        if LoadTaggedField::offset(node) as usize == offset_of!(JSFunction, context_) {
            let input = NodeBase::TryCast_FastCreateClosure(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::ReplaceWith(this, FastCreateClosure::ContextInput(input).node());
            }
            let input = NodeBase::TryCast_CreateClosure(
                &raw mut (*NodeBase::input_node(&raw mut (*node).base.base, 0)).base.base,
            );
            if !input.is_null() {
                return Self::ReplaceWith(this, CreateClosure::ContextInput(input).node());
            }
        }
        if !LoadTaggedField::property_key(node).is_none() {
            let res = KnownNodeAspects::TryFindLoadedProperty_PropertyConstness(
                Self::known_node_aspects(this),
                LoadTaggedField::ValueInput(node).node(),
                LoadTaggedField::property_key(node),
                LoadTaggedField::constness(node),
            );
            if IsDoneWithValue(res) {
                return Self::ReplaceWith(this, Value(res));
            } else if IsDoneWithAbort(res) {
                return process_result::kTruncateBlock;
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlotNoCells(this, node)
    }

    pub unsafe fn VisitLoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlot(this, node)
    }

    pub unsafe fn VisitLoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            LoadFixedArrayElement::IndexInput(node).node(),
        );
        if cst.__Cr_to_bool_const_7d003() {
            let res = MaglevReducer_MaglevGraphOptimizer::TryBuildLoadFixedArrayElementConstantIndex(
                &raw mut (*this).reducer_,
                LoadFixedArrayElement::ElementsInput(node).node(),
                *optional_i32::value(&raw mut cst),
                LoadFixedArrayElement::load_type(node),
            );
            if IsDoneWithValue_MaybeReduceResult(res) {
                return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
            } else if IsDoneWithAbort_MaybeReduceResult(res) {
                return process_result::kTruncateBlock;
            }
        }
        let cached = KnownNodeAspects::TryFindTaggedKeyedProperty(
            Self::known_node_aspects(this),
            LoadFixedArrayElement::ElementsInput(node).node(),
            LoadFixedArrayElement::IndexInput(node).node(),
        );
        if !cached.is_null() {
            if cached != node && LoadFixedArrayElement::load_type(cached) == LoadFixedArrayElement::load_type(node) {
                return Self::ReplaceWith(this, &raw mut (*cached).base.base.base.base);
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedDoubleArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            LoadFixedDoubleArrayElement::IndexInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::AbortIfInvalidFixedArrayIndex_FixedDoubleArray_ValueNode_ptr(
            &raw mut (*this).reducer_,
            LoadHoleyFixedDoubleArrayElement::IndexInput(node).node(),
        );
        if res.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        } else if res.IsDone() {
            return Self::RemoveCurrentNode(this);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if !IsRabGsabTypedArrayElementsKind(LoadTypedArrayLength::elements_kind(node)) {
            let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
                property_constness::kMutable
            } else {
                property_constness::kConst
            };
            let res = KnownNodeAspects::TryFindLoadedProperty_PropertyConstness(
                Self::known_node_aspects(this),
                LoadTypedArrayLength::ValueInput(node).node(),
                PropertyKey::TypedArrayLength(),
                constness,
            );
            if IsDoneWithValue(res) {
                return Self::ReplaceWith(this, Value(res));
            } else if IsDoneWithAbort(res) {
                return process_result::kTruncateBlock;
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let res = KnownNodeAspects::TryFindLoadedProperty_PropertyConstness(
            Self::known_node_aspects(this),
            LoadDataViewByteLength::ValueInput(node).node(),
            PropertyKey::ArrayBufferViewByteLength(),
            constness,
        );
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let res = KnownNodeAspects::TryFindLoadedProperty_PropertyConstness(
            Self::known_node_aspects(this),
            LoadDataViewDataPointer::ValueInput(node).node(),
            PropertyKey::ArrayBufferViewDataPointer(),
            constness,
        );
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitLoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadSignedIntConstantTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadUnsignedIntConstantTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDoubleConstantTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitMaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitMigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitSetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitDefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitSetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitDefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitPhi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitRegisterInput(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if cst.__Cr_to_bool_const_7d003() {
            if Smi::IsValid_i32(*optional_i32::value(&raw mut cst)) {
                return Self::ReplaceWith(
                    this,
                    MaglevReducer_MaglevGraphOptimizer::GetInt32Constant(
                        &raw mut (*this).reducer_,
                        *optional_i32::value(&raw mut cst),
                    ) as *mut ValueNode,
                );
            }
        }
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if Range::Smi().contains(*optional_Range::op_deref(&raw mut range)) {
                return Self::ReplaceWith(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if Range::Smi().contains(*optional_Range::op_deref(&raw mut range)) {
                return Self::ReplaceWith_UnsafeSmiTagInt32(
                    this,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            use_representation::kInt32,
            optional_NodeType::new(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut constant = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if constant.__Cr_to_bool_const_7d003() {
            return if *optional_i32::__Cr_op_deref_ddeea(&raw mut constant) >= 0 {
                Self::ReplaceWith(
                    this,
                    MaglevReducer_MaglevGraphOptimizer::GetUint32Constant(
                        &raw mut (*this).reducer_,
                        *optional_i32::__Cr_op_deref_ddeea(&raw mut constant),
                    ) as *mut ValueNode,
                )
            } else {
                Self::DeoptAndTruncate(this, deoptimize_reason::kNotUint32)
            };
        }
        // A non-negative int32 value converts to uint32 without deopting.
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if Range::min(optional_Range::op_arrow(&raw mut range)).base.base.base.base.base.has_value()
                && *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(optional_Range::op_arrow(&raw mut range))) >= 0
            {
                return Self::ReplaceWith_UnsafeInt32ToUint32(
                    this,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut constant = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if constant.__Cr_to_bool_const_7d003() {
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetUint32Constant(
                    &raw mut (*this).reducer_,
                    *optional_i32::__Cr_op_deref_ddeea(&raw mut constant),
                ) as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // A uint32 value that provably fits in int32 converts without deopting.
        let mut range = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            if (*optional_Range::op_arrow(&raw mut range)).IsInt32() {
                return Self::ReplaceWith_TruncateUint32ToInt32(
                    this,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedHoleyFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedNumberOrOddballToUint8Clamped(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn RegisterUntaggedAlternative_3(this: *mut Self, tagged: *mut ValueNode) {
        let input = NodeBase::input_node(&raw mut (*tagged).base.base, 0);
        let alternative: *mut NodeInfo_AlternativeNodes = NodeInfo::alternative(KnownNodeAspects::GetOrCreateInfoFor(
            Self::known_node_aspects(this),
            Self::broker(this),
            tagged,
        ));
        match 3 as ValueRepresentation {
            value_representation::kInt32 => {
                if NodeInfo_AlternativeNodes::int32(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_int32(alternative, input);
                }
            }
            value_representation::kFloat64 => {
                if NodeInfo_AlternativeNodes::float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_float64(alternative, input);
                }
            }
            value_representation::kHoleyFloat64 => {
                if NodeInfo_AlternativeNodes::holey_float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_holey_float64(alternative, input);
                }
            }
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn RegisterUntaggedAlternative_4(this: *mut Self, tagged: *mut ValueNode) {
        let input = NodeBase::input_node(&raw mut (*tagged).base.base, 0);
        let alternative: *mut NodeInfo_AlternativeNodes = NodeInfo::alternative(KnownNodeAspects::GetOrCreateInfoFor(
            Self::known_node_aspects(this),
            Self::broker(this),
            tagged,
        ));
        match 4 as ValueRepresentation {
            value_representation::kInt32 => {
                if NodeInfo_AlternativeNodes::int32(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_int32(alternative, input);
                }
            }
            value_representation::kFloat64 => {
                if NodeInfo_AlternativeNodes::float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_float64(alternative, input);
                }
            }
            value_representation::kHoleyFloat64 => {
                if NodeInfo_AlternativeNodes::holey_float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_holey_float64(alternative, input);
                }
            }
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn RegisterUntaggedAlternative_1(this: *mut Self, tagged: *mut ValueNode) {
        let input = NodeBase::input_node(&raw mut (*tagged).base.base, 0);
        let alternative: *mut NodeInfo_AlternativeNodes = NodeInfo::alternative(KnownNodeAspects::GetOrCreateInfoFor(
            Self::known_node_aspects(this),
            Self::broker(this),
            tagged,
        ));
        match 1 as ValueRepresentation {
            value_representation::kInt32 => {
                if NodeInfo_AlternativeNodes::int32(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_int32(alternative, input);
                }
            }
            value_representation::kFloat64 => {
                if NodeInfo_AlternativeNodes::float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_float64(alternative, input);
                }
            }
            value_representation::kHoleyFloat64 => {
                if NodeInfo_AlternativeNodes::holey_float64(alternative).is_null() {
                    NodeInfo_AlternativeNodes::set_holey_float64(alternative, input);
                }
            }
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn VisitInt32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if Int32ToNumber::conversion_mode(node) != number_conversion_mode::kForceHeapNumber {
            let res = Self::TrySmiTag_UnsafeSmiTagInt32(this, Int32ToNumber::ValueInput(node));
            if IsDoneWithValue(res) {
                return Self::ReplaceWith(this, Value(res));
            } else if IsDoneWithAbort(res) {
                return process_result::kTruncateBlock;
            }
        }
        Self::RegisterUntaggedAlternative_1(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    pub unsafe fn VisitUint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::TrySmiTag_UnsafeSmiTagUint32(this, Uint32ToNumber::ValueInput(node));
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitIntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::TrySmiTag_UnsafeSmiTagIntPtr(this, IntPtrToNumber::ValueInput(node));
        if IsDoneWithValue(res) {
            return Self::ReplaceWith(this, Value(res));
        } else if IsDoneWithAbort(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32CountLeadingZeros(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64CountLeadingZeros(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitIntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::RegisterUntaggedAlternative_3(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    pub unsafe fn VisitHoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::RegisterUntaggedAlternative_4(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeSmiUntag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            use_representation::kInt32,
            optional_NodeType::new(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            use_representation::kInt32,
            optional_NodeType::new(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateUnsafeNumberOrOddballToInt32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kTruncatedInt32,
            optional_NodeType::new_NodeType_0(TruncateUnsafeNumberOrOddballToInt32::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kFloat64,
            optional_NodeType::new_NodeType_0(UnsafeNumberOrOddballToFloat64::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            use_representation::kFloat64,
            optional_NodeType::new_NodeType_0(node_type::kNumber),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeNumberOrOddballToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kHoleyFloat64,
            optional_NodeType::new_NodeType_0(UnsafeNumberOrOddballToHoleyFloat64::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateCheckedNumberOrOddballToInt32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kTruncatedInt32,
            optional_NodeType::new_NodeType_0(TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kTruncateUnsafeNumberOrOddballToInt32);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kFloat64,
            optional_NodeType::new_NodeType_0(CheckedNumberOrOddballToFloat64::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            CheckedNumberOrOddballToFloat64::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kUnsafeNumberOrOddballToFloat64);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedNumberOrOddballToHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            use_representation::kHoleyFloat64,
            optional_NodeType::new_NodeType_0(CheckedNumberOrOddballToHoleyFloat64::assumed_input_type(node)),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            CheckedNumberOrOddballToHoleyFloat64::assumed_input_type(node),
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kUnsafeNumberOrOddballToHoleyFloat64);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let constant = NodeBase::TryCast_SmiConstant(
            &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        );
        if !constant.is_null() {
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetInt32Constant(
                    &raw mut (*this).reducer_,
                    SmiConstant::value(constant).value(),
                ) as *mut ValueNode,
            );
        }
        // MaybeReduceResult maybe_input = GetUntaggedValueWithRepresentation(
        //     node->input_node(0), UseRepresentation::kInt32, {});
        // if (maybe_input.IsDoneWithValue()) {
        //   ValueNode* input = maybe_input.value();
        //   if (SmiValuesAre31Bits()) {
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
        //     ReduceResult result = reducer_.BuildCheckedSmiSizedInt32(input);
        //     CHECK(result.IsDone());
        //   }
        //   return ReplaceWith(input);
        // } else if (maybe_input.IsDoneWithAbort()) {
        //   return ProcessResult::kTruncateBlock;
        // }
        // DCHECK(maybe_input.IsFail());
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kSmi,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kUnsafeSmiUntag);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let maybe_alt = Self::GetUntaggedValueWithRepresentation(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            use_representation::kFloat64,
            optional_NodeType::new_NodeType_0(node_type::kNumber),
        );
        if maybe_alt.IsDoneWithValue() {
            let alt: *mut ValueNode = maybe_alt.value();
            // If the alternative check is weaker then the current node, then
            // we should not elide it.
            // TODO(victorgomes): consider having a to_number alternative?
            if !NodeBase::Is_CheckedNumberOrOddballToFloat64(&raw const (*alt).base.base)
                && !NodeBase::Is_UnsafeNumberOrOddballToFloat64(&raw const (*alt).base.base)
            {
                return Self::ReplaceWith(this, alt);
            }
        } else if maybe_alt.IsDoneWithAbort() {
            return process_result::kTruncateBlock;
        }
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumber,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kUnsafeNumberToFloat64);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        // A reduction can have replaced the input with one that carries the hole or
        // undefined NaN since the widen was chosen, and widening those would give
        // them back their meaning.
        if ValueNode::MayBeHoleOrUndefinedNan(UnsafeFloat64ToHoleyFloat64::ValueInput(node).node()) {
            return Self::OverwriteWith(this, opcode::kChangeFloat64ToHoleyFloat64);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitHoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitLogicalNot(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldLogicalNot(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitSetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringAt(this: *mut Self, node: *mut StringAt, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringLength(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryReduceStringLength(
            &raw mut (*this).reducer_,
            StringLength::StringInput(node).node(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitStringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Lowered to an inline ASCII fast path by Turboshaft (see
        // MachineLoweringReducer::REDUCE(StringLocaleCompareIntl)).
        process_result::kContinue
    }

    pub unsafe fn VisitStringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitConsStringMap(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitUnwrapStringWrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldToBoolean_0(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldToBoolean_1(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitAllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTaggedEqual(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTaggedNotEqual(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryBuildFastInstanceOfWithFeedback(
            &raw mut (*this).reducer_,
            TestInstanceOf::ContextInput(node).node(),
            TestInstanceOf::ObjectInput(node).node(),
            TestInstanceOf::CallableInput(node).node(),
            *TestInstanceOf::feedback(node),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldTestUndetectable(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldTestTypeOf(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            TestTypeOf::literal(node),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitToObject(this: *mut Self, node: *mut ToObject, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitToString(this: *mut Self, node: *mut ToString, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldNumberToString(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldNumberToString(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitSmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldNumberToString(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitNumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldNumberToString(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitUpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let length: *mut ValueNode = UpdateJSArrayLength::LengthInput(node).node();
        let index: *mut ValueNode = UpdateJSArrayLength::IndexInput(node).node();
        let mut result = MaglevReducer_MaglevGraphOptimizer::TryFoldInt32Condition(
            &raw mut (*this).reducer_,
            assert_condition::kUnsignedLessThan,
            index,
            length,
        );
        if result.to_bool() {
            if *optional_bool::__Cr_value_e195a(&raw mut result) {
                return Self::ReplaceWith(this, length);
            }
        }
        let r_index = Self::GetRange(this, index);
        let r_length = Self::GetRange(this, length);
        if optional_Range::to_bool(&raw const r_index) && optional_Range::to_bool(&raw const r_length) {
            let mut result = TryFoldCompareWithRanges(
                assert_condition::kUnsignedLessThan,
                *optional_Range::op_deref_const(&raw const r_index),
                *optional_Range::op_deref_const(&raw const r_length),
            );
            if result.to_bool() {
                if *optional_bool::value_const(&raw const result) {
                    return Self::ReplaceWith(this, length);
                }
            }
            if (*optional_Range::op_arrow_const(&raw const r_index)).IsUint32()
                && (*optional_Range::op_arrow_const(&raw const r_length)).IsUint32()
                && Self::IsRangeLessEqual(this, index, length)
            {
                return Self::ReplaceWith(this, length);
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitGetContinuationPreservedEmbedderData(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitHeapConstant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitHoleyFloat64Constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitIntPtrConstant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitRootConstant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitSmiConstant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitTaggedIndexConstant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitTrustedConstant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitUint32Constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitInt32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): TryFoldInt32Operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): TryFoldInt32Operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Add(this: *mut Self, node: *mut Int32Add, state: *const ProcessingState) -> ProcessResult {
        // TODO(victorgomes): TryFoldInt32Operation can emit a
        // Int32IncrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): TryFoldInt32Operation can emit a
        // Int32DecrementWithOverflow which needs an eager deopt point. We need to
        // propagate this information and we can add a non-deopting version of the
        // increment.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(victorgomes): TryFoldInt32Operation can emit a CheckInt32Condition
        // which needs an eager deopt point. We need to propagate this information.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitInt32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_0(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        let mut lhs_range =
            Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const lhs_range) {
            let mut rhs_range =
                Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional_Range::to_bool(&raw const rhs_range) {
                if Range::Add(
                    *optional_Range::op_deref(&raw mut lhs_range),
                    *optional_Range::op_deref(&raw mut rhs_range),
                )
                .IsInt32()
                {
                    return Self::ReplaceWith_Int32Add(
                        this,
                        initializer_list_ValueNode_ptr {
                            __begin_: &[
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                            ] as *const [*mut ValueNode; 2]
                                as *const *mut ValueNode,
                            __size_: 2,
                        },
                    );
                }
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_1(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        let mut lhs_range =
            Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const lhs_range) {
            let mut rhs_range =
                Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional_Range::to_bool(&raw const rhs_range) {
                if Range::Sub(
                    *optional_Range::op_deref(&raw mut lhs_range),
                    *optional_Range::op_deref(&raw mut rhs_range),
                )
                .IsInt32()
                {
                    return Self::ReplaceWith_Int32Subtract(
                        this,
                        initializer_list_ValueNode_ptr {
                            __begin_: &[
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                            ] as *const [*mut ValueNode; 2]
                                as *const *mut ValueNode,
                            __size_: 2,
                        },
                    );
                }
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_2(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        let mut lhs_range =
            Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const lhs_range) {
            let mut rhs_range =
                Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
            if optional_Range::to_bool(&raw const rhs_range) {
                if Range::Mul(
                    *optional_Range::op_deref(&raw mut lhs_range),
                    *optional_Range::op_deref(&raw mut rhs_range),
                )
                .IsInt32()
                {
                    let lhs_can_be_zero: bool =
                        op_le_isize_i32_0(&Range::min(optional_Range::op_arrow(&raw mut lhs_range)), &0)
                            && op_ge_isize_i32_0(&Range::max(optional_Range::op_arrow(&raw mut lhs_range)), &0);
                    let rhs_can_be_zero: bool =
                        op_le_isize_i32_0(&Range::min(optional_Range::op_arrow(&raw mut rhs_range)), &0)
                            && op_ge_isize_i32_0(&Range::max(optional_Range::op_arrow(&raw mut rhs_range)), &0);
                    let lhs_can_be_neg =
                        op_lt_isize_i32_0(&Range::min(optional_Range::op_arrow(&raw mut lhs_range)), &0);
                    let rhs_can_be_neg =
                        op_lt_isize_i32_0(&Range::min(optional_Range::op_arrow(&raw mut rhs_range)), &0);
                    let can_be_neg_zero: bool =
                        (lhs_can_be_zero && rhs_can_be_neg) || (rhs_can_be_zero && lhs_can_be_neg);
                    if !can_be_neg_zero {
                        return Self::ReplaceWith_Int32Multiply(
                            this,
                            initializer_list_ValueNode_ptr {
                                __begin_: &[
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                                ] as *const [*mut ValueNode; 2]
                                    as *const *mut ValueNode,
                                __size_: 2,
                            },
                        );
                    }
                }
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_3(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_4(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        // x % (2^k) == x & (2^k - 1) for x >= 0, and neither the minus-zero nor
        // the zero-divisor deopt can fire. The result of % follows the sign of the
        // dividend, so a negative divisor of the same magnitude reduces the same way.
        let mut rhs_cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if rhs_cst.__Cr_to_bool_const_7d003() {
            let abs_rhs: isize = if *optional_i32::__Cr_op_deref_ddeea(&raw mut rhs_cst) < 0 {
                (*optional_i32::__Cr_op_deref_ddeea(&raw mut rhs_cst) as isize).wrapping_neg()
            } else {
                *optional_i32::__Cr_op_deref_ddeea(&raw mut rhs_cst) as isize
            };
            if IsPowerOfTwo_isize(abs_rhs) {
                let mut lhs_range =
                    Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
                if optional_Range::to_bool(&raw const lhs_range) {
                    if (*optional_Range::op_arrow(&raw mut lhs_range)).IsInt32()
                        && *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(optional_Range::op_arrow(
                            &raw mut lhs_range,
                        ))) >= 0
                    {
                        return Self::ReplaceWith_Int32BitwiseAnd(
                            this,
                            initializer_list_ValueNode_ptr {
                                __begin_: &[
                                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                                    MaglevReducer_MaglevGraphOptimizer::GetInt32Constant(
                                        &raw mut (*this).reducer_,
                                        abs_rhs.wrapping_sub(1) as i32,
                                    ) as *mut ValueNode,
                                ] as *const [*mut ValueNode; 2]
                                    as *const *mut ValueNode,
                                __size_: 2,
                            },
                        );
                    }
                }
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32BitwiseAnd(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_6(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32BitwiseOr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_7(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32BitwiseXor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_8(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ShiftLeft(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_9(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ShiftRight(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_10(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_11(this, &raw mut (*node).base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_12(this, &raw mut (*node).base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_13(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_14(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        let mut range =
            Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            // TODO(victorgomes): We should actually DCHECK(IsInt32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if (*optional_Range::op_arrow(&raw mut range)).IsInt32()
                && *optional_isize::__Cr_op_deref_b9b66(&mut Range::max(optional_Range::op_arrow(&raw mut range)))
                    != 2147483647
            {
                return Self::ReplaceWith_Int32Increment(
                    this,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldInt32Operation_15(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        let mut range =
            Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        if optional_Range::to_bool(&raw const range) {
            // TODO(victorgomes): We should actually DCHECK(IsInt32) here, but the range
            // seems to sometimes be bigger than int32, I guess it is because we are
            // missing some refinement in the range analysis.
            if (*optional_Range::op_arrow(&raw mut range)).IsInt32()
                && *optional_isize::__Cr_op_deref_b9b66(&mut Range::min(optional_Range::op_arrow(&raw mut range)))
                    != (-2147483647i32).wrapping_sub(1) as isize
            {
                return Self::ReplaceWith_Int32Decrement(
                    this,
                    initializer_list_ValueNode_ptr {
                        __begin_: &[NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)]
                            as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                );
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result =
            MaglevReducer_MaglevGraphOptimizer::TryFoldInt32CompareOperation_Operation_ValueNode_ptr_ValueNode_ptr(
                &raw mut (*this).reducer_,
                Int32Compare::operation(node),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
            );
        if result.to_bool() {
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetBooleanConstant(
                    &raw mut (*this).reducer_,
                    *optional_bool::__Cr_value_e195a(&raw mut result),
                ) as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitInt32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
        );
        if cst.__Cr_to_bool_const_7d003() {
            let value: bool = *optional_i32::value(&raw mut cst) != 0;
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetBooleanConstant(
                    &raw mut (*this).reducer_,
                    if Int32ToBoolean::flip(node) { !value } else { value },
                ) as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            return Self::ReplaceWith(
                this,
                &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(
                    &raw mut (*this).reducer_,
                    abs_f64(Float64::get_scalar(optional_Float64::value(&raw mut cst))),
                ))
                .base
                .base
                .base
                .base,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_0(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_1(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_2(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_3(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_5(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_4(this, &raw mut (*node).base.base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut _res = Self::TryFoldFloat64Operation_13(this, &raw mut (*node).base.base.base.base);
        if _res.to_bool() {
            return *optional_ProcessResult::op_deref(&raw mut _res);
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            Float64RoundToFloat32::ValueInput(node).node(),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional_Float64::value(&raw mut cst)) as f32;
            return Self::ReplaceWith(
                this,
                &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(
                    &raw mut (*this).reducer_,
                    value as f64,
                ))
                .base
                .base
                .base
                .base,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let mut value = Float64::get_scalar(optional_Float64::value(&raw mut cst));
            match Float64Round::kind(node) {
                float64_round_kind::kFloor => {
                    value = rt::math::floor(value);
                }
                float64_round_kind::kCeil => {
                    value = rt::math::ceil(value);
                }
                float64_round_kind::kTrunc => {
                    value = rt::math::trunc(value);
                }
                float64_round_kind::kNearest => return process_result::kContinue,
                _ => {}
            }
            return Self::ReplaceWith(
                this,
                &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(&raw mut (*this).reducer_, value))
                    .base
                    .base
                    .base
                    .base,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result =
            MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64CompareOperation_Operation_ValueNode_ptr_ValueNode_ptr(
                &raw mut (*this).reducer_,
                Float64Compare::operation(node),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
            );
        if result.to_bool() {
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetBooleanConstant(
                    &raw mut (*this).reducer_,
                    *optional_bool::__Cr_value_e195a(&raw mut result),
                ) as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64SameValue(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut left = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumber,
        );
        if !left.to_bool() {
            return process_result::kContinue;
        }
        let mut right = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
            node_type::kNumber,
        );
        if !right.to_bool() {
            return process_result::kContinue;
        }
        Self::ReplaceWith(
            this,
            MaglevReducer_MaglevGraphOptimizer::GetBooleanConstant(
                &raw mut (*this).reducer_,
                Object::SameNumberValue(
                    Float64::get_scalar(optional_Float64::op_arrow(&raw mut left)),
                    Float64::get_scalar(optional_Float64::op_arrow(&raw mut right)),
                ),
            ) as *mut ValueNode,
        )
    }

    pub unsafe fn VisitFloat64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional_Float64::value(&raw mut cst));
            let boolean_value: bool = value != 0.0 && !isnan_f64(value);
            return Self::ReplaceWith(
                this,
                MaglevReducer_MaglevGraphOptimizer::GetBooleanConstant(
                    &raw mut (*this).reducer_,
                    if Float64ToBoolean::flip(node) { !boolean_value } else { boolean_value },
                ) as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64Min(
            &raw mut (*this).reducer_,
            Float64Min::LeftInput(node).node(),
            Float64Min::RightInput(node).node(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64Max(
            &raw mut (*this).reducer_,
            Float64Max::LeftInput(node).node(),
            Float64Max::RightInput(node).node(),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64Ieee754Unary(
            &raw mut (*this).reducer_,
            Float64Ieee754Unary::ieee_function(node),
            NodeBase::input_node(&raw mut (*node).base.base, 0),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let res = MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64Ieee754Binary(
            &raw mut (*this).reducer_,
            Float64Ieee754Binary::ieee_function(node),
            NodeBase::input_node(&raw mut (*node).base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base, 1),
        );
        if IsDoneWithValue_MaybeReduceResult(res) {
            return Self::ReplaceWith(this, Value_MaybeReduceResult(res));
        } else if IsDoneWithAbort_MaybeReduceResult(res) {
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            return Self::ReplaceWith(
                this,
                &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(
                    &raw mut (*this).reducer_,
                    rt::math::sqrt(Float64::get_scalar(optional_Float64::value(&raw mut cst))),
                ))
                .base
                .base
                .base
                .base,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitBigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitBigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitBigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitGenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitGenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitBuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitBuiltinStringPrototypeCharCodeOrCodePointAt(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitNewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitMapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitMapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitSetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitWeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitStringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitProcessWasmArgument(
        this: *mut Self,
        p1: *mut ProcessWasmArgument,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Identity node used to carry an eager deopt frame state for JS-to-Wasm
        // wrapper inlining (crbug.com/493307329). No optimization needed.
        process_result::kContinue
    }

    pub unsafe fn VisitAbort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitTrap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitReturn(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitDeopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitThrow(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitSwitch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfSmi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if NodeBase::Is_SmiConstant(&raw const (*input).base.base) {
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, true);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfRootConstant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if NodeBase::Is_RootConstant(&raw const (*input).base.base) {
            let match_: bool = RootConstant::index(NodeBase::Cast_RootConstant(&raw mut (*input).base.base))
                == BranchIfRootConstant::root_index(node);
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        if IsConstantNode(NodeBase::opcode(&raw const (*input).base.base)) {
            if ValueNode::IsAnyHoleConstant(input) {
                return Self::AbortBlock(this, ProcessingState::block(state), abort_reason::kUnreachable);
            }
            let condition = FromConstantToBool(
                MaglevReducer_MaglevGraphOptimizer::local_isolate(&raw const (*this).reducer_),
                input,
            );
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, condition);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            BranchIfInt32ToBooleanTrue::ConditionInput(node).node(),
        );
        if cst.__Cr_to_bool_const_7d003() {
            let condition_value: bool = *optional_i32::value(&raw mut cst) != 0;
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                condition_value,
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetInt32Constant(
            &raw mut (*this).reducer_,
            BranchIfInt32BitwiseAndNonZero::ValueInput(node).node(),
        );
        if cst.__Cr_to_bool_const_7d003() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional_i32::value(&raw mut cst) & BranchIfInt32BitwiseAndNonZero::mask(node)) != 0,
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetIntPtrConstant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
        );
        if cst.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional_isize::__Cr_value_db83f(&raw mut cst) != 0,
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetFloat64Constant(
            &raw mut (*this).reducer_,
            BranchIfFloat64ToBooleanTrue::ConditionInput(node).node(),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let value = Float64::get_scalar(optional_Float64::value(&raw mut cst));
            let condition_value: bool = value != 0.0 && !isnan_f64(value);
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                condition_value,
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfHoleyFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
            &raw mut (*this).reducer_,
            BranchIfHoleyFloat64ToBooleanTrue::ConditionInput(node).node(),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            let mut result = false;
            if (*optional_Float64::value(&raw mut cst)).is_undefined_or_hole_nan() {
                result = false;
            } else {
                let value = Float64::get_scalar(optional_Float64::value(&raw mut cst));
                result = value != 0.0 && !isnan_f64(value);
            }
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, result);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional_Float64::value(&raw mut cst)).is_undefined_or_hole_nan(),
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfFloat64IsHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut cst = MaglevReducer_MaglevGraphOptimizer::TryGetHoleyFloat64Constant(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            node_type::kNumberOrOddball,
        );
        if cst.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                (*optional_Float64::value(&raw mut cst)).is_undefined_or_hole_nan(),
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfReferenceEqual(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let left = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let right = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if left == right {
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, true);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(mrcvtl): We could try to fold this if index and length are constant.
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfInt32Compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result =
            MaglevReducer_MaglevGraphOptimizer::TryFoldInt32CompareOperation_Operation_ValueNode_ptr_ValueNode_ptr(
                &raw mut (*this).reducer_,
                BranchIfInt32Compare::operation(node),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
            );
        if result.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional_bool::__Cr_value_e195a(&raw mut result),
            );
            return process_result::kRevisit;
        }
        let mut r1 = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        let mut r2 = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
        if optional_Range::to_bool(&raw const r1) && optional_Range::to_bool(&raw const r2) {
            let condition = AssertConditionFromOperation(BranchIfInt32Compare::operation(node), false);
            let mut result = TryFoldCompareWithRanges(
                condition,
                *optional_Range::op_deref(&raw mut r1),
                *optional_Range::op_deref(&raw mut r2),
            );
            if result.to_bool() {
                Self::FoldBranch(
                    this,
                    ProcessingState::block(state),
                    &raw mut (*node).base.base.base.base,
                    *optional_bool::__Cr_value_e195a(&raw mut result),
                );
                return process_result::kRevisit;
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfUint32Compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result = MaglevReducer_MaglevGraphOptimizer::TryFoldUint32CompareOperation_ValueNode_ptr(
            &raw mut (*this).reducer_,
            BranchIfUint32Compare::operation(node),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
        );
        if result.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional_bool::__Cr_value_e195a(&raw mut result),
            );
            return process_result::kRevisit;
        }
        let mut r1 = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0));
        let mut r2 = Self::GetRange(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1));
        if optional_Range::to_bool(&raw const r1) && optional_Range::to_bool(&raw const r2) {
            let condition = AssertConditionFromOperation(BranchIfUint32Compare::operation(node), true);
            let mut result = TryFoldCompareWithRanges(
                condition,
                *optional_Range::op_deref(&raw mut r1),
                *optional_Range::op_deref(&raw mut r2),
            );
            if result.to_bool() {
                Self::FoldBranch(
                    this,
                    ProcessingState::block(state),
                    &raw mut (*node).base.base.base.base,
                    *optional_bool::__Cr_value_e195a(&raw mut result),
                );
                return process_result::kRevisit;
            }
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfFloat64Compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut result =
            MaglevReducer_MaglevGraphOptimizer::TryFoldFloat64CompareOperation_Operation_ValueNode_ptr_ValueNode_ptr(
                &raw mut (*this).reducer_,
                BranchIfFloat64Compare::operation(node),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
            );
        if result.to_bool() {
            Self::FoldBranch(
                this,
                ProcessingState::block(state),
                &raw mut (*node).base.base.base.base,
                *optional_bool::__Cr_value_e195a(&raw mut result),
            );
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_HeapObject(
            &raw mut (*this).reducer_,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_: bool = ObjectRef::IsUndefined(OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(
                &mut cst.op_arrow(),
            ) as *const ObjectRef)
                || ObjectRef::IsNull(
                    OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut cst.op_arrow()) as *const ObjectRef
                );
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return process_result::kRevisit;
        }
        if NodeBase::Is_RootConstant(&raw const (*input).base.base) {
            let index = RootConstant::index(NodeBase::Cast_RootConstant(&raw mut (*input).base.base));
            let match_: bool = index == root_index::kUndefinedValue || index == root_index::kNullValue;
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfUndetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_HeapObject(
            &raw mut (*this).reducer_,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_ = MapRef::is_undetectable(&HeapObjectRef::map(
                OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut cst.op_arrow()),
                Self::broker(this),
            ));
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitBranchIfJSReceiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let input = NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0);
        let cst = MaglevReducer_MaglevGraphOptimizer::TryGetConstant_HeapObject(
            &raw mut (*this).reducer_,
            input,
            std::ptr::null_mut::<*mut ValueNode>(),
        );
        if cst.to_bool() {
            let match_ = MapRef::IsJSReceiverMap(&HeapObjectRef::map(
                OptionalHeapObjectRef_ArrowOperatorHelper::op_arrow(&mut cst.op_arrow()),
                Self::broker(this),
            ));
            Self::FoldBranch(this, ProcessingState::block(state), &raw mut (*node).base.base.base.base, match_);
            return process_result::kRevisit;
        }
        process_result::kContinue
    }

    pub unsafe fn VisitJump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitCheckpointedJump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        process_result::kContinue
    }

    pub unsafe fn VisitAssertRangeInt32(
        this: *mut Self,
        p1: *mut AssertRangeInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitAssertRangeFloat64(
        this: *mut Self,
        p1: *mut AssertRangeFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    pub unsafe fn VisitFloat64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Don't do anything.
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::Is_ChangeInt32ToFloat64(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::ReplaceWith(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitTruncateHoleyFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::Is_ChangeInt32ToHoleyFloat64(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::ReplaceWith(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        process_result::kContinue
    }

    // TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    // input as not been unwrapped.
    pub unsafe fn VisitTruncateCheckedNumberAsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::Is_Int32ToNumber(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::ReplaceWith(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        if MaglevReducer_MaglevGraphOptimizer::CheckType(
            &raw mut (*this).reducer_,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            node_type::kNumber,
            std::ptr::null_mut::<NodeType>(),
        ) {
            return Self::OverwriteWith(this, opcode::kTruncateUnsafeNumberAsSafeIntToInt32);
        }
        process_result::kContinue
    }

    // TODO(victorgomes): Use UNTAGGING_CASE and investigating why Int32ToNumber as
    // input as not been unwrapped.
    pub unsafe fn VisitTruncateUnsafeNumberAsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(b/424157317): Optimize.
        if NodeBase::Is_Int32ToNumber(
            &raw const (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
        ) {
            return Self::ReplaceWith(
                this,
                NodeBase::input_node(
                    &raw mut (*NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0)).base.base,
                    0,
                ),
            );
        }
        process_result::kContinue
    }

    pub unsafe fn VisitJumpLoop(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) -> ProcessResult {
        // We need to unwrap backedges of loop phis (since it's possible that they
        // weren't identities when the loop header was visited initially, but they
        // later became Identities while visiting the loop's body).
        let loop_header = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        if BasicBlock::has_phi(loop_header) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(loop_header);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                let mut i: i32 = 0;
                while i < NodeBase::input_count(&raw const (*phi).base.base) {
                    'next: {
                        let input: *mut ValueNode = NodeBase::input(&raw mut (*phi).base.base, i).node();
                        if input.is_null() {
                            break 'next;
                        }
                        NodeBase::change_input(&raw mut (*phi).base.base, i, ValueNode::UnwrapIdentities(input));
                    }
                    i = i.wrapping_add(1);
                }
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        (*this).loop_depth_ = (*this).loop_depth_.wrapping_sub(1);
        process_result::kContinue
    }

    pub unsafe fn VisitDeadValue(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // DeadValues are unreachable, so we truncate the block now.
        Self::AbortAndTruncate(this, abort_reason::kUnreachable)
    }

    pub unsafe fn VisitConstantGapMove(
        this: *mut Self,
        node: *mut ConstantGapMove,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitGapMove(this: *mut Self, node: *mut GapMove, p2: *const ProcessingState) -> ProcessResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitInt32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitVirtualObject(
        this: *mut Self,
        node: *mut VirtualObject,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphOptimizer {
    pub reducer_: MaglevReducer_MaglevGraphOptimizer,
    pub kna_processor_: *mut RecomputeKnownNodeAspectsProcessor,
    pub ranges_: *mut NodeRanges,
    pub loop_depth_: i32,
    // Range analysis doesn't support changing/updating a range in the middle of
    // the block, it only records entry/exit block ranges. We use a separate map
    // for refinements done in the middle of the block.
    pub block_range_refinements_: ZoneMap_ValueNode_ptr_Range,
    // Identities removed from the graph, whose forwarding use is dropped in
    // PostProcessGraph. See VisitIdentity.
    pub removed_identities_: ZoneVector_Identity_ptr,
    pub current_node_: *mut NodeBase,
}

impl rt::Destroy for MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevGraphOptimizer) { MaglevGraphOptimizer::dtor(this) }
}

impl MaglevGraphOptimizer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMap_ValueNode_ptr_Range::dtor(&raw mut (*this).block_range_refinements_);
        MaglevReducer_MaglevGraphOptimizer::dtor(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap_ptr(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitTransitionElementsKindOrCheckMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Compare_ptr(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Compare(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericAdd_ptr(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericAdd(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckMapsWithAlreadyLoadedMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiTagIntPtr(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements_ptr(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitMaybeGrowFastElements(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32DivideWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation_ptr(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitBigIntBinaryOperation(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SetContinuationPreservedEmbedderData_ptr(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitSetContinuationPreservedEmbedderData(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GetIterator_ptr(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitGetIterator(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual_ptr(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericLessThanOrEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfFloat64IsHole(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfToBooleanTrue(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField_ptr(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadTaggedField(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_AssertInt32_ptr(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssertInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssumeMap_ptr(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssumeMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant_ptr(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitUint32Constant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfInt32Compare(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadUnsignedIntTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary_ptr(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitFloat64Ieee754Unary(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal_ptr(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadGlobal(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual_ptr(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericStrictEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadUnsignedIntConstantTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32AbsWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedNumberOrOddballToUint8Clamped(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs_ptr(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitConstructForwardVarargs(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64AsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateHoleyFloat64AsSafeIntToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckJSReceiverOrNullOrUndefined(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Dead_ptr(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitDead(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol_ptr(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckSymbol(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole_ptr(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckNotHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual_ptr(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTaggedEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfFloat64IsUndefinedOrHole(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot_ptr(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadContextSlot(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore_ptr(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitGeneratorStore(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeIntPtrToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32_ptr(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckValueEqualsInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiTagInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckMapsWithMigrationAndDeopt(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction_ptr(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallKnownJSFunction(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult_ptr(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckDerivedConstructResult(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove_ptr(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitConstantGapMove(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitThrowReferenceErrorIfTdzHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiUntag(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadInt32_ptr(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeUint32ToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt_ptr(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitHandleNoHeapWritesInterrupt(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeNumberToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadDoubleConstantTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreIntTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Trap_ptr(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitTrap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckSmi_ptr(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateClosure_ptr(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateClosure(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray_ptr(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitObjectIsArray(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock_ptr(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitAllocationBlock(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedFloat64ToSmiSizedInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ToObject_ptr(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitToObject(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt_ptr(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Sqrt(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString_ptr(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckValueEqualsString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Deopt_ptr(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitDeopt(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue_ptr(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckDynamicValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ForInNext_ptr(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitForInNext(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual_ptr(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericGreaterThanOrEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject_ptr(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckHeapObject(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap_ptr(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckHomomorphicMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext_ptr(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateFunctionContext(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64_ptr(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64ToSilencedFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_RootConstant_ptr(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitRootConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_DeadValue_ptr(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitDeadValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32AddWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Add_ptr(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Add(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFixedHoleyDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStoreFixedHoleyDoubleArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements_ptr(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateFastArrayElements(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate_ptr(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitBigIntNegate(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitBuiltinStringPrototypeCharCodeOrCodePointAt(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreInt32_ptr(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable_ptr(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfUndetectable(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread_ptr(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCallWithSpread(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric_ptr(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitGetKeyedGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckUint32IsSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericShiftRightLogical(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Add_ptr(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Add(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength_ptr(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadEnumCacheLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32MultiplyWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode(this, node, state);
        let result = Self::VisitPhi(this, node, state);
        Self::PostProcessNode(this, node);
        result
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue_ptr(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base, state);
        let result = Self::VisitReturnedValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringSubstring_ptr(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringSubstring(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore_ptr(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitExtendPropertiesBackingStore(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds_ptr(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckTypedArrayBounds(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32BitwiseAnd(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric_ptr(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadNamedGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean_ptr(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64ToBoolean(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Subtract(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength_ptr(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUpdateJSArrayLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver_ptr(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitConvertReceiver(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedHoleyFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement_ptr(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Decrement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded_ptr(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitMigrateMapIfNeeded(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadSignedIntConstantTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitHoleyFloat64ToTagged(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeInt32ToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight_ptr(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericShiftRight(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckString_ptr(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringConcat_ptr(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringConcat(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreDoubleTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan_ptr(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericLessThan(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericBitwiseOr(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined_ptr(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitConvertHoleToUndefined(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode_ptr(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitBuiltinStringFromCharCode(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Throw_ptr(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitThrow(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting_ptr(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitMajorGCForCompilerTesting(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement_ptr(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiDecrement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Switch_ptr(
        this: *mut Self,
        node: *mut Switch,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitSwitch(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric_ptr(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSetKeyedGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue_ptr(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitGetSecondReturnedValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_RegisterInput_ptr(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitRegisterInput(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral_ptr(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateShallowArrayLiteral(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan_ptr(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericGreaterThan(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_RestLength_ptr(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitRestLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap_ptr(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitConsStringMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Constant_ptr(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Constant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric_ptr(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitDefineKeyedOwnGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Retain_ptr(
        this: *mut Self,
        node: *mut Retain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitRetain(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Construct_ptr(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitConstruct(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckMaps_ptr(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckMaps(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength_ptr(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitArgumentsLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin_ptr(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallKnownBuiltin(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable_ptr(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTestUndetectable(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32ModulusWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64CountLeadingZeros(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericBitwiseAnd(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedNumberToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper_ptr(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnwrapStringWrapper(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32_ptr(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssertRangeInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition_ptr(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckInt32Condition(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged_ptr(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64ToTagged(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeFloat64ToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericDivide_ptr(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericDivide(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber_ptr(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitIntPtrToNumber(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateCheckedNumberAsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateCheckedNumberAsSafeIntToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_InitialValue_ptr(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitInitialValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StringAt_ptr(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringAt(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreMap_ptr(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreMap(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeUint32ToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds_ptr(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfTypedArrayBounds(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32CountLeadingZeros(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber_ptr(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUint32ToNumber(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32BitwiseOr(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi_ptr(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckIntPtrIsSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction_ptr(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCallKnownApiFunction(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreContextSlotWithWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitHoleyFloat64IsUndefinedOrHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement_ptr(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericIncrement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled_ptr(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssertPeeled(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCheckedNumberOrOddballToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_HeapConstant_ptr(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitHeapConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ToString_ptr(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32ToString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreFloat64ContextCell(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric_ptr(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitDefineNamedOwnGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericBitwiseNot(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField_ptr(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadDictionaryField(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Abort_ptr(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitAbort(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet_ptr(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitWeakMapPrototypeGet(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCheckedNumberOrOddballToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiTagHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUint32ToUint8Clamped(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType_ptr(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckInstanceType(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringSlice_ptr(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringSlice(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiTagFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32ShiftLeft(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeHoleyFloat64ToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant_ptr(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitIntPtrConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract_ptr(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Subtract(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Call_ptr(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCall(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitUnsafeNumberOrOddballToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedIntPtrToUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString_ptr(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedInternalizedString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckValue_ptr(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32NegateWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedUint32ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStoreFixedDoubleArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl_ptr(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringLocaleCompareIntl(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadHoleyFixedDoubleArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadFixedDoubleArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult_ptr(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckConstructResult(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck_ptr(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitFunctionEntryStackCheck(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiSizedInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty_ptr(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitDeleteProperty(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32BitwiseXor(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber_ptr(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32ToNumber(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32ShiftRight(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeFloat64ToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateFloat64AsSafeIntToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssumeType_ptr(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base, state);
        let result = Self::VisitAssumeType(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallRuntime_ptr(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallRuntime(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_ToString_ptr(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitToString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid_ptr(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckTypedArrayValid(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert_ptr(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitTurbofanStaticAssert(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckFloat64IsSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64SpeculateSafeAdd(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot_ptr(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitToBooleanLogicalNot(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral_ptr(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateObjectLiteral(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64NotHoleOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckHoleyFloat64NotHoleOrUndefined(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadFixedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi_ptr(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfSmi(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32ToUint8Clamped(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared_ptr(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckCacheIndicesNotCleared(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericEqual_ptr(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfHoleyFloat64ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfHoleyFloat64ToBooleanTrue(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedInt32ToUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject_ptr(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitGetTemplateObject(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiTagUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedNumberToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreTrustedPointerFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreTrustedPointerFieldWithWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply_ptr(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericMultiply(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTaggedCountLeadingZeros(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericBitwiseXor(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft_ptr(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericShiftLeft(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements_ptr(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitArgumentsElements(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfFloat64ToBooleanTrue(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiTagIntPtr(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas_ptr(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSetPrototypeHas(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiTagFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric_ptr(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadNamedFromSuperGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind_ptr(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTransitionElementsKind(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements_ptr(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitEnsureWritableFastElements(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GapMove_ptr(
        this: *mut Self,
        node: *mut GapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitGapMove(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell_ptr(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreSmiContextCell(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedIntPtrToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined_ptr(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckNotUndefined(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfInt32ToBooleanTrue(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure_ptr(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFastCreateClosure(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Increment_ptr(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Increment(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf_ptr(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitTestTypeOf(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitJumpLoop(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateUnsafeNumberAsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateUnsafeNumberAsSafeIntToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallSelf_ptr(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallSelf(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray_ptr(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitAllocateElementsArray(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread_ptr(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitConstructWithSpread(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32SubtractWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadDoubleTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_DebugBreak_ptr(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitDebugBreak(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateHoleyFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTruncateUint32ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitUnsafeNumberOrOddballToHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement_ptr(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreInt32DataViewElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual_ptr(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTaggedNotEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SmiConstant_ptr(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSmiConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32MultiplyOverflownBits(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare_ptr(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitForInPrepare(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer_ptr(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadDataViewDataPointer(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Negate_ptr(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Negate(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Abs_ptr(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Abs(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32_ptr(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64RoundToFloat32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue_ptr(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckFloat64SameValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadUint32DataViewElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64ToString_ptr(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64ToString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain_ptr(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitHasInPrototypeChain(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32DecrementWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs_ptr(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallForwardVarargs(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64_ptr(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitThrowSuperNotCalledIfTdzHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant_ptr(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTrustedConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump_ptr(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckpointedJump(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32IncrementWithOverflow(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Multiply(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreIntConstantTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LogicalNot_ptr(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLogicalNot(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric_ptr(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitToNumberOrNumeric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells_ptr(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadContextSlotNoCells(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin_ptr(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitCallBuiltin(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Jump_ptr(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitJump(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeHoleyFloat64ToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball_ptr(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckStringOrOddball(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_VirtualObject_ptr(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification_NodeBase_ptr::new(&raw mut (*this).current_node_, node as *mut NodeBase));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitVirtualObject(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreTaggedFieldWithWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfFloat64Compare(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ToName_ptr(
        this: *mut Self,
        node: *mut ToName,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitToName(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare_ptr(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitBigIntCompare(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreDoubleConstantTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckHoleyFloat64IsSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop_ptr(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitReduceInterruptBudgetForLoop(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral_ptr(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateArrayLiteral(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument_ptr(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitProcessWasmArgument(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitHoleyFloat64Constant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfInt32BitwiseAndNonZero(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadDoubleDataViewElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper_ptr(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckStringOrStringWrapper(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength_ptr(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadDataViewByteLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided_ptr(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssertEscapeAnalysisElided(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Divide_ptr(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Divide(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary_ptr(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitFloat64Ieee754Binary(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable_ptr(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckDetectableCallable(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64_ptr(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitAssertRangeFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract_ptr(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericSubtract(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64ToUint8Clamped(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiTagHoleyFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex_ptr(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadTaggedFieldByFieldIndex(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf_ptr(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringIndexOf(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf_ptr(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTestInstanceOf(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiTagUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag_ptr(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiUntag(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor_ptr(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitThrowIfNotSuperConstructor(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral_ptr(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateShallowObjectLiteral(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfIntPtrToBooleanTrue(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericModulus_ptr(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericModulus(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation_ptr(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInlinedAllocation(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus_ptr(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Modulus(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Round_ptr(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitFloat64Round(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreTaggedFieldNoWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Max_ptr(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Max(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringEqual_ptr(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitStringEqual(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate_ptr(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitFloat64Exponentiate(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeSmiTagInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue_ptr(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64SameValue(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean_ptr(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32ToBoolean(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister_ptr(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitGeneratorRestoreRegister(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreInt32ContextCell(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_NumberToString_ptr(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitNumberToString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds_ptr(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckJSDataViewBounds(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreDoubleDataViewElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedFloat64ToUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike_ptr(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCallWithArrayLike(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitLoadInt32DataViewElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedHoleyFloat64ToSmiSizedInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFixedArrayElementNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreFixedArrayElementNoWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply_ptr(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Multiply(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet_ptr(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitMapPrototypeGet(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Identity_ptr(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitIdentity(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateCheckedNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitTruncateCheckedNumberOrOddballToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Constant_ptr(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitInt32Constant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType_ptr(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckMaglevType(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate_ptr(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericExponentiate(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Compare_ptr(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32Compare(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32Divide_ptr(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitInt32Divide(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GetContinuationPreservedEmbedderData_ptr(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitGetContinuationPreservedEmbedderData(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole_ptr(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreFixedDoubleArrayHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedHoleyFloat64ToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperAlreadyCalledIfNotTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitThrowSuperAlreadyCalledIfNotTdzHole(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull_ptr(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfUndefinedOrNull(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckInt32IsSmi(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex_ptr(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedObjectToIndex(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ToBoolean_ptr(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitToBoolean(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement_ptr(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedSmiIncrement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckMapsWithMigration(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual_ptr(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfReferenceEqual(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64_ptr(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_NewConsString_ptr(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitNewConsString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateUnsafeNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitTruncateUnsafeNumberOrOddballToInt32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_Return_ptr(
        this: *mut Self,
        node: *mut Return,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitReturn(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant_ptr(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfRootConstant(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise_ptr(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitFulfillPromise(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckNumber_ptr(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitCheckNumber(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal_ptr(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStoreGlobal(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver_ptr(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfJSReceiver(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitChangeInt32ToFloat64(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key_ptr(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitMapPrototypeGetInt32Key(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericNegate_ptr(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericNegate(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric_ptr(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSetNamedGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32_ptr(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitUnsafeInt32ToUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32ShiftRightLogical(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement_ptr(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitGenericDecrement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SmiToString_ptr(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSmiToString(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn_ptr(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitReduceInterruptBudgetForReturn(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric_ptr(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStoreInArrayLiteralGeneric(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StringLength_ptr(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitStringLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable_ptr(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitThrowIfNotCallable(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadSignedIntTypedArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral_ptr(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCreateRegExpLiteral(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean_ptr(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitIntPtrToBoolean(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage_ptr(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitSetPendingMessage(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement_ptr(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitTransitionAndStoreArrayElement(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64Min_ptr(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitFloat64Min(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_StoreFixedArrayElementWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        let result = Self::VisitStoreFixedArrayElementWithWriteBarrier(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength_ptr(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        let result = Self::VisitLoadTypedArrayLength(this, node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        result
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant_ptr(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitTaggedIndexConstant(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitInt32BitwiseNot(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::VisitBranchIfUint32Compare(this, node, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base,
        ));
        Self::UnwrapInputs(this);
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::VisitCheckedHoleyFloat64ToUint32(this, node, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn is_tracing(this: *const Self) -> bool {
        (*v8_flags.p()).trace_maglev_graph_optimizer.to_bool()
            && MaglevCompilationInfo::is_tracing_enabled(Graph::compilation_info(
                MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_),
            ))
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        RecomputeKnownNodeAspectsProcessor::known_node_aspects((*this).kna_processor_)
    }

    #[inline]
    pub unsafe fn TakeKnownNodeAspects(this: *mut Self) -> unique_ptr_KnownNodeAspects_Deleter {
        RecomputeKnownNodeAspectsProcessor::TakeKnownNodeAspects((*this).kna_processor_)
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(this: *mut Self, mut known_node_aspects: unique_ptr_KnownNodeAspects_Deleter) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        RecomputeKnownNodeAspectsProcessor::set_known_node_aspects(
            (*this).kna_processor_,
            unique_ptr_KnownNodeAspects_Deleter::new(&raw mut known_node_aspects),
        );
    }

    // GetDeoptFrameForEagerDeopt can only clone an existing eager deopt frame, so
    // reductions of nodes that don't have one must not emit eager deopting nodes.
    #[inline]
    pub unsafe fn CanEagerDeopt(this: *const Self) -> bool {
        NodeBase::properties((*this).current_node_).has_eager_deopt_info()
    }

    // Called by the reducer for every node emitted while lowering. Such nodes
    // (e.g. the specific call a generic call is reduced to) bypass
    // PostProcessNode, so mirror its allocation-folding barrier here: a
    // side-effecting node must stop folding into the current allocation block.
    #[inline]
    pub unsafe fn MarkPossibleSideEffect_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_81b6(this: *mut Self, node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMaps(this: *mut Self, node: *mut CheckMaps) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckSmi(this: *mut Self, node: *mut CheckSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckString(this: *mut Self, node: *mut CheckString) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_e735(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringAt(this: *mut Self, node: *mut StringAt) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringEqual(this: *mut Self, node: *mut StringEqual) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringLocaleCompareIntl(this: *mut Self, node: *mut StringLocaleCompareIntl) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringSlice(this: *mut Self, node: *mut StringSlice) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringSubstring(this: *mut Self, node: *mut StringSubstring) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_5c2a(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) {
        MaglevReducer_MaglevGraphOptimizer::ClearCurrentAllocationBlock(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn DeoptAndTruncate(this: *mut Self, reason: DeoptimizeReason) -> ProcessResult {
        let result = MaglevReducer_MaglevGraphOptimizer::EmitUnconditionalDeopt(&raw mut (*this).reducer_, reason);
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    #[inline]
    pub unsafe fn RemoveCheckOrDeopt(this: *mut Self, passed: bool, reason: DeoptimizeReason) -> ProcessResult {
        if passed { Self::RemoveCurrentNode(this) } else { Self::DeoptAndTruncate(this, reason) }
    }

    #[inline]
    pub unsafe fn ThrowAndTruncate(this: *mut Self, function: Throw_Function, input: *mut ValueNode) -> ProcessResult {
        let result = MaglevReducer_MaglevGraphOptimizer::EmitThrow(&raw mut (*this).reducer_, function, input);
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    #[inline]
    pub unsafe fn AbortAndTruncate(this: *mut Self, reason: AbortReason) -> ProcessResult {
        let result = MaglevReducer_MaglevGraphOptimizer::BuildAbort(&raw mut (*this).reducer_, reason);
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    #[inline]
    pub unsafe fn HasPendingSplice(this: *const Self) -> bool {
        MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(&raw const (*this).reducer_)
    }

    #[inline]
    pub unsafe fn TakePendingSplice(ret: *mut MaglevReducer_MaglevGraphOptimizer_PendingSplice, this: *mut Self) {
        MaglevReducer_MaglevGraphOptimizer::TakePendingSplice(ret, &raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph {
        MaglevReducer_MaglevGraphOptimizer::graph(&raw const (*this).reducer_)
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase {
        rt::check!(!(*this).current_node_.is_null(), V8_Fatal, c"(current_node_) != nullptr");
        (*this).current_node_
    }
}

// Optimizer-side Subgraph: synthesises an off-graph CFG (entry / branches /
// labels / join) and records a pending splice when it goes out of scope, so
// the GraphProcessor can stitch the new blocks into the live graph at the
// node currently being visited.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subgraph_MaglevGraphOptimizer {
    pub base: SubgraphBase_56a2,
    pub zone_: *mut Zone,
    pub blocks_: internal_ZoneVector_BasicBlock_ptr_8d3f0,
    pub saved_block_: *mut BasicBlock,
    pub saved_position_: BasicBlockPosition,
    pub saved_kna_: unique_ptr_KnownNodeAspects_Deleter,
    // Enclosing subgraph, or nullptr if this is a top-level subgraph.
    pub parent_: *mut Subgraph_MaglevGraphOptimizer,
    pub stashed_nodes_at_: ZoneVector_pair_i32_Node_ptr,
    pub stashed_nodes_at_end_: internal_ZoneVector_Node_ptr_61005,
}

impl rt::Destroy for Subgraph_MaglevGraphOptimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subgraph_MaglevGraphOptimizer) { Subgraph_MaglevGraphOptimizer::dtor(this) }
}
