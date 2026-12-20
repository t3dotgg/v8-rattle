// Copyright 2025 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-processor.cc, src/maglev/maglev-kna-processor.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::common::globals::{MaybeAssignedFlag, kMaybeAssigned, kNotAssigned};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_KnownNodeAspects_Deleter;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BasicBlockRef,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode, BuiltinStringFromCharCode,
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
    DefineNamedOwnGeneric, DeleteProperty, DeoptFrame, DeoptInfo, EnsureWritableFastElements, ExceptionHandlerInfo,
    ExtendPropertiesBackingStore, FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant,
    Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary,
    Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare,
    FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NodeTMixin_1007, NodeTMixin_7de0, NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, PropertyKey,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, ReturnedValue,
    RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage,
    SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
    StoreDoubleDataViewElement, StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole,
    StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric,
    StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement, StoreIntConstantTypedArrayElement,
    StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier,
    StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual,
    StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice, StringSubstring, Switch,
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TerminalControlNode, TestInstanceOf,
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
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet, opcode,
};
use crate::src::maglev::maglev_kna_map::KnaMap_ValueNode_ptr_ValueNode_ptr;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_ZoneCompactSet_MapRef, KnownNodeAspects, KnownNodeAspects_ContextStoreResult, NodeInfo,
    NodeInfo_AlternativeNodes, ensure_type_result,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIs, StaticTypeForMap, UnionType, node_type, node_type_is_variant,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::{MaglevReducer_a3e4, ReduceResult};
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewline, Tracer};
use crate::src::objects::elements_kind::IsRabGsabTypedArrayElementsKind;
use crate::src::objects::objects::object_conversion;
use crate::src::objects::property_details::{PropertyConstness, property_constness};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::internal_ZoneVector_BasicBlock_ptr_8d3f0;

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn OnContradiction(this: *mut Self) -> ProcessResult {
        let mut result = ReduceResult::Done();
        if NodeBase::properties(Self::current_node(this)).can_eager_deopt() {
            // TODO(marja): Ideally, we would detect the empty type already when
            // MaglevGraphOptimizer processes the node and just insert an Abort here.
            // However, the current MaglevGraphOptimizer is incomplete, and sometimes
            // this is where empty types pop up the first time, thus we need to deopt
            // gracefully.
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
        } else {
            rt::check!(NodeBase::opcode(Self::current_node(this)) == opcode::kAssumeType || NodeBase::opcode(Self::current_node(this)) == opcode::kAssumeMap || NodeBase::opcode(Self::current_node(this)) == opcode::kLoadTaggedField || NodeBase::opcode(Self::current_node(this)) == opcode::kStoreMap || NodeBase::opcode(Self::current_node(this)) == opcode::kReturnedValue || NodeBase::opcode(Self::current_node(this)) == opcode::kIdentity, V8_Fatal, c"current_node()->opcode() == Opcode::kAssumeType || current_node()->opcode() == Opcode::kAssumeMap || current_node()->opcode() == Opcode::kLoadTaggedField || current_node()->opcode() == Opcode::kStoreMap || current_node()->opcode() == Opcode::kReturnedValue || current_node()->opcode() == Opcode::kIdentity");
            result = MaglevReducer_a3e4::BuildAbort(&raw mut (*this).reducer_, abort_reason::kUnreachable);
        }
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    pub unsafe fn RecordType(this: *mut Self, node: *mut ValueNode, type_: NodeType) -> ProcessResult {
        if KnownNodeAspects::EnsureType(
            Self::known_node_aspects(this),
            Self::broker(this),
            node,
            type_,
            std::ptr::null_mut::<NodeType>(),
        ) == ensure_type_result::kContradiction
        {
            return Self::OnContradiction(this);
        }
        process_result::kContinue
    }

    pub unsafe fn RecordMaps(
        this: *mut Self,
        object: *mut ValueNode,
        maps: *const ZoneCompactSet_MapRef,
    ) -> ProcessResult {
        let mut merger = KnownMapsMerger_ZoneCompactSet_MapRef::new(Self::broker(this), Self::zone(this), maps);
        KnownMapsMerger_ZoneCompactSet_MapRef::IntersectWithKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        );
        if (*KnownMapsMerger_ZoneCompactSet_MapRef::intersect_set(&raw const merger)).is_empty() {
            return Self::OnContradiction(this);
        }
        if !KnownMapsMerger_ZoneCompactSet_MapRef::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::OnContradiction(this);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_AssumeMap_ptr(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        Self::RecordMaps(this, AssumeMap::ObjectInput(node).node(), AssumeMap::maps(node))
    }
}

pub unsafe fn AssumedOrStaticInputType_ChangeInt32ToFloat64(
    node: *mut ChangeInt32ToFloat64,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_ChangeInt32ToHoleyFloat64(
    node: *mut ChangeInt32ToHoleyFloat64,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedFloat64ToInt32(
    node: *mut CheckedFloat64ToInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedHoleyFloat64ToFloat64(
    node: *mut CheckedHoleyFloat64ToFloat64,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedHoleyFloat64ToInt32(
    node: *mut CheckedHoleyFloat64ToInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedIntPtrToInt32(
    node: *mut CheckedIntPtrToInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedNumberToFloat64(
    node: *mut CheckedNumberToFloat64,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedNumberToInt32(
    node: *mut CheckedNumberToInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedSmiTagFloat64(
    node: *mut CheckedSmiTagFloat64,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedSmiTagInt32(
    node: *mut CheckedSmiTagInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedSmiTagIntPtr(
    node: *mut CheckedSmiTagIntPtr,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedSmiTagUint32(
    node: *mut CheckedSmiTagUint32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedSmiUntag(node: *mut CheckedSmiUntag, default_type: NodeType) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_CheckedUint32ToInt32(
    node: *mut CheckedUint32ToInt32,
    default_type: NodeType,
) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_9f25(
    node: *mut TruncateCheckedNumberOrOddballToInt32,
    default_type: NodeType,
) -> NodeType {
    TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node)
}

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn ProcessNode_CheckedSmiTagInt32_ptr(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedSmiTagInt32(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedHoleyFloat64ToInt32(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_ChangeInt32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::holey_float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_holey_float64(
                NodeInfo::alternative(info),
                &raw mut (*node).base.base.base.base,
            );
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_ChangeInt32ToHoleyFloat64(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            rt::check!(NodeTMixin_7de0::opcode(&raw const (*node).base.base) == opcode::kChangeInt32ToFloat64 || NodeTMixin_7de0::opcode(&raw const (*node).base.base) == opcode::kChangeInt32ToHoleyFloat64, V8_Fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            result = MaglevReducer_a3e4::BuildAbort(&raw mut (*this).reducer_, abort_reason::kUnreachable);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedNumberToFloat64(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedSmiTagFloat64(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedUint32ToInt32(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedNumberToInt32(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedSmiTagIntPtr(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedIntPtrToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedIntPtrToInt32(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedFloat64ToInt32(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedSmiTagUint32(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiUntag_ptr(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedSmiUntag(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_TruncateCheckedNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_truncated_int32_to_number(
                NodeInfo::alternative(info),
                node as *mut ValueNode,
            );
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_9f25(node, node_type::kNumberOrOddball));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_CheckedHoleyFloat64ToFloat64(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_ChangeInt32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_ChangeInt32ToFloat64(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let mut result = ReduceResult::Done();
            rt::check!(NodeTMixin_1007::opcode(&raw const (*node).base.base) == opcode::kChangeInt32ToFloat64 || NodeTMixin_1007::opcode(&raw const (*node).base.base) == opcode::kChangeInt32ToHoleyFloat64, V8_Fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            result = MaglevReducer_a3e4::BuildAbort(&raw mut (*this).reducer_, abort_reason::kUnreachable);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        NodeInfo::IntersectType(info, CheckedNumberOrOddballToFloat64::assumed_input_type(node));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), node as *mut ValueNode);
        }
        if NodeInfo::type_(info) == node_type::kNone {
            let result =
                MaglevReducer_a3e4::EmitUnconditionalDeopt(&raw mut (*this).reducer_, deoptimize_reason::kWrongValue);
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_UnsafeNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), node as *mut ValueNode);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_UnsafeHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }
}

// Recomputes the Known Node Aspects (KNA) for the entire graph. KNA tracks
// information about nodes that can be used for optimizations, such as
// eliminating redundant checks or loads.
//
// It performs a forward data-flow analysis over the graph. Starting with
// empty KNA, it iterates through nodes in each basic block. When it
// encounters a node with potential side effects (e.g., writing to an array or
// field), it updates the KNA to reflect that some previously known information
// may no longer be valid. This updated information is then merged into
// successor basic blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputeKnownNodeAspectsProcessor {
    pub graph_: *mut Graph,
    pub known_node_aspects_: unique_ptr_KnownNodeAspects_Deleter,
    pub tracker_: *mut ReachableExceptionHandlerTracker,
    pub tracer_: Tracer,
    pub reducer_: MaglevReducer_a3e4,
    pub current_node_: *mut NodeBase,
}

impl rt::Destroy for RecomputeKnownNodeAspectsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputeKnownNodeAspectsProcessor) { RecomputeKnownNodeAspectsProcessor::dtor(this) }
}

impl RecomputeKnownNodeAspectsProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevReducer_a3e4::dtor(&raw mut (*this).reducer_);
        Tracer::dtor(&raw mut (*this).tracer_);
        unique_ptr_KnownNodeAspects_Deleter::dtor(&raw mut (*this).known_node_aspects_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, tracker: *mut ReachableExceptionHandlerTracker) {
        (*this).graph_ = graph;
        (*this).known_node_aspects_ =
            unique_ptr_KnownNodeAspects_Deleter::new_Deleter_0(std::ptr::null_mut::<rt::c_void>());
        (*this).tracker_ = tracker;
        Tracer::ctor_MaglevCompilationInfo_ptr(&raw mut (*this).tracer_, Graph::compilation_info(graph));
        MaglevReducer_a3e4::ctor(&raw mut (*this).reducer_, this, graph, std::ptr::null_mut::<MaglevCompilationUnit>());
        (*this).current_node_ = std::ptr::null_mut::<NodeBase>();
    }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
            &raw mut (*this).known_node_aspects_,
            &mut rt::scoped(KnownNodeAspects::New(Graph::kna_pool(graph))).0,
        );
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks(graph);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
        ) {
            if BasicBlock::has_state(block) {
                MergePointInterpreterFrameState::ClearKnownNodeAspects(BasicBlock::state(block));
            }
        }
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase { (*this).current_node_ }

    #[inline]
    pub unsafe fn CanEagerDeopt(this: *const Self) -> bool {
        NodeBase::properties(Self::current_node(this)).has_eager_deopt_info()
    }

    #[inline]
    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame {
        rt::check!(Self::CanEagerDeopt(this), V8_Fatal, c"CanEagerDeopt()");
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn SkipEdgeSplits(mut block: *mut BasicBlock) -> *mut BasicBlock {
        while BasicBlock::is_edge_split_block(block) {
            block = UnconditionalControlNode::target(
                &raw const (*NodeBase::Cast_Jump(BasicBlock::control_node(block) as *mut NodeBase)).base.base.base.base,
            );
        }
        block
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(victorgomes): Clean up set_current_block usage; now both
        // MaglevGraphOptimizer and RecomputeKnownNodeAspectsProcessor set it.
        MaglevReducer_a3e4::set_current_block(&raw mut (*this).reducer_, block);
        let mut is_fallthrough: bool = false;
        if BasicBlock::is_loop(block) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block)) {
            // TODO(victorgomes): Ideally, we should use the loop backedge KNA cache
            // for all loops.
            MergePointInterpreterFrameState::ClearKnownNodeAspects(BasicBlock::state(block));
            unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
                &raw mut (*this).known_node_aspects_,
                &mut rt::scoped(KnownNodeAspects::New(Graph::kna_pool((*this).graph_))).0,
            );
        } else if BasicBlock::is_loop(block) {
            unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
                &raw mut (*this).known_node_aspects_,
                &mut rt::scoped(MergePointInterpreterFrameState::TakeKnownNodeAspects(BasicBlock::state(block))).0,
            );
            let backedge_known_node_aspects = LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
            );
            if Self::is_tracing(this) {
                {
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_KnownNodeAspects(
                        TraceLogger::op_shl_TraceNewline_ref(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_fcb77(
                                TraceLogger::op_shl_TraceNewline_ref(
                                    TraceLogger::op_shl_KnownNodeAspects(
                                        TraceLogger::op_shl_TraceNewline_ref(
                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                TraceLogger::op_shl_TraceNewline_ref(
                                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                                        TraceLogger::op_shl_u32(
                                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a73bc(
                                                                t_1.live(),
                                                                c"Merging KNA at loop header B".as_ptr()
                                                                    as *const [i8; 29],
                                                            ),
                                                            BasicBlock::id(block),
                                                        ),
                                                        c":".as_ptr() as *const [i8; 2],
                                                    ),
                                                    TraceNewline { _empty: 0 },
                                                ),
                                                c"## Forward KNA:".as_ptr() as *const [i8; 16],
                                            ),
                                            TraceNewline { _empty: 0 },
                                        ),
                                        (*this).known_node_aspects_.op_deref_KnownNodeAspects_ptr_0(),
                                    ),
                                    TraceNewline { _empty: 0 },
                                ),
                                c"## Backward KNA:".as_ptr() as *const [i8; 17],
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        backedge_known_node_aspects,
                    )
                };
            }
            KnownNodeAspects::UnwrapIdentitiesAndPhisInKeys(backedge_known_node_aspects);
            KnownNodeAspects::MergeForLoop(
                (*this).known_node_aspects_.op_arrow(),
                backedge_known_node_aspects,
                Self::zone(this),
                LoopMergePointInterpreterFrameState::loop_effects(MergePointInterpreterFrameState::AsLoopHeader(
                    BasicBlock::state(block),
                )),
                LoopMergePointInterpreterFrameState::loop_has_effects(MergePointInterpreterFrameState::AsLoopHeader(
                    BasicBlock::state(block),
                )),
            );
        } else if BasicBlock::has_state(block) {
            unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
                &raw mut (*this).known_node_aspects_,
                &mut rt::scoped(MergePointInterpreterFrameState::TakeKnownNodeAspects(BasicBlock::state(block))).0,
            );
        } else if BasicBlock::is_edge_split_block(block) {
            // Clone the next available KNA.
            unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
                &raw mut (*this).known_node_aspects_,
                &mut rt::scoped(MergePointInterpreterFrameState::CloneKnownNodeAspects(BasicBlock::state(
                    Self::SkipEdgeSplits(block),
                )))
                .0,
            );
        } else {
            is_fallthrough = true;
        }
        if BasicBlock::is_exception_handler_block(block) {
            KnownNodeAspects::ClearAvailableExpressions((*this).known_node_aspects_.op_arrow());
            KnownNodeAspects::ClearTaggedKeyedProperties((*this).known_node_aspects_.op_arrow());
        }
        // We might now have more accurate types for phi inputs; recompute the phi
        // types based on them.
        Self::RecomputePhiTypes(this, block);
        if !is_fallthrough {
            if Self::is_tracing(this) {
                {
                    rt::large_temp!(t_3, TraceLogger);
                    TraceLogger::ctor(t_3.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_KnownNodeAspects(
                        TraceLogger::op_shl_TraceNewline_ref(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                TraceLogger::op_shl_u32(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6aff1(
                                        t_3.live(),
                                        c"KNA at entry of block B".as_ptr() as *const [i8; 24],
                                    ),
                                    BasicBlock::id(block),
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        (*this).known_node_aspects_.op_deref_KnownNodeAspects_ptr_0(),
                    )
                };
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn RecomputePhiTypes(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_state(block) {
            return;
        }
        if BasicBlock::is_exception_handler_block(block) {
            return;
        }
        if !BasicBlock::has_phi(block) {
            return;
        }
        // Loop-header phis can use other phis of the same block
        // as input, so we iterate until we reach a fixpoint.
        let mut changed = false;
        loop {
            changed = false;
            let range_1: *mut ThreadedListBase_Phi_EmptyBase =
                MergePointInterpreterFrameState::phis(BasicBlock::state(block));
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                let mut new_type: NodeType = node_type::kNone;
                let mut i: i32 = 0;
                while i < NodeBase::input_count(&raw const (*phi).base.base) {
                    let input = ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*phi).base.base, i));
                    let input_type = KnownNodeAspects::GetTypeUnchecked(
                        (*this).known_node_aspects_.op_arrow(),
                        Self::broker(this),
                        input,
                    );
                    new_type = UnionType(new_type, input_type);
                    i = i.wrapping_add(1);
                }
                let info = KnownNodeAspects::GetOrCreateInfoFor(
                    (*this).known_node_aspects_.op_arrow(),
                    Self::broker(this),
                    phi as *mut ValueNode,
                );
                let old_type = NodeInfo::type_(info);
                NodeInfo::IntersectType(info, new_type);
                changed |= NodeInfo::type_(info) != old_type;
                Phi::set_type(phi, NodeInfo::type_(info));
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
            if !(changed && BasicBlock::is_loop(block)) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessThrowingNode(this: *mut Self, node: *mut NodeBase, mark_handler_reachable: bool) {
        let info = NodeBase::exception_handler_info(node);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(info);
            if mark_handler_reachable {
                ReachableExceptionHandlerTracker::MarkReachable((*this).tracker_, exception_handler);
            }
            // Temporarily clear the cached constant value before merging into the
            // exception handler so that the catch block does not cache this load. On
            // the exception path, the value is guaranteed to be the_hole, and the
            // catch block may resume a generator that initializes the variable.
            // Restore the cached value afterward for the non-throwing fallthrough
            // path where the value is known not to be the_hole.
            // TODO(verwaest): Look into making loaded_context_constants_ monotonic,
            // e.g. by folding the hole check into the context load rather than
            // temporarily clearing the cached constant here.
            let mut cached_load: *mut LoadContextSlotNoCells = std::ptr::null_mut::<LoadContextSlotNoCells>();
            let throw_if_hole = NodeBase::TryCast_ThrowReferenceErrorIfTdzHole(node);
            if !throw_if_hole.is_null() {
                let value: *mut ValueNode = ThrowReferenceErrorIfTdzHole::ValueInput(throw_if_hole).node();
                let load = NodeBase::TryCast_LoadContextSlotNoCells(&raw mut (*value).base.base);
                if !load.is_null() && LoadContextSlotNoCells::maybe_assigned(load) == kNotAssigned {
                    let slot: *mut *mut ValueNode = KnownNodeAspects::GetContextCachedValue(
                        Self::known_node_aspects(this),
                        NodeBase::input(&raw mut (*load).base.base, 0).node(),
                        LoadContextSlotNoCells::offset(load),
                        kNotAssigned,
                    );
                    if *slot == value {
                        cached_load = load;
                        *slot = std::ptr::null_mut::<ValueNode>();
                    }
                }
            }
            Self::Merge(this, exception_handler);
            if !cached_load.is_null() {
                *KnownNodeAspects::GetContextCachedValue(
                    Self::known_node_aspects(this),
                    NodeBase::input(&raw mut (*cached_load).base.base, 0).node(),
                    LoadContextSlotNoCells::offset(cached_load),
                    kNotAssigned,
                ) = cached_load as *mut ValueNode;
            }
        }
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_AllocateElementsArray(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_AllocationBlock(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_ArgumentsElements(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ArgumentsLength(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssertEscapeAnalysisElided(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssertInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssertPeeled(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssertRangeFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssertRangeInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_AssumeMap(this, node);
        Self::ProcessNode_AssumeMap_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base;
        Self::MarkPossibleSideEffect_AssumeType(this, node);
        Self::ProcessNode_AssumeType_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_BigIntBinaryOperation(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_BigIntCompare(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_BigIntNegate(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_BuiltinStringFromCharCode(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_584e(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_a7a3(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_Call(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallBuiltin(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallForwardVarargs(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CallKnownApiFunction(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallKnownBuiltin(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallKnownJSFunction(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallRuntime(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallSelf(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_CallSelf(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CallWithArrayLike(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CallWithSpread(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeFloat64ToHoleyFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeInt32ToFloat64(this, node);
        Self::ProcessNode_ChangeInt32ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeInt32ToHoleyFloat64(this, node);
        Self::ProcessNode_ChangeInt32ToHoleyFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeIntPtrToFloat64(this, node);
        Self::ProcessNode_ChangeIntPtrToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeUint32ToFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ChangeUint32ToHoleyFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckCacheIndicesNotCleared(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckConstructResult(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CheckDerivedConstructResult(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckDetectableCallable(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckDynamicValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckFloat64IsSmi(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckFloat64SameValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckHeapObject(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckHoleyFloat64IsSmi(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_1638(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_3434(this, node);
        Self::ProcessNode_CheckHoleyFloat64NotHoleOrUndefined_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckHomomorphicMap(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckInstanceType(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckInt32Condition(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckInt32IsSmi(this, node);
        Self::ProcessNode_CheckInt32IsSmi_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckIntPtrIsSmi(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckJSDataViewBounds(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckJSReceiverOrNullOrUndefined(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckMaglevType(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckMaps(this, node);
        Self::ProcessNode_CheckMaps_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckMapsWithAlreadyLoadedMap(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckMapsWithMigration(this, node);
        Self::ProcessNode_CheckMapsWithMigration_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(this, node);
        Self::ProcessNode_CheckMapsWithMigrationAndDeopt_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckNotHole(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckNotUndefined(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckNumber(this, node);
        Self::ProcessNode_CheckNumber_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckSmi(this, node);
        Self::ProcessNode_CheckSmi_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckString(this, node);
        Self::ProcessNode_CheckString_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckStringOrOddball(this, node);
        Self::ProcessNode_CheckStringOrOddball_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckStringOrStringWrapper(this, node);
        Self::ProcessNode_CheckStringOrStringWrapper_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckSymbol(this, node);
        Self::ProcessNode_CheckSymbol_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckTypedArrayBounds(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckTypedArrayValid(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckUint32IsSmi(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckValueEqualsInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckValueEqualsString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedFloat64ToInt32(this, node);
        Self::ProcessNode_CheckedFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedFloat64ToSmiSizedInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedFloat64ToUint32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedHoleyFloat64ToFloat64(this, node);
        Self::ProcessNode_CheckedHoleyFloat64ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedHoleyFloat64ToInt32(this, node);
        Self::ProcessNode_CheckedHoleyFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_3c3e(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_cd7e(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedHoleyFloat64ToUint32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedInt32ToUint32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedIntPtrToInt32(this, node);
        Self::ProcessNode_CheckedIntPtrToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedIntPtrToUint32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedInternalizedString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_CheckedNumberOrOddballToFloat64(this, node);
        Self::ProcessNode_CheckedNumberOrOddballToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_b8ce(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_d7d9(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_9551(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_e2db(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedNumberToFloat64(this, node);
        Self::ProcessNode_CheckedNumberToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedNumberToInt32(this, node);
        Self::ProcessNode_CheckedNumberToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedObjectToIndex(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiDecrement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiIncrement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiSizedInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiTagFloat64(this, node);
        Self::ProcessNode_CheckedSmiTagFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiTagHoleyFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiTagInt32(this, node);
        Self::ProcessNode_CheckedSmiTagInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiTagIntPtr(this, node);
        Self::ProcessNode_CheckedSmiTagIntPtr_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiTagUint32(this, node);
        Self::ProcessNode_CheckedSmiTagUint32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedSmiUntag(this, node);
        Self::ProcessNode_CheckedSmiUntag_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CheckedUint32ToInt32(this, node);
        Self::ProcessNode_CheckedUint32ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ConsStringMap(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_ConstantGapMove(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_Construct(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_ConstructForwardVarargs(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ConstructWithSpread(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ConvertHoleToUndefined(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ConvertReceiver(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CreateArrayLiteral(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CreateClosure(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CreateFastArrayElements(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_CreateFunctionContext(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CreateObjectLiteral(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CreateRegExpLiteral(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CreateShallowArrayLiteral(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_CreateShallowObjectLiteral(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_Dead(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_DeadValue(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_DeadValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_DebugBreak(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_DefineKeyedOwnGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_DefineNamedOwnGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_DeleteProperty(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_EnsureWritableFastElements(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ExtendPropertiesBackingStore(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_FastCreateClosure(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Abs(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Add(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Compare(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Constant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64CountLeadingZeros(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Divide(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Exponentiate(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Float64Ieee754Binary(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Float64Ieee754Unary(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Float64Max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Max(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Min(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Modulus(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Multiply(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Negate(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Float64Round(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64RoundToFloat32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64SameValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64SpeculateSafeAdd(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Sqrt(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64Subtract(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64ToBoolean(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64ToSilencedFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64ToString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64ToTagged(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Float64ToUint8Clamped(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ForInNext(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ForInPrepare(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_FulfillPromise(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_FunctionEntryStackCheck(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_GapMove(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_GeneratorRestoreRegister(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_GeneratorStore(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericAdd(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericBitwiseAnd(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericBitwiseNot(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericBitwiseOr(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericBitwiseXor(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericDecrement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericDivide(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericExponentiate(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericGreaterThan(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericGreaterThanOrEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericIncrement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericLessThan(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericLessThanOrEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericModulus(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericMultiply(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericNegate(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericShiftLeft(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericShiftRight(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericShiftRightLogical(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericStrictEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GenericSubtract(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_5191(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ebef(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_GetIterator(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GetKeyedGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_GetSecondReturnedValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_GetTemplateObject(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_HandleNoHeapWritesInterrupt(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_HasInPrototypeChain(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_HeapConstant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_HoleyFloat64Constant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_HoleyFloat64IsUndefinedOrHole(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_HoleyFloat64ToTagged(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Identity(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Identity(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_InitialValue(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_InitialValue(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_InlinedAllocation(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32AbsWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Add(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32AddWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32BitwiseAnd(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32BitwiseNot(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32BitwiseOr(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32BitwiseXor(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Compare(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Int32Constant(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32CountLeadingZeros(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Decrement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32DecrementWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Divide(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32DivideWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Increment(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32IncrementWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ModulusWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Multiply(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32MultiplyOverflownBits(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32MultiplyWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32NegateWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ShiftLeft(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ShiftRight(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ShiftRightLogical(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32Subtract(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32SubtractWithOverflow(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ToBoolean(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ToNumber(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ToString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Int32ToUint8Clamped(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_IntPtrConstant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_IntPtrToBoolean(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_IntPtrToNumber(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadContextSlot(this, node);
        Self::ProcessNode_LoadContextSlot_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadContextSlotNoCells(this, node);
        Self::ProcessNode_LoadContextSlotNoCells_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadDataViewByteLength(this, node);
        Self::ProcessNode_LoadDataViewByteLength_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadDataViewDataPointer(this, node);
        Self::ProcessNode_LoadDataViewDataPointer_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_LoadDictionaryField(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_316a(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_92fd(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadDoubleDataViewElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadDoubleTypedArrayElement(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadEnumCacheLength(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadFixedArrayElement(this, node);
        Self::ProcessNode_LoadFixedArrayElement_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadFixedDoubleArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadFloat64(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_LoadGlobal(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadHoleyFixedDoubleArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadInt32(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadInt32DataViewElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_LoadNamedFromSuperGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_LoadNamedGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_2158(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_7c9b(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadSignedIntTypedArrayElement(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadTaggedField(this, node);
        Self::ProcessNode_LoadTaggedField_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadTaggedFieldByFieldIndex(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadTypedArrayLength(this, node);
        Self::ProcessNode_LoadTypedArrayLength_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LoadUint32DataViewElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_8e17(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_808f(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_LoadUnsignedIntTypedArrayElement(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_LogicalNot(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_MajorGCForCompilerTesting(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_MapPrototypeGet(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_MapPrototypeGetInt32Key(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_MaybeGrowFastElements(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_MigrateMapIfNeeded(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_NewConsString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_NumberToString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ObjectIsArray(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Phi(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ProcessWasmArgument(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_ReduceInterruptBudgetForLoop(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_ReduceInterruptBudgetForReturn(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_RegisterInput(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_RestLength(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_RestLength(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_Retain(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base;
        Self::MarkPossibleSideEffect_ReturnedValue(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base)
    }

    #[inline]
    pub unsafe fn Process_RootConstant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_RootConstant(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_a1e1(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_a02b(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_SetKeyedGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_SetNamedGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_SetPendingMessage(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_SetPrototypeHas(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_SmiConstant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_SmiToString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreContextSlotWithWriteBarrier(this, node);
        Self::ProcessNode_StoreContextSlotWithWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_3796(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_3236(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreDoubleDataViewElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreDoubleTypedArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_38f9(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_2a07(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_8c6c(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_7017(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreFixedDoubleArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreFixedDoubleArrayHole(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_a434(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_00dc(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreFloat64ContextCell(this, node);
        Self::ProcessNode_StoreFloat64ContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_StoreGlobal(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_StoreInArrayLiteralGeneric(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreInt32ContextCell(this, node);
        Self::ProcessNode_StoreInt32ContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreInt32DataViewElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_017c(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_d5ed(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreIntTypedArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreMap(this, node);
        Self::ProcessNode_StoreMap_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreSmiContextCell(this, node);
        Self::ProcessNode_StoreSmiContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreTaggedFieldNoWriteBarrier(this, node);
        Self::ProcessNode_StoreTaggedFieldNoWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_StoreTaggedFieldWithWriteBarrier(this, node);
        Self::ProcessNode_StoreTaggedFieldWithWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_6893(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_e964(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringAt(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StringAt(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_StringConcat(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_StringEqual(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StringIndexOf(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringLength(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StringLength(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_StringLocaleCompareIntl(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StringSlice(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_StringSubstring(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TaggedCountLeadingZeros(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TaggedEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TaggedIndexConstant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TaggedNotEqual(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_TestInstanceOf(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_TestTypeOf(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TestUndetectable(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ThrowIfNotCallable(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ThrowIfNotSuperConstructor(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ThrowReferenceErrorIfTdzHole(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_1923(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_727c(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ThrowSuperNotCalledIfTdzHole(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ToBoolean(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_ToBooleanLogicalNot(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ToName(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base, true);
        Self::MarkPossibleSideEffect_ToNumberOrNumeric(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ToObject(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ToObject(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ToString(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        Self::MarkPossibleSideEffect_ToString(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_TransitionAndStoreArrayElement(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TransitionElementsKind(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_Trap(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_98ab(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_312c(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_4428(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_1df4(this, node);
        Self::ProcessNode_TruncateCheckedNumberOrOddballToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TruncateFloat64AsSafeIntToInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TruncateFloat64ToInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_edbb(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_d31a(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TruncateHoleyFloat64ToInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TruncateUint32ToInt32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_3096(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_bedb(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_697a(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_a576(this, node);
        Self::ProcessNode_TruncateUnsafeNumberOrOddballToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_TrustedConstant(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base;
        Self::MarkPossibleSideEffect_TurbofanStaticAssert(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_Uint32Constant(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Uint32ToNumber(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_Uint32ToUint8Clamped(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeFloat64ToHoleyFloat64(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeFloat64ToInt32(this, node);
        Self::ProcessNode_UnsafeFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeHoleyFloat64ToFloat64(this, node);
        Self::ProcessNode_UnsafeHoleyFloat64ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeHoleyFloat64ToInt32(this, node);
        Self::ProcessNode_UnsafeHoleyFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeInt32ToUint32(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_UnsafeNumberOrOddballToFloat64(this, node);
        Self::ProcessNode_UnsafeNumberOrOddballToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_2188(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base;
        Self::MarkPossibleSideEffect_1ab2(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeNumberToFloat64(this, node);
        Self::ProcessNode_UnsafeNumberToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiTagFloat64(this, node);
        Self::ProcessNode_UnsafeSmiTagFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiTagHoleyFloat64(this, node);
        Self::ProcessNode_UnsafeSmiTagHoleyFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiTagInt32(this, node);
        Self::ProcessNode_UnsafeSmiTagInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiTagIntPtr(this, node);
        Self::ProcessNode_UnsafeSmiTagIntPtr_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiTagUint32(this, node);
        Self::ProcessNode_UnsafeSmiTagUint32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnsafeSmiUntag(this, node);
        Self::ProcessNode_UnsafeSmiUntag_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UnwrapStringWrapper(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_UpdateJSArrayLength(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_VirtualObject(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = &raw mut (*node).base.base.base.base.base.base;
        Self::MarkPossibleSideEffect_WeakMapPrototypeGet(this, node);
        Self::ProcessNode(this, &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_Switch_ptr(
        this: *mut Self,
        node: *mut Switch,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut i: i32 = 0;
        while i < Switch::size(node) {
            Self::Merge(this, BasicBlockRef::block_ptr(Switch::targets(node).offset(i as isize)));
            i = i.wrapping_add(1);
        }
        if Switch::has_fallthrough(node) {
            Self::Merge(this, Switch::fallthrough(node));
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchControlNode_ptr(
        this: *mut Self,
        node: *mut BranchControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::Merge(this, BranchControlNode::if_true(node));
        Self::Merge(this, BranchControlNode::if_false(node));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Self::MergeFromDeadSource(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump_ptr(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::MergeFromDeadSource(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        unique_ptr_KnownNodeAspects_Deleter::op_assign(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw_ptr(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        unique_ptr_KnownNodeAspects_Deleter::op_assign(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TerminalControlNode_ptr(
        this: *mut Self,
        node: *mut TerminalControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        unique_ptr_KnownNodeAspects_Deleter::op_assign(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        (*this).known_node_aspects_.op_deref_KnownNodeAspects_ptr_0()
    }

    // Move or replace the active KNA pointer. Used by
    // Subgraph<MaglevGraphOptimizer> to maintain a per-branch KNA snapshot during
    // off-graph subgraph construction.
    #[inline]
    pub unsafe fn TakeKnownNodeAspects(this: *mut Self) -> unique_ptr_KnownNodeAspects_Deleter {
        unique_ptr_KnownNodeAspects_Deleter::new(&raw mut (*this).known_node_aspects_)
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(this: *mut Self, mut known_node_aspects: unique_ptr_KnownNodeAspects_Deleter) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        unique_ptr_KnownNodeAspects_Deleter::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(
            &raw mut (*this).known_node_aspects_,
            &raw mut known_node_aspects,
        );
    }

    #[inline]
    pub unsafe fn is_tracing(this: *const Self) -> bool {
        (*v8_flags.p()).trace_maglev_kna_processor.to_bool()
            && MaglevCompilationInfo::is_tracing_enabled(Graph::compilation_info((*this).graph_))
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Graph::zone((*this).graph_) }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { Graph::broker((*this).graph_) }

    #[inline]
    pub unsafe fn GetOrCreateInfoFor(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), node)
    }

    #[inline]
    pub unsafe fn Merge(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::SkipEdgeSplits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::MergeNodeAspects(
            BasicBlock::state(block),
            Self::zone(this),
            (*this).known_node_aspects_.op_deref_KnownNodeAspects_ptr_0(),
        );
    }

    // Like Merge, but consume known_node_aspects_ instead of copying it.
    #[inline]
    pub unsafe fn MergeFromDeadSource(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::SkipEdgeSplits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::MergeNodeAspects_unique_ptr_KnownNodeAspects_Deleter(
            BasicBlock::state(block),
            Self::zone(this),
            unique_ptr_KnownNodeAspects_Deleter::new(&raw mut (*this).known_node_aspects_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) {
        KnownNodeAspects::MarkPossibleSideEffect_AllocateElementsArray(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) {
        KnownNodeAspects::MarkPossibleSideEffect_AllocationBlock(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) {
        KnownNodeAspects::MarkPossibleSideEffect_ArgumentsElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) {
        KnownNodeAspects::MarkPossibleSideEffect_ArgumentsLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_AssertEscapeAnalysisElided(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssertInt32(this: *mut Self, node: *mut AssertInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_AssertInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) {
        KnownNodeAspects::MarkPossibleSideEffect_AssertPeeled(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_AssertRangeFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_AssertRangeInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssumeMap(this: *mut Self, node: *mut AssumeMap) {
        KnownNodeAspects::MarkPossibleSideEffect_AssumeMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_AssumeType(this: *mut Self, node: *mut AssumeType) {
        KnownNodeAspects::MarkPossibleSideEffect_AssumeType(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) {
        KnownNodeAspects::MarkPossibleSideEffect_BigIntBinaryOperation(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) {
        KnownNodeAspects::MarkPossibleSideEffect_BigIntCompare(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) {
        KnownNodeAspects::MarkPossibleSideEffect_BigIntNegate(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_BuiltinStringFromCharCode(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_a7a3(this: *mut Self, node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt) {
        KnownNodeAspects::MarkPossibleSideEffect_6927(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Call(this: *mut Self, node: *mut Call) {
        KnownNodeAspects::MarkPossibleSideEffect_Call(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) {
        KnownNodeAspects::MarkPossibleSideEffect_CallBuiltin(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) {
        KnownNodeAspects::MarkPossibleSideEffect_CallForwardVarargs(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) {
        KnownNodeAspects::MarkPossibleSideEffect_CallKnownApiFunction(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) {
        KnownNodeAspects::MarkPossibleSideEffect_CallKnownBuiltin(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) {
        KnownNodeAspects::MarkPossibleSideEffect_CallKnownJSFunction(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallRuntime(this: *mut Self, node: *mut CallRuntime) {
        KnownNodeAspects::MarkPossibleSideEffect_CallRuntime(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallSelf(this: *mut Self, node: *mut CallSelf) {
        KnownNodeAspects::MarkPossibleSideEffect_CallSelf(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) {
        KnownNodeAspects::MarkPossibleSideEffect_CallWithArrayLike(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) {
        KnownNodeAspects::MarkPossibleSideEffect_CallWithSpread(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeFloat64ToHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeInt32ToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeInt32ToHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeIntPtrToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeUint32ToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ChangeUint32ToHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckCacheIndicesNotCleared(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckConstructResult(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckDerivedConstructResult(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckDetectableCallable(this: *mut Self, node: *mut CheckDetectableCallable) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckDetectableCallable(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckDynamicValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckFloat64IsSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckFloat64SameValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckHeapObject(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckHoleyFloat64IsSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_3434(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) {
        KnownNodeAspects::MarkPossibleSideEffect_9355(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckHomomorphicMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckInstanceType(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckInt32Condition(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckInt32IsSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckIntPtrIsSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckJSDataViewBounds(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckJSReceiverOrNullOrUndefined(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMaglevType(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMaps(this: *mut Self, node: *mut CheckMaps) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMaps(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMapsWithAlreadyLoadedMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMapsWithMigration(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckNotHole(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckNotUndefined(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckNumber(this: *mut Self, node: *mut CheckNumber) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckNumber(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckSmi(this: *mut Self, node: *mut CheckSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckString(this: *mut Self, node: *mut CheckString) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckStringOrOddball(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckStringOrStringWrapper(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckSymbol(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckTypedArrayBounds(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckTypedArrayValid(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckUint32IsSmi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckValue(this: *mut Self, node: *mut CheckValue) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckValueEqualsInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckValueEqualsString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedFloat64ToSmiSizedInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedFloat64ToUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedHoleyFloat64ToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedHoleyFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_cd7e(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_bfe2(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedHoleyFloat64ToUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedInt32ToUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedIntPtrToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedIntPtrToUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedInternalizedString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedNumberOrOddballToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_d7d9(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_94ee(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_e2db(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) {
        KnownNodeAspects::MarkPossibleSideEffect_4dbb(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedNumberToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedNumberToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedObjectToIndex(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiDecrement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiIncrement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiSizedInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiTagFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiTagHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiTagInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiTagIntPtr(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiTagUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedSmiUntag(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckedUint32ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) {
        KnownNodeAspects::MarkPossibleSideEffect_ConsStringMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) {
        KnownNodeAspects::MarkPossibleSideEffect_ConstantGapMove(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Construct(this: *mut Self, node: *mut Construct) {
        KnownNodeAspects::MarkPossibleSideEffect_Construct(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConstructForwardVarargs(this: *mut Self, node: *mut ConstructForwardVarargs) {
        KnownNodeAspects::MarkPossibleSideEffect_ConstructForwardVarargs(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) {
        KnownNodeAspects::MarkPossibleSideEffect_ConstructWithSpread(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) {
        KnownNodeAspects::MarkPossibleSideEffect_ConvertHoleToUndefined(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) {
        KnownNodeAspects::MarkPossibleSideEffect_ConvertReceiver(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateArrayLiteral(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateClosure(this: *mut Self, node: *mut CreateClosure) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateClosure(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateFastArrayElements(this: *mut Self, node: *mut CreateFastArrayElements) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateFastArrayElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateFunctionContext(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateObjectLiteral(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateRegExpLiteral(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateShallowArrayLiteral(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CreateShallowObjectLiteral(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Dead(this: *mut Self, node: *mut Dead) {
        KnownNodeAspects::MarkPossibleSideEffect_Dead(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_DeadValue(this: *mut Self, node: *mut DeadValue) {
        KnownNodeAspects::MarkPossibleSideEffect_DeadValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_DebugBreak(this: *mut Self, node: *mut DebugBreak) {
        KnownNodeAspects::MarkPossibleSideEffect_DebugBreak(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_DefineKeyedOwnGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_DefineNamedOwnGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) {
        KnownNodeAspects::MarkPossibleSideEffect_DeleteProperty(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_EnsureWritableFastElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ExtendPropertiesBackingStore(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) {
        KnownNodeAspects::MarkPossibleSideEffect_FastCreateClosure(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Abs(this: *mut Self, node: *mut Float64Abs) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Abs(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Add(this: *mut Self, node: *mut Float64Add) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Add(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Compare(this: *mut Self, node: *mut Float64Compare) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Compare(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Constant(this: *mut Self, node: *mut Float64Constant) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Constant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64CountLeadingZeros(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Divide(this: *mut Self, node: *mut Float64Divide) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Divide(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Exponentiate(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Ieee754Binary(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Ieee754Unary(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Max(this: *mut Self, node: *mut Float64Max) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Max(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Min(this: *mut Self, node: *mut Float64Min) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Min(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Modulus(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Multiply(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Negate(this: *mut Self, node: *mut Float64Negate) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Negate(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Round(this: *mut Self, node: *mut Float64Round) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Round(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64RoundToFloat32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64SameValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64SpeculateSafeAdd(this: *mut Self, node: *mut Float64SpeculateSafeAdd) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64SpeculateSafeAdd(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Sqrt(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64Subtract(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64ToBoolean(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64ToSilencedFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToString(this: *mut Self, node: *mut Float64ToString) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64ToString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64ToTagged(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) {
        KnownNodeAspects::MarkPossibleSideEffect_Float64ToUint8Clamped(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ForInNext(this: *mut Self, node: *mut ForInNext) {
        KnownNodeAspects::MarkPossibleSideEffect_ForInNext(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) {
        KnownNodeAspects::MarkPossibleSideEffect_ForInPrepare(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) {
        KnownNodeAspects::MarkPossibleSideEffect_FulfillPromise(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_FunctionEntryStackCheck(this: *mut Self, node: *mut FunctionEntryStackCheck) {
        KnownNodeAspects::MarkPossibleSideEffect_FunctionEntryStackCheck(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GapMove(this: *mut Self, node: *mut GapMove) {
        KnownNodeAspects::MarkPossibleSideEffect_GapMove(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_GeneratorRestoreRegister(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) {
        KnownNodeAspects::MarkPossibleSideEffect_GeneratorStore(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericAdd(this: *mut Self, node: *mut GenericAdd) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericAdd(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericBitwiseAnd(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericBitwiseNot(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericBitwiseOr(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericBitwiseXor(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericDecrement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericDivide(this: *mut Self, node: *mut GenericDivide) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericDivide(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericEqual(this: *mut Self, node: *mut GenericEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericExponentiate(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericGreaterThan(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericGreaterThanOrEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericIncrement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericLessThan(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericLessThanOrEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericModulus(this: *mut Self, node: *mut GenericModulus) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericModulus(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericMultiply(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericNegate(this: *mut Self, node: *mut GenericNegate) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericNegate(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericShiftLeft(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericShiftRight(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericShiftRightLogical(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericStrictEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) {
        KnownNodeAspects::MarkPossibleSideEffect_GenericSubtract(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ebef(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) {
        KnownNodeAspects::MarkPossibleSideEffect_28df(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GetIterator(this: *mut Self, node: *mut GetIterator) {
        KnownNodeAspects::MarkPossibleSideEffect_GetIterator(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_GetKeyedGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) {
        KnownNodeAspects::MarkPossibleSideEffect_GetSecondReturnedValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) {
        KnownNodeAspects::MarkPossibleSideEffect_GetTemplateObject(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_HandleNoHeapWritesInterrupt(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) {
        KnownNodeAspects::MarkPossibleSideEffect_HasInPrototypeChain(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HeapConstant(this: *mut Self, node: *mut HeapConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_HeapConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) {
        KnownNodeAspects::MarkPossibleSideEffect_HoleyFloat64Constant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_HoleyFloat64IsUndefinedOrHole(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) {
        KnownNodeAspects::MarkPossibleSideEffect_HoleyFloat64ToTagged(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Identity(this: *mut Self, node: *mut Identity) {
        KnownNodeAspects::MarkPossibleSideEffect_Identity(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_InitialValue(this: *mut Self, node: *mut InitialValue) {
        KnownNodeAspects::MarkPossibleSideEffect_InitialValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) {
        KnownNodeAspects::MarkPossibleSideEffect_InlinedAllocation(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32AbsWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Add(this: *mut Self, node: *mut Int32Add) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Add(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32AddWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32BitwiseAnd(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32BitwiseNot(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32BitwiseOr(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32BitwiseXor(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Compare(this: *mut Self, node: *mut Int32Compare) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Compare(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Constant(this: *mut Self, node: *mut Int32Constant) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Constant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32CountLeadingZeros(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Decrement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32DecrementWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Divide(this: *mut Self, node: *mut Int32Divide) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Divide(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32DivideWithOverflow(this: *mut Self, node: *mut Int32DivideWithOverflow) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32DivideWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Increment(this: *mut Self, node: *mut Int32Increment) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Increment(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32IncrementWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ModulusWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Multiply(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32MultiplyOverflownBits(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32MultiplyWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32NegateWithOverflow(this: *mut Self, node: *mut Int32NegateWithOverflow) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32NegateWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ShiftLeft(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ShiftRight(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ShiftRightLogical(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32Subtract(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32SubtractWithOverflow(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ToBoolean(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ToNumber(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ToString(this: *mut Self, node: *mut Int32ToString) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ToString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) {
        KnownNodeAspects::MarkPossibleSideEffect_Int32ToUint8Clamped(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_IntPtrConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) {
        KnownNodeAspects::MarkPossibleSideEffect_IntPtrToBoolean(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) {
        KnownNodeAspects::MarkPossibleSideEffect_IntPtrToNumber(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadContextSlot(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadContextSlotNoCells(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadDataViewByteLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadDataViewDataPointer(this: *mut Self, node: *mut LoadDataViewDataPointer) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadDataViewDataPointer(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadDictionaryField(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_92fd(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_1404(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadDoubleDataViewElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadDoubleTypedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadEnumCacheLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadFixedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadFixedDoubleArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadGlobal(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadHoleyFixedDoubleArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadInt32(this: *mut Self, node: *mut LoadInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadInt32DataViewElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadNamedFromSuperGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadNamedGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_7c9b(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_b6e7(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadSignedIntTypedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadTaggedField(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadTaggedFieldByFieldIndex(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadTypedArrayLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadUint32DataViewElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_808f(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_e591(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_LoadUnsignedIntTypedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_LogicalNot(this: *mut Self, node: *mut LogicalNot) {
        KnownNodeAspects::MarkPossibleSideEffect_LogicalNot(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_MajorGCForCompilerTesting(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) {
        KnownNodeAspects::MarkPossibleSideEffect_MapPrototypeGet(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MapPrototypeGetInt32Key(this: *mut Self, node: *mut MapPrototypeGetInt32Key) {
        KnownNodeAspects::MarkPossibleSideEffect_MapPrototypeGetInt32Key(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) {
        KnownNodeAspects::MarkPossibleSideEffect_MaybeGrowFastElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) {
        KnownNodeAspects::MarkPossibleSideEffect_MigrateMapIfNeeded(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_NewConsString(this: *mut Self, node: *mut NewConsString) {
        KnownNodeAspects::MarkPossibleSideEffect_NewConsString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_NumberToString(this: *mut Self, node: *mut NumberToString) {
        KnownNodeAspects::MarkPossibleSideEffect_NumberToString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) {
        KnownNodeAspects::MarkPossibleSideEffect_ObjectIsArray(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Phi(this: *mut Self, node: *mut Phi) {
        KnownNodeAspects::MarkPossibleSideEffect_Phi(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) {
        KnownNodeAspects::MarkPossibleSideEffect_ProcessWasmArgument(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ReduceInterruptBudgetForLoop(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ReduceInterruptBudgetForReturn(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_RegisterInput(this: *mut Self, node: *mut RegisterInput) {
        KnownNodeAspects::MarkPossibleSideEffect_RegisterInput(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_RestLength(this: *mut Self, node: *mut RestLength) {
        KnownNodeAspects::MarkPossibleSideEffect_RestLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Retain(this: *mut Self, node: *mut Retain) {
        KnownNodeAspects::MarkPossibleSideEffect_Retain(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ReturnedValue(this: *mut Self, node: *mut ReturnedValue) {
        KnownNodeAspects::MarkPossibleSideEffect_ReturnedValue(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_RootConstant(this: *mut Self, node: *mut RootConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_RootConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_a02b(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) {
        KnownNodeAspects::MarkPossibleSideEffect_1cbc(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_SetKeyedGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) {
        KnownNodeAspects::MarkPossibleSideEffect_SetNamedGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) {
        KnownNodeAspects::MarkPossibleSideEffect_SetPendingMessage(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) {
        KnownNodeAspects::MarkPossibleSideEffect_SetPrototypeHas(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SmiConstant(this: *mut Self, node: *mut SmiConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_SmiConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_SmiToString(this: *mut Self, node: *mut SmiToString) {
        KnownNodeAspects::MarkPossibleSideEffect_SmiToString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreContextSlotWithWriteBarrier(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_3236(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_a4ea(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreDoubleDataViewElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreDoubleTypedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_2a07(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) {
        KnownNodeAspects::MarkPossibleSideEffect_339b(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_7017(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) {
        KnownNodeAspects::MarkPossibleSideEffect_f9d0(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreFixedDoubleArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreFixedDoubleArrayHole(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_00dc(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_d31e(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreFloat64ContextCell(this: *mut Self, node: *mut StoreFloat64ContextCell) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreFloat64ContextCell(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreGlobal(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreInArrayLiteralGeneric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreInt32(this: *mut Self, node: *mut StoreInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreInt32ContextCell(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreInt32DataViewElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_d5ed(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) {
        KnownNodeAspects::MarkPossibleSideEffect_b00a(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreIntTypedArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreMap(this: *mut Self, node: *mut StoreMap) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreSmiContextCell(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreTaggedFieldNoWriteBarrier(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreTaggedFieldWithWriteBarrier(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_e964(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) {
        KnownNodeAspects::MarkPossibleSideEffect_389f(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringAt(this: *mut Self, node: *mut StringAt) {
        KnownNodeAspects::MarkPossibleSideEffect_StringAt(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringConcat(this: *mut Self, node: *mut StringConcat) {
        KnownNodeAspects::MarkPossibleSideEffect_StringConcat(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringEqual(this: *mut Self, node: *mut StringEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_StringEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) {
        KnownNodeAspects::MarkPossibleSideEffect_StringIndexOf(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringLength(this: *mut Self, node: *mut StringLength) {
        KnownNodeAspects::MarkPossibleSideEffect_StringLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringLocaleCompareIntl(this: *mut Self, node: *mut StringLocaleCompareIntl) {
        KnownNodeAspects::MarkPossibleSideEffect_StringLocaleCompareIntl(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringSlice(this: *mut Self, node: *mut StringSlice) {
        KnownNodeAspects::MarkPossibleSideEffect_StringSlice(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StringSubstring(this: *mut Self, node: *mut StringSubstring) {
        KnownNodeAspects::MarkPossibleSideEffect_StringSubstring(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TaggedCountLeadingZeros(this: *mut Self, node: *mut TaggedCountLeadingZeros) {
        KnownNodeAspects::MarkPossibleSideEffect_TaggedCountLeadingZeros(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_TaggedEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_TaggedIndexConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) {
        KnownNodeAspects::MarkPossibleSideEffect_TaggedNotEqual(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) {
        KnownNodeAspects::MarkPossibleSideEffect_TestInstanceOf(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) {
        KnownNodeAspects::MarkPossibleSideEffect_TestTypeOf(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) {
        KnownNodeAspects::MarkPossibleSideEffect_TestUndetectable(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) {
        KnownNodeAspects::MarkPossibleSideEffect_ThrowIfNotCallable(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ThrowIfNotSuperConstructor(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ThrowReferenceErrorIfTdzHole(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_727c(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) {
        KnownNodeAspects::MarkPossibleSideEffect_d246(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_ThrowSuperNotCalledIfTdzHole(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToBoolean(this: *mut Self, node: *mut ToBoolean) {
        KnownNodeAspects::MarkPossibleSideEffect_ToBoolean(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) {
        KnownNodeAspects::MarkPossibleSideEffect_ToBooleanLogicalNot(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToName(this: *mut Self, node: *mut ToName) {
        KnownNodeAspects::MarkPossibleSideEffect_ToName(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) {
        KnownNodeAspects::MarkPossibleSideEffect_ToNumberOrNumeric(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToObject(this: *mut Self, node: *mut ToObject) {
        KnownNodeAspects::MarkPossibleSideEffect_ToObject(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_ToString(this: *mut Self, node: *mut ToString) {
        KnownNodeAspects::MarkPossibleSideEffect_ToString(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_TransitionAndStoreArrayElement(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) {
        KnownNodeAspects::MarkPossibleSideEffect_TransitionElementsKind(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Trap(this: *mut Self, node: *mut Trap) {
        KnownNodeAspects::MarkPossibleSideEffect_Trap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_312c(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_24d0(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_1df4(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_0eca(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_TruncateFloat64AsSafeIntToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TruncateFloat64ToInt32(this: *mut Self, node: *mut TruncateFloat64ToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_TruncateFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_d31a(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_ca7a(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_TruncateHoleyFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_TruncateUint32ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_bedb(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_2934(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_a576(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_33b6(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) {
        KnownNodeAspects::MarkPossibleSideEffect_TrustedConstant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) {
        KnownNodeAspects::MarkPossibleSideEffect_TurbofanStaticAssert(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) {
        KnownNodeAspects::MarkPossibleSideEffect_Uint32Constant(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) {
        KnownNodeAspects::MarkPossibleSideEffect_Uint32ToNumber(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) {
        KnownNodeAspects::MarkPossibleSideEffect_Uint32ToUint8Clamped(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeFloat64ToHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeFloat64ToInt32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeHoleyFloat64ToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeHoleyFloat64ToInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeInt32ToUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeNumberOrOddballToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_1ab2(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_c615(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeNumberToFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiTagFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiTagHoleyFloat64(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiTagInt32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiTagIntPtr(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiTagUint32(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) {
        KnownNodeAspects::MarkPossibleSideEffect_UnsafeSmiUntag(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) {
        KnownNodeAspects::MarkPossibleSideEffect_UnwrapStringWrapper(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) {
        KnownNodeAspects::MarkPossibleSideEffect_UpdateJSArrayLength(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_VirtualObject(this: *mut Self, node: *mut VirtualObject) {
        KnownNodeAspects::MarkPossibleSideEffect_VirtualObject(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) {
        KnownNodeAspects::MarkPossibleSideEffect_WeakMapPrototypeGet(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckSmi_ptr(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSmi)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckString_ptr(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kString)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckStringOrStringWrapper_ptr(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kStringOrStringWrapper,
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckStringOrOddball_ptr(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
    ) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kStringOrOddball,
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckSymbol_ptr(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSymbol)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckNumber_ptr(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        match CheckNumber::mode(node) {
            object_conversion::kToNumber => {
                return Self::RecordType(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
                    node_type::kNumber,
                );
            }
            object_conversion::kToNumeric => {
                // Smi, HeapNumber or BigInt.
                return Self::RecordType(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
                    node_type::kNumeric,
                );
            }
            _ => {}
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckHoleyFloat64NotHoleOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kNumber)
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiUntag_ptr(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagInt32_ptr(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagUint32_ptr(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagIntPtr_ptr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_TruncateUnsafeNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_truncated_int32_to_number(
                NodeInfo::alternative(info),
                node as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_ChangeIntPtrToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckMaps_ptr(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        // Re-establish map knowledge implied by an emitted check, so that later
        // phases re-running check building (e.g. the graph optimizer) do not
        // pessimize checks that the graph builder could fold.
        Self::RecordMaps(this, CheckMaps::ReceiverInput(node).node(), CheckMaps::maps(node))
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckMapsWithMigration_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
    ) -> ProcessResult {
        Self::RecordMaps(this, CheckMapsWithMigration::ReceiverInput(node).node(), CheckMapsWithMigration::maps(node))
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckMapsWithMigrationAndDeopt_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        Self::RecordMaps(
            this,
            CheckMapsWithMigrationAndDeopt::ReceiverInput(node).node(),
            CheckMapsWithMigrationAndDeopt::maps(node),
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreMap_ptr(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        let map = StoreMap::map(node);
        let object: *mut ValueNode = StoreMap::ValueInput(node).node();
        if !NodeInfo::SetPossibleMaps(
            Self::GetOrCreateInfoFor(this, object),
            &ZoneCompactSet_MapRef::new_MapRef(map),
            !MapRef::is_stable(&raw const map),
            StaticTypeForMap(map, Self::broker(this)),
            Self::broker(this),
            Self::known_node_aspects(this),
        ) {
            return Self::OnContradiction(this);
        }
        if !MapRef::is_stable(&raw const map) {
            KnownNodeAspects::MarkSideEffectsRequireInvalidation(Self::known_node_aspects(this));
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadTaggedField_ptr(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        // Re-establish the static type recorded at graph building time (field
        // representation / stable field map derived).
        if LoadTaggedField::type_(node) != node_type::kUnknown {
            let result = Self::RecordType(this, node as *mut ValueNode, LoadTaggedField::type_(node));
            if result != process_result::kContinue {
                return result;
            }
        }
        if LoadTaggedField::stable_field_map(node).has_value() {
            let map: MapRef = LoadTaggedField::stable_field_map(node).value();
            if !NodeInfo::SetPossibleMaps(
                Self::GetOrCreateInfoFor(this, node as *mut ValueNode),
                &ZoneCompactSet_MapRef::new_MapRef(map),
                false,
                StaticTypeForMap(map, Self::broker(this)),
                Self::broker(this),
                Self::known_node_aspects(this),
            ) {
                return Self::OnContradiction(this);
            }
        }
        if !LoadTaggedField::property_key(node).is_none() {
            let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                LoadTaggedField::constness(node),
                LoadTaggedField::property_key(node),
            );
            *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(props_for_key, &LoadTaggedField::ValueInput(node).node()) =
                node as *mut ValueNode;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) -> ProcessResult {
        KnownNodeAspects::RecordTaggedKeyedProperty(
            Self::known_node_aspects(this),
            LoadFixedArrayElement::ElementsInput(node).node(),
            LoadFixedArrayElement::IndexInput(node).node(),
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadDataViewByteLength_ptr(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            constness,
            PropertyKey::ArrayBufferViewByteLength(),
        );
        *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(
            props_for_key,
            &LoadDataViewByteLength::ValueInput(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadDataViewDataPointer_ptr(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            constness,
            PropertyKey::ArrayBufferViewDataPointer(),
        );
        *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(
            props_for_key,
            &LoadDataViewDataPointer::ValueInput(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadTypedArrayLength_ptr(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
    ) -> ProcessResult {
        if !IsRabGsabTypedArrayElementsKind(LoadTypedArrayLength::elements_kind(node)) {
            let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
                property_constness::kMutable
            } else {
                property_constness::kConst
            };
            let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                constness,
                PropertyKey::TypedArrayLength(),
            );
            *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(
                props_for_key,
                &LoadTypedArrayLength::ValueInput(node).node(),
            ) = node as *mut ValueNode;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessStoreContextSlot(
        this: *mut Self,
        context: *mut ValueNode,
        value: *mut ValueNode,
        offset: i32,
        maybe_assigned: MaybeAssignedFlag,
    ) {
        {
            rt::large!(t_1, KnownNodeAspects_ContextStoreResult);
            KnownNodeAspects::RecordContextSlotStore(
                t_1,
                Self::known_node_aspects(this),
                (*this).graph_,
                context,
                offset,
                value,
                maybe_assigned,
            );
            t_1
        };
    }

    #[inline]
    pub unsafe fn ProcessStoreTaggedField_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if StoreTaggedFieldNoWriteBarrier::is_store_to_context(node) {
            Self::ProcessStoreContextSlot(
                this,
                StoreTaggedFieldNoWriteBarrier::ObjectInput(node).node(),
                StoreTaggedFieldNoWriteBarrier::ValueInput(node).node(),
                StoreTaggedFieldNoWriteBarrier::offset(node),
                StoreTaggedFieldNoWriteBarrier::maybe_assigned(node),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if StoreTaggedFieldNoWriteBarrier::property_key(node).is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties_, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if StoreTaggedFieldNoWriteBarrier::property_key(node).type_() as i32 == PropertyKey::kName as i32 {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::DoubleField(StoreTaggedFieldNoWriteBarrier::property_key(node).name()),
            );
        } else if StoreTaggedFieldNoWriteBarrier::property_key(node).type_() as i32 == PropertyKey::kDoubleField as i32
        {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::new_NameRef(StoreTaggedFieldNoWriteBarrier::property_key(node).name()),
            );
        }
        let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            property_constness::kMutable,
            StoreTaggedFieldNoWriteBarrier::property_key(node),
        );
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        KnaMap_ValueNode_ptr_ValueNode_ptr::clear(props_for_key);
        *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(
            props_for_key,
            &StoreTaggedFieldNoWriteBarrier::ObjectInput(node).node(),
        ) = StoreTaggedFieldNoWriteBarrier::ValueInput(node).node();
    }

    #[inline]
    pub unsafe fn ProcessStoreTaggedField_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if StoreTaggedFieldWithWriteBarrier::is_store_to_context(node) {
            Self::ProcessStoreContextSlot(
                this,
                StoreTaggedFieldWithWriteBarrier::ObjectInput(node).node(),
                StoreTaggedFieldWithWriteBarrier::ValueInput(node).node(),
                StoreTaggedFieldWithWriteBarrier::offset(node),
                StoreTaggedFieldWithWriteBarrier::maybe_assigned(node),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if StoreTaggedFieldWithWriteBarrier::property_key(node).is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties_, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if StoreTaggedFieldWithWriteBarrier::property_key(node).type_() as i32 == PropertyKey::kName as i32 {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::DoubleField(StoreTaggedFieldWithWriteBarrier::property_key(node).name()),
            );
        } else if StoreTaggedFieldWithWriteBarrier::property_key(node).type_() as i32
            == PropertyKey::kDoubleField as i32
        {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::new_NameRef(StoreTaggedFieldWithWriteBarrier::property_key(node).name()),
            );
        }
        let props_for_key: *mut KnaMap_ValueNode_ptr_ValueNode_ptr = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            property_constness::kMutable,
            StoreTaggedFieldWithWriteBarrier::property_key(node),
        );
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        KnaMap_ValueNode_ptr_ValueNode_ptr::clear(props_for_key);
        *KnaMap_ValueNode_ptr_ValueNode_ptr::op_index(
            props_for_key,
            &StoreTaggedFieldWithWriteBarrier::ObjectInput(node).node(),
        ) = StoreTaggedFieldWithWriteBarrier::ValueInput(node).node();
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreTaggedFieldNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreTaggedField_StoreTaggedFieldNoWriteBarrier(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreTaggedFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreTaggedField_StoreTaggedFieldWithWriteBarrier(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessLoadContextSlot_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) {
        let context = NodeBase::input_node(&raw mut (*node).base.base, 0);
        let assigned = LoadContextSlot::maybe_assigned(node);
        let cached_value: *mut *mut ValueNode = KnownNodeAspects::GetContextCachedValue(
            Self::known_node_aspects(this),
            context,
            LoadContextSlot::offset(node),
            assigned,
        );
        if (*cached_value).is_null() {
            *cached_value = node as *mut ValueNode;
        }
        if assigned == kMaybeAssigned {
            KnownNodeAspects::UpdateMayHaveAliasingContexts(
                Self::known_node_aspects(this),
                Self::broker(this),
                JSHeapBroker::local_isolate(Self::broker(this)),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessLoadContextSlot_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) {
        let context = NodeBase::input_node(&raw mut (*node).base.base, 0);
        let assigned = LoadContextSlotNoCells::maybe_assigned(node);
        let cached_value: *mut *mut ValueNode = KnownNodeAspects::GetContextCachedValue(
            Self::known_node_aspects(this),
            context,
            LoadContextSlotNoCells::offset(node),
            assigned,
        );
        if (*cached_value).is_null() {
            *cached_value = node as *mut ValueNode;
        }
        if assigned == kMaybeAssigned {
            KnownNodeAspects::UpdateMayHaveAliasingContexts(
                Self::known_node_aspects(this),
                Self::broker(this),
                JSHeapBroker::local_isolate(Self::broker(this)),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadContextSlot_ptr(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlot(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadContextSlotNoCells_ptr(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
    ) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlotNoCells(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreContextSlotWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            StoreContextSlotWithWriteBarrier::ContextInput(node).node(),
            StoreContextSlotWithWriteBarrier::NewValueInput(node).node(),
            StoreContextSlotWithWriteBarrier::offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreSmiContextCell_ptr(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreSmiContextCell::context(node).base.base),
            StoreSmiContextCell::ValueInput(node).node(),
            StoreSmiContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreInt32ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreInt32ContextCell::context(node).base.base),
            StoreInt32ContextCell::ValueInput(node).node(),
            StoreInt32ContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreFloat64ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreFloat64ContextCell::context(node).base.base),
            StoreFloat64ContextCell::ValueInput(node).node(),
            StoreFloat64ContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_AssumeType_ptr(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base, 0),
            AssumeType::asserted_type(node),
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckInt32IsSmi_ptr(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSmi)
    }

    #[inline]
    pub unsafe fn ProcessNode(this: *mut Self, node: *mut Node) -> ProcessResult { process_result::kContinue }
}
