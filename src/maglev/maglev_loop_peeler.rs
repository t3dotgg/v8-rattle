// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-loop-peeler.cc, src/maglev/maglev-loop-peeler.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder;
use crate::experimental::redline::fast::scope::New;
use crate::lib::algorithm::{SORT, TRANSFORM, find_if, find_ptr};
use crate::lib::functional::{greater, identity};
use crate::lib::iterator::{back_inserter, distance};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseLoopInfo, optional_2};
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::pair;
use crate::src::base::container_utils;
use crate::src::base::functional::function_ref::FunctionRef_2;
use crate::src::base::logging::{check_not_null, cmp_ne_impl_ptr_2, fatal, unreachable, v8_fatal};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::Vector;
use crate::src::compiler::heap_refs::{JSFunctionRef, OptionalRef};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{maglev_basic_block, maglev_code_generator, maglev_graph, maglev_graph_builder, maglev_ir};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_deopt_frame_visitor::ForEachInput;
use crate::src::maglev::maglev_graph::{Graph, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::{
    Call, CompactInterpreterFrameState, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BasicBlockRef,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode, BranchIfFloat64Compare,
    BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
    BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare,
    BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver, BranchIfReferenceEqual,
    BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds, BranchIfUint32Compare,
    BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinContinuationDeoptFrame, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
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
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConditionalControlNode, ConsStringMap, ConstantGapMove,
    Construct, ConstructForwardVarargs, ConstructInvokeStubDeoptFrame, ConstructWithSpread, ControlNode,
    ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral, CreateClosure, CreateFastArrayElements,
    CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral,
    CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric, DefineNamedOwnGeneric,
    DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EagerDeoptInfo, EnsureWritableFastElements, ExceptionHandlerInfo,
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
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, INPUT_COUNT_0, INPUT_COUNT_1, INPUT_COUNT_2, INPUT_COUNT_3,
    INPUT_COUNT_4, INPUT_COUNT_5, Identity, InitialValue, InlinedAllocation, InlinedArgumentsDeoptFrame,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, InterpretedDeoptFrame, Jump,
    JumpLoop, LazyDeoptInfo, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer,
    LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement,
    LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal,
    LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NodeTMixin, NumberToString, ObjectIsArray, Opcode, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
    ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant,
    SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas,
    SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement,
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
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, VirtualObject, VirtualObjectList, WeakMapPrototypeGet,
    opcode_to_string,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, Tracer};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapBasicBlockBasicBlock_2, ZoneAbslFlatHashMapBasicBlockValueNode, ZoneAbslFlatHashMapPhiPtr,
    ZoneAbslFlatHashMapValueNodePtrValueNode, ZoneAbslFlatHashSetBasicBlock, ZoneAbslFlatHashSetValueNode, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapBasicBlockBasicBlock_2, RawHashMapPhiPhi, RawHashMapValueNodeValueNode,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2, RawHashSetBasicBlockPtrZoneAllocator,
    RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi, RawHashSetConstIteratorValueNodePtrFlatHashMapPolicyValueNode,
    RawHashSetConstIteratorValueNodePtrFlatHashSetPolicy, RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyBasicBlock_2,
    RawHashSetIteratorPhiPtrFlatHashMapPolicyPhi, RawHashSetIteratorValueNodePtrFlatHashMapPolicyBasicBlock,
    RawHashSetPhiPtrPairZoneAllocatorPhi, RawHashSetValueNodePtrPairZoneAllocatorBasicBlock,
    RawHashSetValueNodePtrPairZoneAllocatorValueNode, RawHashSetValueNodePtrZoneAllocator, eq_const_iterator, ne_4,
    ne_const_iterator,
};

/// Performs non-eager loop peeling on a fully built Maglev graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler {
    pub graph: *mut Graph,
    pub tracer: Tracer,
    pub loop_headers: ZoneVector<*mut BasicBlock>,
    pub peeled_body_values: ZoneAbslFlatHashMapBasicBlockValueNode,
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapBasicBlockValueNode::destroy(&raw mut (*this).peeled_body_values);
        Tracer::destroy(&raw mut (*this).tracer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitEdge {
    /// Exiting block inside the loop.
    pub src: *mut BasicBlock,
    /// Downstream block outside the loop.
    pub target: *mut BasicBlock,
    /// -1 if single predecessor.
    pub predecessor_id: i32,
    /// Original edge split if any.
    pub original_es: *mut BasicBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerLoopInfo {
    /// Header's forward predecessor.
    pub preheader: *mut BasicBlock,
    pub body: ZoneVector<*mut BasicBlock>,
    /// For O(1) lookup.
    pub body_set: ZoneAbslFlatHashSetBasicBlock,
    /// Non-header-phi values defined in body.
    pub body_values: ZoneAbslFlatHashSetValueNode,
    /// One entry per exit edge from a body
    /// block to a block outside the body
    pub exits: ZoneVector<ExitEdge>,
}

impl MaglevLoopPeelerLoopInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).preheader = std::ptr::null_mut::<BasicBlock>();
        (*this).body = ZoneVector::<*mut BasicBlock>::new(zone);
        ZoneAbslFlatHashSetBasicBlock::construct(&raw mut (*this).body_set, zone, 0);
        ZoneAbslFlatHashSetValueNode::construct(&raw mut (*this).body_values, zone, 0);
        (*this).exits = ZoneVector::<ExitEdge>::new(zone);
    }

    #[inline]
    pub unsafe fn header(this: *const Self) -> *mut BasicBlock {
        *ZoneVector::<*mut BasicBlock>::front_const(&raw const (*this).body)
    }

    #[inline]
    pub unsafe fn backedge(this: *const Self) -> *mut BasicBlock {
        *ZoneVector::<*mut BasicBlock>::back_const(&raw const (*this).body)
    }
}

impl rt::Destroy for MaglevLoopPeelerLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeelerLoopInfo) { MaglevLoopPeelerLoopInfo::destroy(this) }
}

/// How the original (non-peeled) side of an exit edge reaches the PEM.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OriginalSplitKind {
    /// Jump source: no edge split. The original Jump is retargeted straight to
    /// the PEM; cloned_es and original_es stay null.
    None,
    /// Branch source with a pre-existing EDGE_SPLIT on the exit edge, absorbed
    /// as original_es. Its Jump is retargeted to the PEM.
    Existing,
    /// Branch source whose exit-side targets a single-predecessor block (no
    /// EDGE_SPLIT in split-edge form). A fresh original_es is allocated, because
    /// the post-peel PEM is a merge that the original Branch now feeds.
    New,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitEdgeSplits {
    /// Cloned Edge Split Block.
    pub cloned_es: *mut BasicBlock,
    /// Original Edge Split Block (if any).
    pub original_es: *mut BasicBlock,
    pub kind: OriginalSplitKind,
}

/// Shared state threaded through the per-phase helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeelContext {
    pub loop_: *const MaglevLoopPeelerLoopInfo,
    pub block_map: ZoneAbslFlatHashMapBasicBlockBasicBlock_2,
    pub value_map: ZoneAbslFlatHashMapValueNodePtrValueNode,
    pub exit_edge_splits: ZoneVector<ExitEdgeSplits>,
    /// Flattened Peel-Exit-Merge (PEM) state.
    pub pem: *mut BasicBlock,
    pub exit_target: *mut BasicBlock,
    pub header_phi_to_pem_phi: ZoneAbslFlatHashMapPhiPtr,
    /// Predecessor slot the PEM occupies in the (merge) exit target's state:
    /// the lowest of the original exit edges' predecessor ids. After
    /// rewire_loop_connections anchors the PEM there and removes the other exit
    /// slots, this is the slot the PEM->target Jump uses. 0 for non-merge
    /// targets.
    pub pem_pred_id: i32,
}

impl PeelContext {
    #[inline]
    pub unsafe fn construct(this: *mut Self, loop_: *const MaglevLoopPeelerLoopInfo, zone: *mut Zone) {
        (*this).loop_ = loop_;
        ZoneAbslFlatHashMapBasicBlockBasicBlock_2::construct(&raw mut (*this).block_map, zone, 0);
        ZoneAbslFlatHashMapValueNodePtrValueNode::construct(&raw mut (*this).value_map, zone, 0);
        (*this).exit_edge_splits =
            ZoneVector::<ExitEdgeSplits>::with_size(ZoneVector::<ExitEdge>::size(&raw const (*loop_).exits), zone);
        (*this).pem = std::ptr::null_mut::<BasicBlock>();
        (*this).exit_target = std::ptr::null_mut::<BasicBlock>();
        ZoneAbslFlatHashMapPhiPtr::construct(&raw mut (*this).header_phi_to_pem_phi, zone, 0);
        (*this).pem_pred_id = 0;
    }
}

impl rt::Destroy for PeelContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut PeelContext) { PeelContext::destroy(this) }
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        (*this).graph = graph;
        Tracer::construct(&raw mut (*this).tracer, Graph::compilation_info(graph));
        (*this).loop_headers = ZoneVector::<*mut BasicBlock>::new(Graph::zone(graph));
        ZoneAbslFlatHashMapBasicBlockValueNode::construct(&raw mut (*this).peeled_body_values, Graph::zone(graph), 0);
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph) }
}

impl ExitEdge {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            src: std::ptr::null_mut::<BasicBlock>(),
            target: std::ptr::null_mut::<BasicBlock>(),
            predecessor_id: -1,
            original_es: std::ptr::null_mut::<BasicBlock>(),
        }
    }
}

impl MaglevLoopPeelerLoopInfo {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).preheader = (*p1).preheader;
        ZoneVector::<*mut BasicBlock>::construct_move(&raw mut (*this).body, &raw mut (*p1).body);
        (*this).body_set = ZoneAbslFlatHashSetBasicBlock::new_move(&raw mut (*p1).body_set);
        (*this).body_values = ZoneAbslFlatHashSetValueNode::new_move(&raw mut (*p1).body_values);
        ZoneVector::<ExitEdge>::construct_move(&raw mut (*this).exits, &raw mut (*p1).exits);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashSetValueNode::destroy(&raw mut (*this).body_values);
        ZoneAbslFlatHashSetBasicBlock::destroy(&raw mut (*this).body_set);
    }
}

impl ExitEdgeSplits {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cloned_es: std::ptr::null_mut::<BasicBlock>(),
            original_es: std::ptr::null_mut::<BasicBlock>(),
            kind: OriginalSplitKind::None,
        }
    }
}

impl PeelContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapPhiPtr::destroy(&raw mut (*this).header_phi_to_pem_phi);
        ZoneAbslFlatHashMapValueNodePtrValueNode::destroy(&raw mut (*this).value_map);
        ZoneAbslFlatHashMapBasicBlockBasicBlock_2::destroy(&raw mut (*this).block_map);
    }
}

impl rt::Destroy for MaglevLoopPeeler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler) { MaglevLoopPeeler::destroy(this) }
}

impl ConstructCopy<*mut MaglevLoopPeelerLoopInfo, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for MaglevLoopPeelerLoopInfo
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MaglevLoopPeelerLoopInfo::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for MaglevLoopPeelerLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MaglevLoopPeelerLoopInfo::destroy(this) }
}

impl New for ExitEdgeSplits {
    #[inline(always)]
    unsafe fn new() -> Self { ExitEdgeSplits::new() }
}

macro_rules! trace_peel_skip {
    ($t:ident, $this:expr, $a:expr, $a_2:expr, $a_3:expr) => {
        if (*crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo::flags(
            crate::src::maglev::maglev_tracer::Tracer::info(&raw const (*$this).tracer),
        ))
        .trace_loop_peeling
            && crate::src::maglev::maglev_tracer::Tracer::is_enabled(&raw const (*$this).tracer)
        {
            {
                rt::temp!($t, crate::src::maglev::maglev_tracer::TraceLogger);
                crate::src::maglev::maglev_tracer::TraceLogger::construct($t.p(), &raw const (*$this).tracer);
                crate::src::maglev::maglev_tracer::TraceLogger::shl_i8::<23>(
                    crate::src::maglev::maglev_tracer::TraceLogger::shl::<i32>(
                        crate::src::maglev::maglev_tracer::TraceLogger::shl_i8::<2>(
                            crate::src::maglev::maglev_tracer::TraceLogger::shl_4::<
                                crate::src::maglev::maglev_tracer::TraceColor,
                            >(
                                crate::src::maglev::maglev_tracer::TraceLogger::shl_i8::<16>(
                                    $t.live(),
                                    rt::literal(b"[loop-peeling] \0"),
                                ),
                                crate::src::maglev::maglev_tracer::TraceColor::DarkRed,
                            ),
                            $a,
                        ),
                        $a_2,
                    ),
                    $a_3,
                );
            }
        }
    };
}
pub(crate) use trace_peel_skip;

pub unsafe fn remap(vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode, v: *mut ValueNode) -> *mut ValueNode {
    if v.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    let it = RawHashSetValueNodePtrPairZoneAllocatorValueNode::find_const::<
        *mut ValueNode,
        map_slot_type<*mut ValueNode, *mut ValueNode>,
        FlatHashMapPolicyBase,
    >(&raw const (*vmap).base.base.base, &raw const v);
    if ne_const_iterator::<
        FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
        HashEqHash<*mut ValueNode>,
        HashEqEq<*mut ValueNode>,
        pair<*mut ValueNode, *mut ValueNode>,
        map_slot_type<*mut ValueNode, *mut ValueNode>,
    >(
        &raw const it,
        &RawHashSetValueNodePtrPairZoneAllocatorValueNode::end_const::<map_slot_type<*mut ValueNode, *mut ValueNode>>(
            &raw const (*vmap).base.base.base,
        ),
    ) {
        (*RawHashSetConstIteratorValueNodePtrFlatHashMapPolicyValueNode::arrow(&raw const it)).second
    } else {
        v
    }
}

pub unsafe fn register_if_labelled(graph: *mut Graph, node: *mut NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node(Graph::graph_labeller(graph), node);
    }
}

pub unsafe fn register_cloned_node(graph: *mut Graph, clone: *mut NodeBase, src: *const NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::register_node_with_provenance(
            Graph::graph_labeller(graph),
            clone,
            MaglevGraphLabeller::get_node_provenance(Graph::graph_labeller(graph), src),
        );
    }
    // Register the cloned deopt top frame(s) so passes walking the graph's frame
    // sets (e.g. RecomputePhiUseHintsProcessor) see the peeled iteration.
    if NodeBase::properties(clone).has_eager_deopt_info() {
        Graph::add_eager_top_frame(graph, DeoptInfo::top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo));
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let (top_frame, result_location, result_size) =
            LazyDeoptInfo::get_frame_for_cloning(NodeBase::lazy_deopt_info(clone)).parts();
        Graph::add_lazy_top_frame(graph, top_frame, result_location, result_size);
    }
}

pub unsafe fn loop_header_bytecode_offset(block: *mut BasicBlock) -> i32 {
    if !BasicBlock::has_state(block) {
        return -1;
    }
    MergePointInterpreterFrameState::merge_offset(BasicBlock::state(block))
}

/// Bumps `node`'s deopt-use counter the same way the graph builder does when
/// it stores a ValueNode into a deopt frame.
pub unsafe fn remap_and_add_deopt_use(
    vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode,
    v: *mut ValueNode,
    virtual_objects: *const VirtualObjectList,
) -> *mut ValueNode {
    let mapped = remap(vmap, v);
    if mapped.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    if NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(&raw const (*mapped).base.base) {
        return mapped;
    }
    ValueNode::add_deopt_use(mapped, virtual_objects);
    mapped
}

/// Recursively clone a DeoptFrame, remapping ValueNode references through
/// `vmap`. Frame-state values not in `vmap` are kept as-is (they're loop-
/// invariant relative to the body we're peeling). Bumps the use-count of
/// every ValueNode referenced by the cloned frame so subsequent dead-node
/// sweeping doesn't drop them.
pub unsafe fn clone_deopt_frame(
    src: *mut DeoptFrame,
    vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode,
    zone: *mut Zone,
) -> *mut DeoptFrame {
    if src.is_null() {
        return std::ptr::null_mut::<DeoptFrame>();
    }
    let parent_clone = clone_deopt_frame(DeoptFrame::parent(src), vmap, zone);
    let remapped_vos: VirtualObjectList =
        if !parent_clone.is_null() { DeoptFrame::get_virtual_objects(parent_clone) } else { VirtualObjectList::new() };
    match DeoptFrame::type_(src) {
        FrameType::InterpretedFrame => {
            let f = DeoptFrame::as_interpreted_mut(src);
            let info = InterpretedDeoptFrame::unit(f);
            let mut lvo = InterpretedDeoptFrame::last_virtual_object(f);
            if !lvo.is_null() {
                lvo = NodeBase::cast::<VirtualObject>(&raw mut (*remap(vmap, lvo as *mut ValueNode)).base.base);
            }
            let mut frame_vos = VirtualObjectList::with_head(lvo);
            let new_fs = Zone::make::<CompactInterpreterFrameState>(
                zone,
                CompactInterpreterFrameState::new(
                    info,
                    CompactInterpreterFrameState::liveness(InterpretedDeoptFrame::frame_state(f)),
                ),
            );
            CompactInterpreterFrameState::for_each_value::<CloneDeoptFrameClosure>(
                new_fs,
                info,
                &mut CloneDeoptFrameClosure { f, info, vmap, frame_vos: &raw mut frame_vos },
            );
            let closure = remap_and_add_deopt_use(vmap, *InterpretedDeoptFrame::closure(f), &raw const frame_vos);
            Zone::make_interpreted_deopt_frame(
                zone,
                info,
                new_fs,
                closure,
                lvo,
                InterpretedDeoptFrame::bytecode_position(f),
                InterpretedDeoptFrame::source_position(f),
                parent_clone,
            ) as *mut DeoptFrame
        }
        FrameType::InlinedArgumentsFrame => {
            let f = DeoptFrame::as_inlined_arguments_mut(src);
            let closure =
                remap_and_add_deopt_use(vmap, *InlinedArgumentsDeoptFrame::closure(f), &raw const remapped_vos);
            let args = Zone::allocate_array::<*mut ValueNode>(zone, InlinedArgumentsDeoptFrame::arguments(f).size());
            let mut i: usize = 0;
            while i < InlinedArgumentsDeoptFrame::arguments(f).size() {
                *args.add(i) = remap_and_add_deopt_use(
                    vmap,
                    *InlinedArgumentsDeoptFrame::arguments(f).index(i),
                    &raw const remapped_vos,
                );
                i += 1;
            }
            Zone::make_inlined_arguments_deopt_frame(
                zone,
                InlinedArgumentsDeoptFrame::unit(f),
                InlinedArgumentsDeoptFrame::bytecode_position(f),
                closure,
                Vector::<*mut ValueNode>::with_data(args, InlinedArgumentsDeoptFrame::arguments(f).size()),
                parent_clone,
            ) as *mut DeoptFrame
        }
        FrameType::ConstructInvokeStubFrame => {
            let f = DeoptFrame::as_construct_stub_mut(src);
            Zone::make_construct_invoke_stub_deopt_frame(
                zone,
                ConstructInvokeStubDeoptFrame::unit(f),
                ConstructInvokeStubDeoptFrame::source_position(f),
                remap_and_add_deopt_use(vmap, *ConstructInvokeStubDeoptFrame::receiver(f), &raw const remapped_vos),
                remap_and_add_deopt_use(vmap, *ConstructInvokeStubDeoptFrame::context(f), &raw const remapped_vos),
                parent_clone,
            ) as *mut DeoptFrame
        }
        FrameType::BuiltinContinuationFrame => {
            let f = DeoptFrame::as_builtin_continuation_mut(src);
            let params =
                Zone::allocate_array::<*mut ValueNode>(zone, BuiltinContinuationDeoptFrame::parameters(f).size());
            let mut i: usize = 0;
            while i < BuiltinContinuationDeoptFrame::parameters(f).size() {
                *params.add(i) = remap_and_add_deopt_use(
                    vmap,
                    *BuiltinContinuationDeoptFrame::parameters(f).index(i),
                    &raw const remapped_vos,
                );
                i += 1;
            }
            let mut js_target = OptionalRef::<JSFunctionRef>::new();
            if BuiltinContinuationDeoptFrame::is_javascript(f) {
                js_target = OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(
                    BuiltinContinuationDeoptFrame::javascript_target(f),
                );
            }
            let p = BuiltinContinuationDeoptFrame::builtin_id(f);
            let a = Vector::<*mut ValueNode>::with_data(params, BuiltinContinuationDeoptFrame::parameters(f).size());
            let a_2 =
                remap_and_add_deopt_use(vmap, *BuiltinContinuationDeoptFrame::context(f), &raw const remapped_vos);
            Zone::make_builtin_continuation_deopt_frame(zone, *p, a, a_2, js_target, parent_clone) as *mut DeoptFrame
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneDeoptFrameClosure {
    pub f: *mut InterpretedDeoptFrame,
    pub info: *const MaglevCompilationUnit,
    pub vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode,
    pub frame_vos: *mut VirtualObjectList,
}

impl CloneDeoptFrameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, reg: Register) {
        let src_val = CompactInterpreterFrameState::get_value_of(
            InterpretedDeoptFrame::frame_state((*this).f),
            reg,
            (*this).info,
        );
        *dst = remap_and_add_deopt_use((*this).vmap, src_val, (*this).frame_vos);
    }
}

impl Call for CloneDeoptFrameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, reg: Register) {
        CloneDeoptFrameClosure::call(this, dst, reg)
    }
}

pub unsafe fn remap_cloned_deopt_info(
    src: *mut NodeBase,
    clone: *mut NodeBase,
    vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode,
    zone: *mut Zone,
) {
    if NodeBase::properties(clone).has_eager_deopt_info() {
        let cloned_top =
            clone_deopt_frame(DeoptInfo::top_frame(NodeBase::eager_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let cloned_top =
            clone_deopt_frame(DeoptInfo::top_frame(NodeBase::lazy_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::lazy_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
}

pub unsafe fn remap_cloned_exception_handler_info(src: *mut NodeBase, clone: *mut NodeBase) {
    if !NodeBase::properties(clone).can_throw() {
        return;
    }
    let src_info = NodeBase::exception_handler_info(src);
    if ExceptionHandlerInfo::should_lazy_deopt(src_info) {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::LAZY_DEOPT),
        );
    } else {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::NO_EXCEPTION_HANDLER),
        );
    }
}

/// Clone a single non-phi, non-control Node by raw byte copy; rewires its
/// inputs via vmap; for nodes carrying eager/lazy deopt info, also clones the
/// deopt frame chain in-place.
pub unsafe fn clone_node_with_remap(
    src: *mut Node,
    vmap: *const ZoneAbslFlatHashMapValueNodePtrValueNode,
    zone: *mut Zone,
) -> *mut Node {
    let mut clone: *mut Node = std::ptr::null_mut::<Node>();
    match NodeBase::opcode(src as *const NodeBase) {
        Opcode::AssertInt32 => {
            clone = NodeBase::clone_raw_2::<AssertInt32, 0, 2, NodeTMixin<Node, AssertInt32>, { INPUT_COUNT_2 }>(
                NodeBase::cast::<AssertInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AssertRangeInt32 => {
            clone = NodeBase::clone_raw_2::<AssertRangeInt32, 0, 1, NodeTMixin<Node, AssertRangeInt32>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<AssertRangeInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AssertRangeFloat64 => {
            clone = NodeBase::clone_raw_2::<
                AssertRangeFloat64,
                0,
                1,
                NodeTMixin<Node, AssertRangeFloat64>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<AssertRangeFloat64>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckDynamicValue => {
            clone = NodeBase::clone_raw_2::<
                CheckDynamicValue,
                56,
                2,
                NodeTMixin<Node, CheckDynamicValue>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckDynamicValue>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckInt32IsSmi => {
            clone = NodeBase::clone_raw_2::<CheckInt32IsSmi, 56, 1, NodeTMixin<Node, CheckInt32IsSmi>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckInt32IsSmi>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckUint32IsSmi => {
            clone = NodeBase::clone_raw_2::<
                CheckUint32IsSmi,
                56,
                1,
                NodeTMixin<Node, CheckUint32IsSmi>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckUint32IsSmi>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckIntPtrIsSmi => {
            clone = NodeBase::clone_raw_2::<
                CheckIntPtrIsSmi,
                56,
                1,
                NodeTMixin<Node, CheckIntPtrIsSmi>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckIntPtrIsSmi>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckFloat64IsSmi => {
            clone = NodeBase::clone_raw_2::<
                CheckFloat64IsSmi,
                56,
                1,
                NodeTMixin<Node, CheckFloat64IsSmi>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckFloat64IsSmi>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckHoleyFloat64IsSmi => {
            clone = NodeBase::clone_raw_2::<
                CheckHoleyFloat64IsSmi,
                56,
                1,
                NodeTMixin<Node, CheckHoleyFloat64IsSmi>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckHoleyFloat64IsSmi>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckHeapObject => {
            clone = NodeBase::clone_raw_2::<CheckHeapObject, 56, 1, NodeTMixin<Node, CheckHeapObject>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckHeapObject>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckInt32Condition => {
            clone = NodeBase::clone_raw_2::<
                CheckInt32Condition,
                56,
                2,
                NodeTMixin<Node, CheckInt32Condition>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckInt32Condition>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckCacheIndicesNotCleared => {
            clone = NodeBase::clone_raw_2::<
                CheckCacheIndicesNotCleared,
                56,
                2,
                NodeTMixin<Node, CheckCacheIndicesNotCleared>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckCacheIndicesNotCleared>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckJSDataViewBounds => {
            clone = NodeBase::clone_raw_2::<
                CheckJSDataViewBounds,
                56,
                2,
                NodeTMixin<Node, CheckJSDataViewBounds>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckJSDataViewBounds>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckTypedArrayBounds => {
            clone = NodeBase::clone_raw_2::<
                CheckTypedArrayBounds,
                56,
                2,
                NodeTMixin<Node, CheckTypedArrayBounds>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckTypedArrayBounds>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckTypedArrayValid => {
            clone = NodeBase::clone_raw_2::<
                CheckTypedArrayValid,
                56,
                1,
                NodeTMixin<Node, CheckTypedArrayValid>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckTypedArrayValid>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckMaps => {
            clone = NodeBase::clone_raw_2::<CheckMaps, 56, 1, NodeTMixin<Node, CheckMaps>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckMaps>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckHomomorphicMap => {
            clone = NodeBase::clone_raw_2::<
                CheckHomomorphicMap,
                64,
                1,
                NodeTMixin<Node, CheckHomomorphicMap>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckHomomorphicMap>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckMapsWithMigrationAndDeopt => {
            clone = NodeBase::clone_raw_2::<
                CheckMapsWithMigrationAndDeopt,
                64,
                1,
                NodeTMixin<Node, CheckMapsWithMigrationAndDeopt>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckMapsWithMigrationAndDeopt>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckMapsWithMigration => {
            clone = NodeBase::clone_raw_2::<
                CheckMapsWithMigration,
                64,
                1,
                NodeTMixin<Node, CheckMapsWithMigration>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckMapsWithMigration>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckMapsWithAlreadyLoadedMap => {
            clone = NodeBase::clone_raw_2::<
                CheckMapsWithAlreadyLoadedMap,
                56,
                2,
                NodeTMixin<Node, CheckMapsWithAlreadyLoadedMap>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<CheckMapsWithAlreadyLoadedMap>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckDetectableCallable => {
            clone = NodeBase::clone_raw_2::<
                CheckDetectableCallable,
                56,
                1,
                NodeTMixin<Node, CheckDetectableCallable>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckDetectableCallable>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckJSReceiverOrNullOrUndefined => {
            clone = NodeBase::clone_raw_2::<
                CheckJSReceiverOrNullOrUndefined,
                56,
                1,
                NodeTMixin<Node, CheckJSReceiverOrNullOrUndefined>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckJSReceiverOrNullOrUndefined>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckNotHole => {
            clone = NodeBase::clone_raw_2::<CheckNotHole, 56, 1, NodeTMixin<Node, CheckNotHole>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckNotHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckNotUndefined => {
            clone = NodeBase::clone_raw_2::<
                CheckNotUndefined,
                56,
                1,
                NodeTMixin<Node, CheckNotUndefined>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckNotUndefined>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckHoleyFloat64NotHoleOrUndefined => {
            clone = NodeBase::clone_raw_2::<
                CheckHoleyFloat64NotHoleOrUndefined,
                56,
                1,
                NodeTMixin<Node, CheckHoleyFloat64NotHoleOrUndefined>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckHoleyFloat64NotHoleOrUndefined>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckNumber => {
            clone = NodeBase::clone_raw_2::<CheckNumber, 56, 1, NodeTMixin<Node, CheckNumber>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckNumber>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckSmi => {
            clone = NodeBase::clone_raw_2::<CheckSmi, 56, 1, NodeTMixin<Node, CheckSmi>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckSmi>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckString => {
            clone = NodeBase::clone_raw_2::<CheckString, 56, 1, NodeTMixin<Node, CheckString>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckStringOrStringWrapper => {
            clone = NodeBase::clone_raw_2::<
                CheckStringOrStringWrapper,
                56,
                1,
                NodeTMixin<Node, CheckStringOrStringWrapper>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckStringOrStringWrapper>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CheckStringOrOddball => {
            clone = NodeBase::clone_raw_2::<
                CheckStringOrOddball,
                56,
                1,
                NodeTMixin<Node, CheckStringOrOddball>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckStringOrOddball>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckSymbol => {
            clone = NodeBase::clone_raw_2::<CheckSymbol, 56, 1, NodeTMixin<Node, CheckSymbol>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckSymbol>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckValue => {
            clone = NodeBase::clone_raw_2::<CheckValue, 56, 1, NodeTMixin<Node, CheckValue>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckValueEqualsInt32 => {
            clone = NodeBase::clone_raw_2::<
                CheckValueEqualsInt32,
                56,
                1,
                NodeTMixin<Node, CheckValueEqualsInt32>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckValueEqualsInt32>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckFloat64SameValue => {
            clone = NodeBase::clone_raw_2::<
                CheckFloat64SameValue,
                56,
                1,
                NodeTMixin<Node, CheckFloat64SameValue>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckFloat64SameValue>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckValueEqualsString => {
            clone = NodeBase::clone_raw_2::<
                CheckValueEqualsString,
                64,
                1,
                NodeTMixin<Node, CheckValueEqualsString>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckValueEqualsString>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::CheckInstanceType => {
            clone = NodeBase::clone_raw_2::<
                CheckInstanceType,
                56,
                1,
                NodeTMixin<Node, CheckInstanceType>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<CheckInstanceType>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::Dead => {
            clone = NodeBase::clone_raw_2::<Dead, 0, 0, NodeTMixin<Node, Dead>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Dead>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::DebugBreak => {
            clone = NodeBase::clone_raw_2::<DebugBreak, 0, 0, NodeTMixin<Node, DebugBreak>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<DebugBreak>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Retain => {
            clone = NodeBase::clone_raw_2::<Retain, 0, 1, NodeTMixin<Node, Retain>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Retain>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::MajorGCForCompilerTesting => {
            clone = NodeBase::clone_raw_2::<
                MajorGCForCompilerTesting,
                0,
                0,
                NodeTMixin<Node, MajorGCForCompilerTesting>,
                { INPUT_COUNT_0 },
            >(NodeBase::cast::<MajorGCForCompilerTesting>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::FunctionEntryStackCheck => {
            clone = NodeBase::clone_raw_2::<
                FunctionEntryStackCheck,
                72,
                0,
                NodeTMixin<Node, FunctionEntryStackCheck>,
                { INPUT_COUNT_0 },
            >(NodeBase::cast::<FunctionEntryStackCheck>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::GeneratorStore => {
            clone = NodeBase::clone_raw_generator_store(NodeBase::cast::<GeneratorStore>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreMap => {
            clone = NodeBase::clone_raw_2::<StoreMap, 8, 1, NodeTMixin<Node, StoreMap>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<StoreMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StoreFixedArrayElementWithWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreFixedArrayElementWithWriteBarrier,
                8,
                3,
                NodeTMixin<Node, StoreFixedArrayElementWithWriteBarrier>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreFixedArrayElementWithWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreFixedArrayElementNoWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreFixedArrayElementNoWriteBarrier,
                8,
                3,
                NodeTMixin<Node, StoreFixedArrayElementNoWriteBarrier>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreFixedArrayElementNoWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreFixedDoubleArrayElement,
                0,
                3,
                NodeTMixin<Node, StoreFixedDoubleArrayElement>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreFixedDoubleArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreFixedDoubleArrayHole => {
            clone = NodeBase::clone_raw_2::<
                StoreFixedDoubleArrayHole,
                0,
                2,
                NodeTMixin<Node, StoreFixedDoubleArrayHole>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreFixedDoubleArrayHole>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreFixedHoleyDoubleArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreFixedHoleyDoubleArrayElement,
                0,
                3,
                NodeTMixin<Node, StoreFixedHoleyDoubleArrayElement>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreFixedHoleyDoubleArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreInt32 => {
            clone = NodeBase::clone_raw_2::<StoreInt32, 0, 2, NodeTMixin<Node, StoreInt32>, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StoreInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StoreFloat64 => {
            clone = NodeBase::clone_raw_2::<StoreFloat64, 0, 2, NodeTMixin<Node, StoreFloat64>, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StoreFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StoreIntTypedArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreIntTypedArrayElement,
                0,
                3,
                NodeTMixin<Node, StoreIntTypedArrayElement>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreIntTypedArrayElement>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreDoubleTypedArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreDoubleTypedArrayElement,
                0,
                3,
                NodeTMixin<Node, StoreDoubleTypedArrayElement>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<StoreDoubleTypedArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreIntConstantTypedArrayElement,
                0,
                2,
                NodeTMixin<Node, StoreIntConstantTypedArrayElement>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreIntConstantTypedArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreDoubleConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_2::<
                StoreDoubleConstantTypedArrayElement,
                0,
                2,
                NodeTMixin<Node, StoreDoubleConstantTypedArrayElement>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreDoubleConstantTypedArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreInt32DataViewElement => {
            clone = NodeBase::clone_raw_2::<
                StoreInt32DataViewElement,
                0,
                5,
                NodeTMixin<Node, StoreInt32DataViewElement>,
                { INPUT_COUNT_5 },
            >(NodeBase::cast::<StoreInt32DataViewElement>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreDoubleDataViewElement => {
            clone = NodeBase::clone_raw_2::<
                StoreDoubleDataViewElement,
                0,
                5,
                NodeTMixin<Node, StoreDoubleDataViewElement>,
                { INPUT_COUNT_5 },
            >(NodeBase::cast::<StoreDoubleDataViewElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreTaggedFieldNoWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreTaggedFieldNoWriteBarrier,
                8,
                2,
                NodeTMixin<Node, StoreTaggedFieldNoWriteBarrier>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreTaggedFieldNoWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreTaggedFieldWithWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreTaggedFieldWithWriteBarrier,
                8,
                2,
                NodeTMixin<Node, StoreTaggedFieldWithWriteBarrier>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreTaggedFieldWithWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreSmiContextCell => {
            clone = NodeBase::clone_raw_2::<
                StoreSmiContextCell,
                8,
                2,
                NodeTMixin<Node, StoreSmiContextCell>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreSmiContextCell>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreInt32ContextCell => {
            clone = NodeBase::clone_raw_2::<
                StoreInt32ContextCell,
                0,
                2,
                NodeTMixin<Node, StoreInt32ContextCell>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreInt32ContextCell>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreFloat64ContextCell => {
            clone = NodeBase::clone_raw_2::<
                StoreFloat64ContextCell,
                0,
                2,
                NodeTMixin<Node, StoreFloat64ContextCell>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreFloat64ContextCell>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::StoreContextSlotWithWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreContextSlotWithWriteBarrier,
                72,
                2,
                NodeTMixin<Node, StoreContextSlotWithWriteBarrier>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreContextSlotWithWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::StoreTrustedPointerFieldWithWriteBarrier => {
            clone = NodeBase::clone_raw_2::<
                StoreTrustedPointerFieldWithWriteBarrier,
                8,
                2,
                NodeTMixin<Node, StoreTrustedPointerFieldWithWriteBarrier>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<StoreTrustedPointerFieldWithWriteBarrier>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::HandleNoHeapWritesInterrupt => {
            clone = NodeBase::clone_raw_2::<
                HandleNoHeapWritesInterrupt,
                72,
                0,
                NodeTMixin<Node, HandleNoHeapWritesInterrupt>,
                { INPUT_COUNT_0 },
            >(NodeBase::cast::<HandleNoHeapWritesInterrupt>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ReduceInterruptBudgetForLoop => {
            clone = NodeBase::clone_raw_2::<
                ReduceInterruptBudgetForLoop,
                128,
                1,
                NodeTMixin<Node, ReduceInterruptBudgetForLoop>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ReduceInterruptBudgetForLoop>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ReduceInterruptBudgetForReturn => {
            clone = NodeBase::clone_raw_2::<
                ReduceInterruptBudgetForReturn,
                8,
                1,
                NodeTMixin<Node, ReduceInterruptBudgetForReturn>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ReduceInterruptBudgetForReturn>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ThrowReferenceErrorIfTdzHole => {
            clone = NodeBase::clone_raw_2::<
                ThrowReferenceErrorIfTdzHole,
                96,
                1,
                NodeTMixin<Node, ThrowReferenceErrorIfTdzHole>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ThrowReferenceErrorIfTdzHole>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ThrowSuperNotCalledIfTdzHole => {
            clone = NodeBase::clone_raw_2::<
                ThrowSuperNotCalledIfTdzHole,
                96,
                1,
                NodeTMixin<Node, ThrowSuperNotCalledIfTdzHole>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ThrowSuperNotCalledIfTdzHole>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            clone = NodeBase::clone_raw_2::<
                ThrowSuperAlreadyCalledIfNotTdzHole,
                96,
                1,
                NodeTMixin<Node, ThrowSuperAlreadyCalledIfNotTdzHole>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ThrowIfNotCallable => {
            clone = NodeBase::clone_raw_2::<
                ThrowIfNotCallable,
                96,
                1,
                NodeTMixin<Node, ThrowIfNotCallable>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<ThrowIfNotCallable>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::ThrowIfNotSuperConstructor => {
            clone = NodeBase::clone_raw_2::<
                ThrowIfNotSuperConstructor,
                96,
                2,
                NodeTMixin<Node, ThrowIfNotSuperConstructor>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<ThrowIfNotSuperConstructor>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::TransitionElementsKindOrCheckMap => {
            clone = NodeBase::clone_raw_2::<
                TransitionElementsKindOrCheckMap,
                64,
                2,
                NodeTMixin<Node, TransitionElementsKindOrCheckMap>,
                { INPUT_COUNT_2 },
            >(NodeBase::cast::<TransitionElementsKindOrCheckMap>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::SetContinuationPreservedEmbedderData => {
            clone = NodeBase::clone_raw_2::<
                SetContinuationPreservedEmbedderData,
                0,
                1,
                NodeTMixin<Node, SetContinuationPreservedEmbedderData>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<SetContinuationPreservedEmbedderData>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::FulfillPromise => {
            clone = NodeBase::clone_raw_2::<FulfillPromise, 0, 2, NodeTMixin<Node, FulfillPromise>, { INPUT_COUNT_2 }>(
                NodeBase::cast::<FulfillPromise>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckMaglevType => {
            clone = NodeBase::clone_raw_2::<CheckMaglevType, 0, 1, NodeTMixin<Node, CheckMaglevType>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckMaglevType>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Trap => {
            clone = NodeBase::clone_raw_2::<Trap, 0, 0, NodeTMixin<Node, Trap>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Trap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ConstantGapMove => {
            clone = NodeBase::clone_raw_2::<ConstantGapMove, 0, 0, NodeTMixin<Node, ConstantGapMove>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<ConstantGapMove>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GapMove => {
            clone = NodeBase::clone_raw_2::<GapMove, 0, 0, NodeTMixin<Node, GapMove>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<GapMove>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TransitionAndStoreArrayElement => {
            clone = NodeBase::clone_raw_2::<
                TransitionAndStoreArrayElement,
                8,
                3,
                NodeTMixin<Node, TransitionAndStoreArrayElement>,
                { INPUT_COUNT_3 },
            >(NodeBase::cast::<TransitionAndStoreArrayElement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::TurbofanStaticAssert => {
            clone = NodeBase::clone_raw_2::<
                TurbofanStaticAssert,
                0,
                1,
                NodeTMixin<Node, TurbofanStaticAssert>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<TurbofanStaticAssert>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::AssertPeeled => {
            clone = NodeBase::clone_raw_2::<AssertPeeled, 0, 0, NodeTMixin<Node, AssertPeeled>, { INPUT_COUNT_0 }>(
                NodeBase::cast::<AssertPeeled>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AssertEscapeAnalysisElided => {
            clone = NodeBase::clone_raw_2::<
                AssertEscapeAnalysisElided,
                0,
                1,
                NodeTMixin<Node, AssertEscapeAnalysisElided>,
                { INPUT_COUNT_1 },
            >(NodeBase::cast::<AssertEscapeAnalysisElided>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::AssumeMap => {
            clone = NodeBase::clone_raw_2::<AssumeMap, 0, 1, NodeTMixin<Node, AssumeMap>, { INPUT_COUNT_1 }>(
                NodeBase::cast::<AssumeMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AssumeType => {
            clone =
                NodeBase::clone_raw_assume_type(NodeBase::cast::<AssumeType>(src as *mut NodeBase), zone) as *mut Node;
        }
        Opcode::Identity => {
            clone = NodeBase::clone_raw::<Identity, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Identity>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::DeadValue => {
            clone = NodeBase::clone_raw::<DeadValue, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<DeadValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AllocationBlock => {
            clone = NodeBase::clone_raw::<AllocationBlock, 8, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<AllocationBlock>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ArgumentsElements => {
            clone = NodeBase::clone_raw::<ArgumentsElements, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ArgumentsElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ArgumentsLength => {
            clone = NodeBase::clone_raw::<ArgumentsLength, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<ArgumentsLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::RestLength => {
            clone = NodeBase::clone_raw::<RestLength, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<RestLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Call => {
            clone = NodeBase::clone_raw_3::<maglev_ir::Call, 144>(
                NodeBase::cast::<maglev_ir::Call>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallBuiltin => {
            clone = NodeBase::clone_raw_3::<CallBuiltin, 88>(NodeBase::cast::<CallBuiltin>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CallForwardVarargs => {
            clone = NodeBase::clone_raw_3::<CallForwardVarargs, 88>(
                NodeBase::cast::<CallForwardVarargs>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallRuntime => {
            clone = NodeBase::clone_raw_3::<CallRuntime, 88>(NodeBase::cast::<CallRuntime>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::CallWithArrayLike => {
            clone = NodeBase::clone_raw::<CallWithArrayLike, 88, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<CallWithArrayLike>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallWithSpread => {
            clone = NodeBase::clone_raw_3::<CallWithSpread, 88>(
                NodeBase::cast::<CallWithSpread>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallKnownApiFunction => {
            clone = NodeBase::clone_raw_3::<CallKnownApiFunction, 88>(
                NodeBase::cast::<CallKnownApiFunction>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallKnownBuiltin => {
            clone = NodeBase::clone_raw_3::<CallKnownBuiltin, 152>(
                NodeBase::cast::<CallKnownBuiltin>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallKnownJSFunction => {
            clone = NodeBase::clone_raw_3::<CallKnownJSFunction, 96>(
                NodeBase::cast::<CallKnownJSFunction>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CallSelf => {
            clone = NodeBase::clone_raw_3::<CallSelf, 88>(NodeBase::cast::<CallSelf>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::Construct => {
            clone = NodeBase::clone_raw_3::<Construct, 88>(NodeBase::cast::<Construct>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        Opcode::ConstructForwardVarargs => {
            clone = NodeBase::clone_raw_3::<ConstructForwardVarargs, 88>(
                NodeBase::cast::<ConstructForwardVarargs>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckConstructResult => {
            clone = NodeBase::clone_raw::<CheckConstructResult, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<CheckConstructResult>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckDerivedConstructResult => {
            clone = NodeBase::clone_raw::<CheckDerivedConstructResult, 96, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckDerivedConstructResult>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ConstructWithSpread => {
            clone = NodeBase::clone_raw_3::<ConstructWithSpread, 88>(
                NodeBase::cast::<ConstructWithSpread>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ConvertReceiver => {
            clone = NodeBase::clone_raw::<ConvertReceiver, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ConvertReceiver>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ConvertHoleToUndefined => {
            clone = NodeBase::clone_raw::<ConvertHoleToUndefined, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ConvertHoleToUndefined>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateArrayLiteral => {
            clone = NodeBase::clone_raw::<CreateArrayLiteral, 88, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<CreateArrayLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateShallowArrayLiteral => {
            clone = NodeBase::clone_raw::<CreateShallowArrayLiteral, 88, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<CreateShallowArrayLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateObjectLiteral => {
            clone = NodeBase::clone_raw::<CreateObjectLiteral, 88, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<CreateObjectLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateShallowObjectLiteral => {
            clone = NodeBase::clone_raw::<CreateShallowObjectLiteral, 88, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<CreateShallowObjectLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateFunctionContext => {
            clone = NodeBase::clone_raw::<CreateFunctionContext, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CreateFunctionContext>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateClosure => {
            clone = NodeBase::clone_raw::<CreateClosure, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CreateClosure>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::FastCreateClosure => {
            clone = NodeBase::clone_raw::<FastCreateClosure, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<FastCreateClosure>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateRegExpLiteral => {
            clone = NodeBase::clone_raw::<CreateRegExpLiteral, 88, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<CreateRegExpLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::DeleteProperty => {
            clone = NodeBase::clone_raw::<DeleteProperty, 88, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<DeleteProperty>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::EnsureWritableFastElements => {
            clone = NodeBase::clone_raw::<EnsureWritableFastElements, 8, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<EnsureWritableFastElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ExtendPropertiesBackingStore => {
            clone = NodeBase::clone_raw::<ExtendPropertiesBackingStore, 64, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ExtendPropertiesBackingStore>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::InlinedAllocation => {
            clone = NodeBase::clone_raw::<InlinedAllocation, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<InlinedAllocation>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ForInPrepare => {
            clone = NodeBase::clone_raw::<ForInPrepare, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ForInPrepare>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ForInNext => {
            clone = NodeBase::clone_raw::<ForInNext, 88, 5, { INPUT_COUNT_5 }>(
                NodeBase::cast::<ForInNext>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GeneratorRestoreRegister => {
            clone = NodeBase::clone_raw::<GeneratorRestoreRegister, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GeneratorRestoreRegister>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GetIterator => {
            clone = NodeBase::clone_raw::<GetIterator, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GetIterator>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GetSecondReturnedValue => {
            clone = NodeBase::clone_raw::<GetSecondReturnedValue, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<GetSecondReturnedValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GetTemplateObject => {
            clone = NodeBase::clone_raw::<GetTemplateObject, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<GetTemplateObject>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::HasInPrototypeChain => {
            clone = NodeBase::clone_raw::<HasInPrototypeChain, 96, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<HasInPrototypeChain>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::InitialValue => {
            clone = NodeBase::clone_raw::<InitialValue, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<InitialValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadTaggedField => {
            clone = NodeBase::clone_raw::<LoadTaggedField, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadTaggedField>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadContextSlotNoCells => {
            clone = NodeBase::clone_raw::<LoadContextSlotNoCells, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadContextSlotNoCells>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadContextSlot => {
            clone = NodeBase::clone_raw::<LoadContextSlot, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadContextSlot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadFloat64 => {
            clone = NodeBase::clone_raw::<LoadFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadInt32 => {
            clone = NodeBase::clone_raw::<LoadInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadTaggedFieldByFieldIndex => {
            clone = NodeBase::clone_raw::<LoadTaggedFieldByFieldIndex, 8, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadTaggedFieldByFieldIndex>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadFixedArrayElement => {
            clone = NodeBase::clone_raw::<LoadFixedArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadFixedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw::<LoadFixedDoubleArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadFixedDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadHoleyFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw::<LoadHoleyFixedDoubleArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadHoleyFixedDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadInt32DataViewElement => {
            clone = NodeBase::clone_raw::<LoadInt32DataViewElement, 0, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<LoadInt32DataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadUint32DataViewElement => {
            clone = NodeBase::clone_raw::<LoadUint32DataViewElement, 0, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<LoadUint32DataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDoubleDataViewElement => {
            clone = NodeBase::clone_raw::<LoadDoubleDataViewElement, 0, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<LoadDoubleDataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadTypedArrayLength => {
            clone = NodeBase::clone_raw::<LoadTypedArrayLength, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadTypedArrayLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDataViewByteLength => {
            clone = NodeBase::clone_raw::<LoadDataViewByteLength, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadDataViewByteLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDataViewDataPointer => {
            clone = NodeBase::clone_raw::<LoadDataViewDataPointer, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadDataViewDataPointer>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadSignedIntTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadSignedIntTypedArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadSignedIntTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadUnsignedIntTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadUnsignedIntTypedArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadUnsignedIntTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDoubleTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadDoubleTypedArrayElement, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadDoubleTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadSignedIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadSignedIntConstantTypedArrayElement, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadSignedIntConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadUnsignedIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadUnsignedIntConstantTypedArrayElement, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadUnsignedIntConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDoubleConstantTypedArrayElement => {
            clone = NodeBase::clone_raw::<LoadDoubleConstantTypedArrayElement, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadDoubleConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadEnumCacheLength => {
            clone = NodeBase::clone_raw::<LoadEnumCacheLength, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadEnumCacheLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadGlobal => {
            clone = NodeBase::clone_raw::<LoadGlobal, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LoadGlobal>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadNamedGeneric => {
            clone = NodeBase::clone_raw::<LoadNamedGeneric, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<LoadNamedGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadNamedFromSuperGeneric => {
            clone = NodeBase::clone_raw::<LoadNamedFromSuperGeneric, 88, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<LoadNamedFromSuperGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LoadDictionaryField => {
            clone = NodeBase::clone_raw::<LoadDictionaryField, 96, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<LoadDictionaryField>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::MaybeGrowFastElements => {
            clone = NodeBase::clone_raw::<MaybeGrowFastElements, 64, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<MaybeGrowFastElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::MigrateMapIfNeeded => {
            clone = NodeBase::clone_raw::<MigrateMapIfNeeded, 64, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<MigrateMapIfNeeded>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SetNamedGeneric => {
            clone = NodeBase::clone_raw::<SetNamedGeneric, 88, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<SetNamedGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::DefineNamedOwnGeneric => {
            clone = NodeBase::clone_raw::<DefineNamedOwnGeneric, 88, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<DefineNamedOwnGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StoreInArrayLiteralGeneric => {
            clone = NodeBase::clone_raw::<StoreInArrayLiteralGeneric, 88, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<StoreInArrayLiteralGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StoreGlobal => {
            clone = NodeBase::clone_raw::<StoreGlobal, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StoreGlobal>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GetKeyedGeneric => {
            clone = NodeBase::clone_raw::<GetKeyedGeneric, 88, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<GetKeyedGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SetKeyedGeneric => {
            clone = NodeBase::clone_raw::<SetKeyedGeneric, 88, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<SetKeyedGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::DefineKeyedOwnGeneric => {
            clone = NodeBase::clone_raw::<DefineKeyedOwnGeneric, 88, 5, { INPUT_COUNT_5 }>(
                NodeBase::cast::<DefineKeyedOwnGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Phi => {}
        Opcode::RegisterInput => {
            clone = NodeBase::clone_raw::<RegisterInput, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<RegisterInput>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedInternalizedString => {
            clone = NodeBase::clone_raw::<CheckedInternalizedString, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedInternalizedString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {
            clone = NodeBase::clone_raw::<TruncateCheckedNumberAsSafeIntToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateCheckedNumberAsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {
            clone = NodeBase::clone_raw::<TruncateUnsafeNumberAsSafeIntToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateUnsafeNumberAsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateFloat64AsSafeIntToInt32 => {
            clone = NodeBase::clone_raw::<TruncateFloat64AsSafeIntToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateFloat64AsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {
            clone = NodeBase::clone_raw::<TruncateHoleyFloat64AsSafeIntToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateHoleyFloat64AsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateCheckedNumberOrOddballToInt32 => {
            clone = NodeBase::clone_raw::<TruncateCheckedNumberOrOddballToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateCheckedNumberOrOddballToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateUnsafeNumberOrOddballToInt32 => {
            clone = NodeBase::clone_raw::<TruncateUnsafeNumberOrOddballToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateUnsafeNumberOrOddballToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<TruncateFloat64ToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateHoleyFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<TruncateHoleyFloat64ToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TruncateUint32ToInt32 => {
            clone = NodeBase::clone_raw::<TruncateUint32ToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TruncateUint32ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ToUint8Clamped => {
            clone = NodeBase::clone_raw::<Int32ToUint8Clamped, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Uint32ToUint8Clamped => {
            clone = NodeBase::clone_raw::<Uint32ToUint8Clamped, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Uint32ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64ToUint8Clamped => {
            clone = NodeBase::clone_raw::<Float64ToUint8Clamped, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedNumberOrOddballToUint8Clamped => {
            clone = NodeBase::clone_raw::<CheckedNumberOrOddballToUint8Clamped, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedNumberOrOddballToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32CountLeadingZeros => {
            clone = NodeBase::clone_raw::<Int32CountLeadingZeros, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32CountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TaggedCountLeadingZeros => {
            clone = NodeBase::clone_raw::<TaggedCountLeadingZeros, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TaggedCountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64CountLeadingZeros => {
            clone = NodeBase::clone_raw::<Float64CountLeadingZeros, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64CountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::IntPtrToBoolean => {
            clone = NodeBase::clone_raw::<IntPtrToBoolean, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<IntPtrToBoolean>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedNumberOrOddballToFloat64 => {
            clone = NodeBase::clone_raw::<CheckedNumberOrOddballToFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedNumberOrOddballToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<CheckedNumberOrOddballToHoleyFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedNumberOrOddballToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeNumberOrOddballToFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeNumberOrOddballToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeNumberOrOddballToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeNumberOrOddballToHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeNumberOrOddballToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeHoleyFloat64ToFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeHoleyFloat64ToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeHoleyFloat64ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeFloat64ToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeFloat64ToHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeFloat64ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64ToSilencedFloat64 => {
            clone = NodeBase::clone_raw::<Float64ToSilencedFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64ToSilencedFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::HoleyFloat64IsUndefinedOrHole => {
            clone = NodeBase::clone_raw::<HoleyFloat64IsUndefinedOrHole, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<HoleyFloat64IsUndefinedOrHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::LogicalNot => {
            clone = NodeBase::clone_raw::<LogicalNot, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<LogicalNot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SetPendingMessage => {
            clone = NodeBase::clone_raw::<SetPendingMessage, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<SetPendingMessage>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringAt => {
            clone = NodeBase::clone_raw::<StringAt, 8, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StringAt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringEqual => {
            clone = NodeBase::clone_raw::<StringEqual, 64, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StringEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringLength => {
            clone = NodeBase::clone_raw::<StringLength, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<StringLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringConcat => {
            clone = NodeBase::clone_raw::<StringConcat, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<StringConcat>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringIndexOf => {
            clone = NodeBase::clone_raw::<StringIndexOf, 0, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<StringIndexOf>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringLocaleCompareIntl => {
            clone = NodeBase::clone_raw::<StringLocaleCompareIntl, 88, 4, { INPUT_COUNT_4 }>(
                NodeBase::cast::<StringLocaleCompareIntl>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ConsStringMap => {
            clone = NodeBase::clone_raw::<ConsStringMap, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ConsStringMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnwrapStringWrapper => {
            clone = NodeBase::clone_raw::<UnwrapStringWrapper, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnwrapStringWrapper>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToBoolean => {
            clone = NodeBase::clone_raw::<ToBoolean, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ToBoolean>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToBooleanLogicalNot => {
            clone = NodeBase::clone_raw::<ToBooleanLogicalNot, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ToBooleanLogicalNot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::AllocateElementsArray => {
            clone = NodeBase::clone_raw::<AllocateElementsArray, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<AllocateElementsArray>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TaggedEqual => {
            clone = NodeBase::clone_raw::<TaggedEqual, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<TaggedEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TaggedNotEqual => {
            clone = NodeBase::clone_raw::<TaggedNotEqual, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<TaggedNotEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TestInstanceOf => {
            clone = NodeBase::clone_raw::<TestInstanceOf, 144, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<TestInstanceOf>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TestUndetectable => {
            clone = NodeBase::clone_raw::<TestUndetectable, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TestUndetectable>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TestTypeOf => {
            clone = NodeBase::clone_raw::<TestTypeOf, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<TestTypeOf>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToName => {
            clone = NodeBase::clone_raw::<ToName, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ToName>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToNumberOrNumeric => {
            clone = NodeBase::clone_raw::<ToNumberOrNumeric, 96, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ToNumberOrNumeric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToObject => {
            clone = NodeBase::clone_raw::<ToObject, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ToObject>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ToString => {
            clone = NodeBase::clone_raw::<ToString, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<ToString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TransitionElementsKind => {
            clone = NodeBase::clone_raw::<TransitionElementsKind, 8, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<TransitionElementsKind>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ToString => {
            clone = NodeBase::clone_raw::<Int32ToString, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32ToString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64ToString => {
            clone = NodeBase::clone_raw::<Float64ToString, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64ToString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SmiToString => {
            clone = NodeBase::clone_raw::<SmiToString, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<SmiToString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::NumberToString => {
            clone = NodeBase::clone_raw::<NumberToString, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<NumberToString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UpdateJSArrayLength => {
            clone = NodeBase::clone_raw::<UpdateJSArrayLength, 0, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<UpdateJSArrayLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::VirtualObject => {
            clone = NodeBase::clone_raw::<VirtualObject, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<VirtualObject>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GetContinuationPreservedEmbedderData => {
            clone = NodeBase::clone_raw::<GetContinuationPreservedEmbedderData, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<GetContinuationPreservedEmbedderData>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ReturnedValue => {
            clone =
                NodeBase::clone_raw_3::<ReturnedValue, 8>(NodeBase::cast::<ReturnedValue>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        Opcode::StringSlice => {
            clone = NodeBase::clone_raw::<StringSlice, 0, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<StringSlice>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::StringSubstring => {
            clone = NodeBase::clone_raw::<StringSubstring, 0, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<StringSubstring>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::HeapConstant => {
            clone = NodeBase::clone_raw::<HeapConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<HeapConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Constant => {
            clone = NodeBase::clone_raw::<Float64Constant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Float64Constant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::HoleyFloat64Constant => {
            clone = NodeBase::clone_raw::<HoleyFloat64Constant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<HoleyFloat64Constant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Constant => {
            clone = NodeBase::clone_raw::<Int32Constant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Int32Constant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Uint32Constant => {
            clone = NodeBase::clone_raw::<Uint32Constant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Uint32Constant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::IntPtrConstant => {
            clone = NodeBase::clone_raw::<IntPtrConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<IntPtrConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::RootConstant => {
            clone = NodeBase::clone_raw::<RootConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<RootConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SmiConstant => {
            clone = NodeBase::clone_raw::<SmiConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<SmiConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TaggedIndexConstant => {
            clone = NodeBase::clone_raw::<TaggedIndexConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<TaggedIndexConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::TrustedConstant => {
            clone = NodeBase::clone_raw::<TrustedConstant, 0, 0, { INPUT_COUNT_0 }>(
                NodeBase::cast::<TrustedConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeInt32ToFloat64 => {
            clone = NodeBase::clone_raw::<ChangeInt32ToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeInt32ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeInt32ToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<ChangeInt32ToHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeInt32ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeIntPtrToFloat64 => {
            clone = NodeBase::clone_raw::<ChangeIntPtrToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeIntPtrToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeUint32ToFloat64 => {
            clone = NodeBase::clone_raw::<ChangeUint32ToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeUint32ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeUint32ToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<ChangeUint32ToHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeUint32ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ChangeFloat64ToHoleyFloat64 => {
            clone = NodeBase::clone_raw::<ChangeFloat64ToHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ChangeFloat64ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<CheckedFloat64ToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedFloat64ToUint32 => {
            clone = NodeBase::clone_raw::<CheckedFloat64ToUint32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedFloat64ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedFloat64ToSmiSizedInt32 => {
            clone = NodeBase::clone_raw::<CheckedFloat64ToSmiSizedInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedFloat64ToSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {
            clone = NodeBase::clone_raw::<CheckedHoleyFloat64ToSmiSizedInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedHoleyFloat64ToSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedHoleyFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<CheckedHoleyFloat64ToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedHoleyFloat64ToUint32 => {
            clone = NodeBase::clone_raw::<CheckedHoleyFloat64ToUint32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedHoleyFloat64ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedHoleyFloat64ToFloat64 => {
            clone = NodeBase::clone_raw::<CheckedHoleyFloat64ToFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedHoleyFloat64ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedInt32ToUint32 => {
            clone = NodeBase::clone_raw::<CheckedInt32ToUint32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedInt32ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedIntPtrToInt32 => {
            clone = NodeBase::clone_raw::<CheckedIntPtrToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedIntPtrToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedIntPtrToUint32 => {
            clone = NodeBase::clone_raw::<CheckedIntPtrToUint32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedIntPtrToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedObjectToIndex => {
            clone = NodeBase::clone_raw::<CheckedObjectToIndex, 64, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedObjectToIndex>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedNumberToInt32 => {
            clone = NodeBase::clone_raw::<CheckedNumberToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedNumberToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedNumberToFloat64 => {
            clone = NodeBase::clone_raw::<CheckedNumberToFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedNumberToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiSizedInt32 => {
            clone = NodeBase::clone_raw::<CheckedSmiSizedInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiTagFloat64 => {
            clone = NodeBase::clone_raw::<CheckedSmiTagFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiTagFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiTagHoleyFloat64 => {
            clone = NodeBase::clone_raw::<CheckedSmiTagHoleyFloat64, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiTagHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiTagInt32 => {
            clone = NodeBase::clone_raw::<CheckedSmiTagInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiTagInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiTagIntPtr => {
            clone = NodeBase::clone_raw::<CheckedSmiTagIntPtr, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiTagIntPtr>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiTagUint32 => {
            clone = NodeBase::clone_raw::<CheckedSmiTagUint32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiTagUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiUntag => {
            clone = NodeBase::clone_raw::<CheckedSmiUntag, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiUntag>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedUint32ToInt32 => {
            clone = NodeBase::clone_raw::<CheckedUint32ToInt32, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedUint32ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64ToTagged => {
            clone = NodeBase::clone_raw::<Float64ToTagged, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64ToTagged>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::HoleyFloat64ToTagged => {
            clone = NodeBase::clone_raw::<HoleyFloat64ToTagged, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<HoleyFloat64ToTagged>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ToNumber => {
            clone = NodeBase::clone_raw::<Int32ToNumber, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32ToNumber>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::IntPtrToNumber => {
            clone = NodeBase::clone_raw::<IntPtrToNumber, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<IntPtrToNumber>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Uint32ToNumber => {
            clone = NodeBase::clone_raw::<Uint32ToNumber, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Uint32ToNumber>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<UnsafeFloat64ToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeHoleyFloat64ToInt32 => {
            clone = NodeBase::clone_raw::<UnsafeHoleyFloat64ToInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeInt32ToUint32 => {
            clone = NodeBase::clone_raw::<UnsafeInt32ToUint32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeInt32ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeNumberToFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeNumberToFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeNumberToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiTagInt32 => {
            clone = NodeBase::clone_raw::<UnsafeSmiTagInt32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiTagInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiTagFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeSmiTagFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiTagFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiTagHoleyFloat64 => {
            clone = NodeBase::clone_raw::<UnsafeSmiTagHoleyFloat64, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiTagHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiTagIntPtr => {
            clone = NodeBase::clone_raw::<UnsafeSmiTagIntPtr, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiTagIntPtr>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiTagUint32 => {
            clone = NodeBase::clone_raw::<UnsafeSmiTagUint32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiTagUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::UnsafeSmiUntag => {
            clone = NodeBase::clone_raw::<UnsafeSmiUntag, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<UnsafeSmiUntag>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32BitwiseAnd => {
            clone = NodeBase::clone_raw::<Int32BitwiseAnd, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32BitwiseAnd>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32BitwiseOr => {
            clone = NodeBase::clone_raw::<Int32BitwiseOr, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32BitwiseOr>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32BitwiseXor => {
            clone = NodeBase::clone_raw::<Int32BitwiseXor, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32BitwiseXor>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ShiftLeft => {
            clone = NodeBase::clone_raw::<Int32ShiftLeft, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32ShiftLeft>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ShiftRight => {
            clone = NodeBase::clone_raw::<Int32ShiftRight, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32ShiftRight>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ShiftRightLogical => {
            clone = NodeBase::clone_raw::<Int32ShiftRightLogical, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32ShiftRightLogical>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32AbsWithOverflow => {
            clone = NodeBase::clone_raw::<Int32AbsWithOverflow, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32AbsWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Add => {
            clone = NodeBase::clone_raw::<Int32Add, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32Add>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Subtract => {
            clone = NodeBase::clone_raw::<Int32Subtract, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32Subtract>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Multiply => {
            clone = NodeBase::clone_raw::<Int32Multiply, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32Multiply>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32MultiplyOverflownBits => {
            clone = NodeBase::clone_raw::<Int32MultiplyOverflownBits, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32MultiplyOverflownBits>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Divide => {
            clone = NodeBase::clone_raw::<Int32Divide, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32Divide>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Increment => {
            clone = NodeBase::clone_raw::<Int32Increment, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32Increment>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Decrement => {
            clone = NodeBase::clone_raw::<Int32Decrement, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32Decrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32AddWithOverflow => {
            clone = NodeBase::clone_raw::<Int32AddWithOverflow, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32AddWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32SubtractWithOverflow => {
            clone = NodeBase::clone_raw::<Int32SubtractWithOverflow, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32SubtractWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32MultiplyWithOverflow => {
            clone = NodeBase::clone_raw::<Int32MultiplyWithOverflow, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32MultiplyWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32DivideWithOverflow => {
            clone = NodeBase::clone_raw::<Int32DivideWithOverflow, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32DivideWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ModulusWithOverflow => {
            clone = NodeBase::clone_raw::<Int32ModulusWithOverflow, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32ModulusWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32BitwiseNot => {
            clone = NodeBase::clone_raw::<Int32BitwiseNot, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32BitwiseNot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32NegateWithOverflow => {
            clone = NodeBase::clone_raw::<Int32NegateWithOverflow, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32NegateWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32IncrementWithOverflow => {
            clone = NodeBase::clone_raw::<Int32IncrementWithOverflow, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32IncrementWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32DecrementWithOverflow => {
            clone = NodeBase::clone_raw::<Int32DecrementWithOverflow, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32DecrementWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32Compare => {
            clone = NodeBase::clone_raw::<Int32Compare, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Int32Compare>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Int32ToBoolean => {
            clone = NodeBase::clone_raw::<Int32ToBoolean, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Int32ToBoolean>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Abs => {
            clone = NodeBase::clone_raw::<Float64Abs, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64Abs>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Add => {
            clone = NodeBase::clone_raw::<Float64Add, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Add>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64SpeculateSafeAdd => {
            clone = NodeBase::clone_raw::<Float64SpeculateSafeAdd, 56, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64SpeculateSafeAdd>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Subtract => {
            clone = NodeBase::clone_raw::<Float64Subtract, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Subtract>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Multiply => {
            clone = NodeBase::clone_raw::<Float64Multiply, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Multiply>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Divide => {
            clone = NodeBase::clone_raw::<Float64Divide, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Divide>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Exponentiate => {
            clone = NodeBase::clone_raw::<Float64Exponentiate, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Exponentiate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Modulus => {
            clone = NodeBase::clone_raw::<Float64Modulus, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Modulus>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Negate => {
            clone = NodeBase::clone_raw::<Float64Negate, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64Negate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Max => {
            clone = NodeBase::clone_raw::<Float64Max, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Max>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Min => {
            clone = NodeBase::clone_raw::<Float64Min, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Min>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64RoundToFloat32 => {
            clone = NodeBase::clone_raw::<Float64RoundToFloat32, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64RoundToFloat32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Round => {
            clone = NodeBase::clone_raw::<Float64Round, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64Round>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Compare => {
            clone = NodeBase::clone_raw::<Float64Compare, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Compare>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64SameValue => {
            clone = NodeBase::clone_raw::<Float64SameValue, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64SameValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64ToBoolean => {
            clone = NodeBase::clone_raw::<Float64ToBoolean, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64ToBoolean>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Ieee754Unary => {
            clone = NodeBase::clone_raw::<Float64Ieee754Unary, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64Ieee754Unary>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Ieee754Binary => {
            clone = NodeBase::clone_raw::<Float64Ieee754Binary, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<Float64Ieee754Binary>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::Float64Sqrt => {
            clone = NodeBase::clone_raw::<Float64Sqrt, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Float64Sqrt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiIncrement => {
            clone = NodeBase::clone_raw::<CheckedSmiIncrement, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiIncrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CheckedSmiDecrement => {
            clone = NodeBase::clone_raw::<CheckedSmiDecrement, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CheckedSmiDecrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericAdd => {
            clone = NodeBase::clone_raw::<GenericAdd, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericAdd>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericSubtract => {
            clone = NodeBase::clone_raw::<GenericSubtract, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericSubtract>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericMultiply => {
            clone = NodeBase::clone_raw::<GenericMultiply, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericMultiply>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericDivide => {
            clone = NodeBase::clone_raw::<GenericDivide, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericDivide>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericModulus => {
            clone = NodeBase::clone_raw::<GenericModulus, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericModulus>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericExponentiate => {
            clone = NodeBase::clone_raw::<GenericExponentiate, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericExponentiate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericBitwiseAnd => {
            clone = NodeBase::clone_raw::<GenericBitwiseAnd, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericBitwiseAnd>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericBitwiseOr => {
            clone = NodeBase::clone_raw::<GenericBitwiseOr, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericBitwiseOr>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericBitwiseXor => {
            clone = NodeBase::clone_raw::<GenericBitwiseXor, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericBitwiseXor>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericShiftLeft => {
            clone = NodeBase::clone_raw::<GenericShiftLeft, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericShiftLeft>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericShiftRight => {
            clone = NodeBase::clone_raw::<GenericShiftRight, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericShiftRight>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericShiftRightLogical => {
            clone = NodeBase::clone_raw::<GenericShiftRightLogical, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericShiftRightLogical>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericBitwiseNot => {
            clone = NodeBase::clone_raw::<GenericBitwiseNot, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<GenericBitwiseNot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericNegate => {
            clone = NodeBase::clone_raw::<GenericNegate, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<GenericNegate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericIncrement => {
            clone = NodeBase::clone_raw::<GenericIncrement, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<GenericIncrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericDecrement => {
            clone = NodeBase::clone_raw::<GenericDecrement, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<GenericDecrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericEqual => {
            clone = NodeBase::clone_raw::<GenericEqual, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericStrictEqual => {
            clone = NodeBase::clone_raw::<GenericStrictEqual, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericStrictEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericLessThan => {
            clone = NodeBase::clone_raw::<GenericLessThan, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericLessThan>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericLessThanOrEqual => {
            clone = NodeBase::clone_raw::<GenericLessThanOrEqual, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericLessThanOrEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericGreaterThan => {
            clone = NodeBase::clone_raw::<GenericGreaterThan, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericGreaterThan>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::GenericGreaterThanOrEqual => {
            clone = NodeBase::clone_raw::<GenericGreaterThanOrEqual, 88, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<GenericGreaterThanOrEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::BigIntBinaryOperation => {
            clone = NodeBase::clone_raw::<BigIntBinaryOperation, 120, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<BigIntBinaryOperation>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::BigIntCompare => {
            clone = NodeBase::clone_raw::<BigIntCompare, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<BigIntCompare>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::BigIntNegate => {
            clone = NodeBase::clone_raw::<BigIntNegate, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<BigIntNegate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::BuiltinStringFromCharCode => {
            clone = NodeBase::clone_raw::<BuiltinStringFromCharCode, 8, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<BuiltinStringFromCharCode>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {
            clone = NodeBase::clone_raw::<BuiltinStringPrototypeCharCodeOrCodePointAt, 8, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<BuiltinStringPrototypeCharCodeOrCodePointAt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::CreateFastArrayElements => {
            clone = NodeBase::clone_raw::<CreateFastArrayElements, 0, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<CreateFastArrayElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::NewConsString => {
            clone = NodeBase::clone_raw::<NewConsString, 0, 3, { INPUT_COUNT_3 }>(
                NodeBase::cast::<NewConsString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::MapPrototypeGet => {
            clone = NodeBase::clone_raw::<MapPrototypeGet, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<MapPrototypeGet>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::MapPrototypeGetInt32Key => {
            clone = NodeBase::clone_raw::<MapPrototypeGetInt32Key, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<MapPrototypeGetInt32Key>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::SetPrototypeHas => {
            clone = NodeBase::clone_raw::<SetPrototypeHas, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<SetPrototypeHas>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::WeakMapPrototypeGet => {
            clone = NodeBase::clone_raw::<WeakMapPrototypeGet, 0, 2, { INPUT_COUNT_2 }>(
                NodeBase::cast::<WeakMapPrototypeGet>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ObjectIsArray => {
            clone = NodeBase::clone_raw::<ObjectIsArray, 88, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ObjectIsArray>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        Opcode::ProcessWasmArgument => {
            clone = NodeBase::clone_raw::<ProcessWasmArgument, 56, 1, { INPUT_COUNT_1 }>(
                NodeBase::cast::<ProcessWasmArgument>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        _ => {}
    }
    check_not_null!(clone, c"(clone) != nullptr");
    // Wire inputs: read each input from `src`, remap, set on clone. A src input
    // can be null (a dead node whose inputs were cleared without shrinking
    // input_count); clone_raw already nulled the clone's input slots and set_input
    // DCHECKs non-null, so leave those slots null.
    let mut i: i32 = 0;
    while i < NodeBase::input_count(clone as *const NodeBase) {
        'next: {
            let in_ = NodeBase::input(src as *mut NodeBase, i).node();
            if in_.is_null() {
                break 'next;
            }
            NodeBase::set_input(clone as *mut NodeBase, i, remap(vmap, in_));
        }
        i += 1;
    }
    // Patch eager/lazy deopt info: clone the deopt frame chain.
    remap_cloned_deopt_info(src as *mut NodeBase, clone as *mut NodeBase, vmap, zone);
    clone
}

/// Returns true if the node is safe to omit from the peeled iteration.
/// These nodes (loop-interrupt + OSR triggers) are only meaningful at the
/// loop's back-edge and produce no value used elsewhere.
pub unsafe fn is_skippable_in_peel(node: *mut Node) -> bool {
    NodeBase::is::<{ NodeBase::OPCODE_OF_HANDLE_NO_HEAP_WRITES_INTERRUPT as u16 }>(node as *const NodeBase)
        || NodeBase::is::<{ NodeBase::OPCODE_OF_REDUCE_INTERRUPT_BUDGET_FOR_LOOP as u16 }>(node as *const NodeBase)
}

/// TODO(victorgomes): This might be too conservative. To investigate.
/// Returns true if cloning `node` would corrupt graph-level bookkeeping that
/// the peeler cannot replicate (escape/elide maps for allocations, context
/// allocation tracking, etc.). Conservative; opcodes get added here as their
/// side tables are understood.
pub unsafe fn node_has_untrackable_side_state(node: *mut Node) -> bool {
    match NodeBase::opcode(node as *const NodeBase) {
        // TODO(victorgomes): Allocation folding is disabled on turbolev, check if
        // we need to bail for these nodes.
        // TODO(victorgomes): support AllocateElementsArray — peeling a loop that
        // contains it would let the array be allocated only once.
        Opcode::InlinedAllocation
        | Opcode::AllocationBlock
        | Opcode::AllocateElementsArray
        | Opcode::CreateFunctionContext => true,
        _ => false,
    }
}

/// Substitutes Phi references inside a deopt-info's frame chain. For each
/// ValueNode reference that is a key in `replacements` (the keys are always
/// Phis), replaces it with the mapped value, updating use counts. Used by the
/// peeler to redirect downstream deopt-frame references from loop header
/// phis to the peel-exit-merge (PEM) phis. Goes through every input the
/// visitor exposes — closure, frame_state values, inlined arguments,
/// stub-frame receiver/context, builtin-continuation parameters/context —
/// so the rewire covers all four DeoptFrame::FrameType variants.
pub unsafe fn rewire_deopt_frame_phi_refs<DeoptInfoT: Copy>(
    info: *mut DeoptInfoT,
    replacements: *const ZoneAbslFlatHashMapPhiPtr,
) where
    DeoptInfoT: ForEachInput<RewireDeoptFramePhiRefsClosure<DeoptInfoT>, RewireDeoptFramePhiRefsClosure<DeoptInfoT>>,
{
    <DeoptInfoT as ForEachInput<
        RewireDeoptFramePhiRefsClosure<DeoptInfoT>,
        RewireDeoptFramePhiRefsClosure<DeoptInfoT>,
    >>::for_each_input(
        info,
        &mut RewireDeoptFramePhiRefsClosure::<DeoptInfoT> { replacements, _of: std::marker::PhantomData },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireDeoptFramePhiRefsClosure<DeoptInfoT> {
    pub replacements: *const ZoneAbslFlatHashMapPhiPtr,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> RewireDeoptFramePhiRefsClosure<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut ValueNode) {
        let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (**slot).base.base);
        if phi.is_null() {
            return;
        }
        let it = RawHashSetPhiPtrPairZoneAllocatorPhi::find_const::<
            *mut Phi,
            map_slot_type<*mut Phi, *mut Phi>,
            FlatHashMapPolicyBase,
        >(&raw const (*(*this).replacements).base.base.base, &raw const phi);
        if eq_const_iterator::<
            FlatHashMapPolicy<*mut Phi, *mut Phi>,
            HashEqHash<*mut Phi>,
            HashEqEq<*mut Phi>,
            pair<*mut Phi, *mut Phi>,
            map_slot_type<*mut Phi, *mut Phi>,
        >(
            &raw const it,
            &RawHashSetPhiPtrPairZoneAllocatorPhi::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                &raw const (*(*this).replacements).base.base.base,
            ),
        ) {
            return;
        }
        *slot = (*RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi::arrow(&raw const it)).second as *mut ValueNode;
        ValueNode::remove_use(phi as *mut ValueNode);
        ValueNode::add_use(*slot);
    }
}

/// Rewrites a node's input references that match the replacements map.
pub unsafe fn rewire_node_inputs(node: *mut NodeBase, replacements: *const ZoneAbslFlatHashMapPhiPtr) {
    let mut i: i32 = 0;
    while i < NodeBase::input_count(node) {
        'next: {
            let in_ = NodeBase::input(node, i).node();
            if in_.is_null() {
                break 'next;
            }
            let in_phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*in_).base.base);
            if !in_phi.is_null() {
                let it = RawHashSetPhiPtrPairZoneAllocatorPhi::find_const::<
                    *mut Phi,
                    map_slot_type<*mut Phi, *mut Phi>,
                    FlatHashMapPolicyBase,
                >(&raw const (*replacements).base.base.base, &raw const in_phi);
                if ne_const_iterator::<
                    FlatHashMapPolicy<*mut Phi, *mut Phi>,
                    HashEqHash<*mut Phi>,
                    HashEqEq<*mut Phi>,
                    pair<*mut Phi, *mut Phi>,
                    map_slot_type<*mut Phi, *mut Phi>,
                >(
                    &raw const it,
                    &RawHashSetPhiPtrPairZoneAllocatorPhi::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                        &raw const (*replacements).base.base.base,
                    ),
                ) {
                    NodeBase::change_input(
                        node,
                        i,
                        (*RawHashSetConstIteratorPhiPtrFlatHashMapPolicyPhi::arrow(&raw const it)).second
                            as *mut ValueNode,
                    );
                }
            }
        }
        i += 1;
    }
}

/// Rewrites every successor target of `control` from `from` to `to` in place.
/// Returns the number of edges retargeted.
pub unsafe fn retarget_control_successors(control: *mut ControlNode, from: *mut BasicBlock, to: *mut BasicBlock) {
    let uc = NodeBase::try_cast_unconditional_control_node(control as *mut NodeBase);
    if !uc.is_null() {
        if UnconditionalControlNode::target(uc) == from {
            UnconditionalControlNode::set_target(uc, to);
        }
    } else {
        let br = NodeBase::try_cast_branch_control_node(control as *mut NodeBase);
        if !br.is_null() {
            if BranchControlNode::if_true(br) == from {
                BranchControlNode::set_if_true(br, to);
            }
            if BranchControlNode::if_false(br) == from {
                BranchControlNode::set_if_false(br, to);
            }
        } else {
            let sw = NodeBase::try_cast::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(control as *mut NodeBase);
            if !sw.is_null() {
                let mut i: i32 = 0;
                while i < Switch::size(sw) {
                    if BasicBlockRef::block_ptr(Switch::targets(sw).offset(i as isize)) == from {
                        BasicBlockRef::set_block_ptr(Switch::targets(sw).offset(i as isize), to);
                    }
                    i += 1;
                }
                if Switch::has_fallthrough(sw) && Switch::fallthrough(sw) == from {
                    Switch::set_fallthrough(sw, to);
                }
            }
        }
    }
}

impl MaglevLoopPeeler {
    /// Matches each recorded peelable loop (identified during graph building by its
    /// owning compilation unit and loop-header bytecode offset) to its loop-header
    /// BasicBlock in the final, post-inlining graph, caching it in info.header.
    pub unsafe fn resolve_loop_header(this: *mut Self) {
        let range = Graph::blocks((*this).graph);
        for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            if !BasicBlock::is_loop(block) {
                continue;
            }
            if !BasicBlock::is_dead(block)
                && !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block))
            {
                ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*this).loop_headers, &raw const block);
            }
            let header_offset = loop_header_bytecode_offset(block);
            let unit = MergePointInterpreterFrameState::unit(BasicBlock::state(block));
            let it = find_if::<*mut MaglevLoopPeelInfo, ResolveLoopHeaderClosure, 0>(
                ZoneVector::<MaglevLoopPeelInfo>::begin(Graph::peelable_loops((*this).graph)),
                ZoneVector::<MaglevLoopPeelInfo>::end(Graph::peelable_loops((*this).graph)),
                ResolveLoopHeaderClosure { unit, header_offset },
            );
            if it != ZoneVector::<MaglevLoopPeelInfo>::end(Graph::peelable_loops((*this).graph)) {
                (*it).header = block;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveLoopHeaderClosure {
    pub unit: *const MaglevCompilationUnit,
    pub header_offset: i32,
}

impl ResolveLoopHeaderClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, info: *const MaglevLoopPeelInfo) -> bool {
        (*info).unit == (*this).unit && (*info).loop_header_offset == (*this).header_offset
    }
}

impl builder::Call<MaglevLoopPeelInfo> for ResolveLoopHeaderClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, info: *const MaglevLoopPeelInfo) -> bool {
        ResolveLoopHeaderClosure::call(this, info)
    }
}

impl MaglevLoopPeeler {
    /// Walks the graph in RPO from `header` to the back-edge to compute the
    /// natural-loop body. A block belongs to the loop iff it lies on the RPO
    /// segment between the header and the (unique) back-edge predecessor and is
    /// reducible-entry (all of its predecessors are already in the body). On the
    /// way, the function collects:
    ///   - body blocks in RPO with the back-edge cut,
    ///   - the unique back-edge predecessor (block whose JumpLoop targets header),
    ///   - one ExitEdge per body-block successor that leaves body_set, walking
    ///     past any existing EDGE_SPLIT pass-through to find the real downstream
    ///     block and recording the absorbed edge-split as `original_es`.
    /// TODO(victorgomes): finding the body by walking backward from the back-edge
    /// (à la Turboshaft's LoopFinder) is more precise than this forward RPO walk
    /// (e.g. it wouldn't count a block reached only via a `break` as in-loop);
    /// switch to it in a follow-up.
    /// Bails on:
    ///   - a nested loop in the body (a body block that is itself a loop header);
    ///     this is what restricts peeling to innermost loops,
    ///   - a body block with attached exception handlers.
    pub unsafe fn build_loop_info(
        ret: *mut optional_2<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>,
        this: *mut Self,
        header: *mut BasicBlock,
    ) {
        let header_offset = loop_header_bytecode_offset(header);
        // resolve_loop_header only tags loop blocks, and Run() rejects dead headers.
        rt::object!(loop_ = MaglevLoopPeelerLoopInfo::construct(Self::zone(this)));
        (*loop_).preheader = BasicBlock::forward_predecessor(header);
        let backedge = BasicBlock::backedge_predecessor(header);
        // With predecessor_count == 2 and a fully-merged loop, both slots are set.
        // backedge_predecessor() is the last predecessor, the back-edge by
        // construction, so its control is a JumpLoop.
        // Walk RPO from header to backedge inclusive. For a reducible innermost
        // loop, body == RPO[header..backedge]. Build body and body_set in one
        // pass; bail on nested loops and irreducible entry blocks. After the
        // walk, body.front() == header and body.back() == backedge.
        let mut it = find_ptr::<*mut *mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph)),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph)),
            &raw const header,
        );
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*loop_).body, &raw const header);
        RawHashSetBasicBlockPtrZoneAllocator::insert_value(&raw mut (*loop_).body_set.base.base, &raw const header);
        if header == backedge {
            trace_peel_skip!(t, this, rt::literal(b"@\0"), header_offset, rt::literal(b": skip (infinite loop)\0"));
            *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
            return;
        }
        it = it.add(1); // Skip header.
        loop {
            let mut b = *it;
            if BasicBlock::is_loop(b) {
                trace_peel_skip!(t, this, rt::literal(b"@\0"), header_offset, rt::literal(b": skip (not innermost)\0"));
                *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
                return;
            }
            // Reducible-entry: for a reducible loop, every predecessor of a
            // non-header body block is itself a body block at an earlier RPO
            // position — i.e., already in body_set. In Maglev an irreducible entry
            // only comes from resumable generators, which we already skip.
            ZoneVector::<*mut BasicBlock>::push_back(&raw mut (*loop_).body, &raw const b);
            RawHashSetBasicBlockPtrZoneAllocator::insert_value(&raw mut (*loop_).body_set.base.base, &raw const b);
            let is = *it != backedge;
            it = it.add(1);
            if !is {
                break;
            }
        }
        // Classify out-of-body successor edges and collect exit edges.
        for mut b in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*loop_).body),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*loop_).body),
        ) {
            // TODO(victorgomes): support a catch block inside the loop body; its
            // exception merge state needs cloning support in clone_body_subgraph.
            if BasicBlock::has_state(b) && MergePointInterpreterFrameState::is_exception_handler(BasicBlock::state(b)) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<34>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_4::<TraceColor>(
                                        TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                        TraceColor::DarkRed,
                                    ),
                                    rt::literal(b"@\0"),
                                ),
                                header_offset,
                            ),
                            rt::literal(b": skip (catch block in loop body)\0"),
                        );
                    }
                }
                *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
                return;
            }
            // For each successor outside the body, record an ExitEdge.
            // If the exit edge is already an edge split, then the original iteration
            // has to funnel through the PEM after peeling. So instead of later
            // inserting a second edge-split, walk past the existing one to the real
            // downstream target and absorb it as `original_es` (its Jump gets
            // retargeted to the PEM in wire_exit_control).
            BasicBlock::for_each_successor::<BuildLoopInfoClosure>(
                b,
                &mut BuildLoopInfoClosure { loop_, b: &raw mut b },
            );
        }
        // A loop with no exit edges never leaves via a forward edge: either a truly
        // infinite loop (e.g. `while (true)` with no break/return), or a loop whose
        // only way out is terminal control (return/throw/deopt, which isn't a
        // successor edge leaving the body).
        if ZoneVector::<ExitEdge>::empty(&raw const (*loop_).exits) {
            trace_peel_skip!(t, this, rt::literal(b"@\0"), header_offset, rt::literal(b": skip (no exit edges)\0"));
            *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
            return;
        }
        // TODO(victorgomes): we only support exits whose target has no phi nodes,
        // and all no-phi exits must share the same downstream target. A
        // phi-bearing target or multiple distinct no-phi targets would each
        // require their own PEM with its own header-phi → pem-phi map, which
        // makes the downstream rewire walk ambiguous.
        // loop.exits is non-empty (checked above), so seed from the first target and
        // require every exit to share it.
        for e in rt::each(
            ZoneVector::<ExitEdge>::begin(&raw mut (*loop_).exits),
            ZoneVector::<ExitEdge>::end(&raw mut (*loop_).exits),
        ) {
            if BasicBlock::has_phi((*e).target) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<30>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_4::<TraceColor>(
                                        TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                        TraceColor::DarkRed,
                                    ),
                                    rt::literal(b"@\0"),
                                ),
                                header_offset,
                            ),
                            rt::literal(b": skip (exit target has phis)\0"),
                        );
                    }
                }
                *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
                return;
            }
            if (*ZoneVector::<ExitEdge>::front(&raw mut (*loop_).exits)).target != (*e).target {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<47>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_4::<TraceColor>(
                                        TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                        TraceColor::DarkRed,
                                    ),
                                    rt::literal(b"@\0"),
                                ),
                                header_offset,
                            ),
                            rt::literal(b": skip (multiple distinct no-phi exit targets)\0"),
                        );
                    }
                }
                *ret = optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::construct_from_v(ret, loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildLoopInfoClosure {
    pub loop_: *mut MaglevLoopPeelerLoopInfo,
    pub b: *mut *mut BasicBlock,
}

impl BuildLoopInfoClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        if RawHashSetBasicBlockPtrZoneAllocator::contains::<
            *mut BasicBlock,
            *mut BasicBlock,
            FlatHashSetPolicy<*mut BasicBlock>,
        >(&raw const (*(*this).loop_).body_set.base.base, &raw const succ)
        {
            return;
        }
        let mut edge = ExitEdge::new();
        edge.src = *(*this).b;
        if BasicBlock::is_edge_split_block(succ) {
            edge.original_es = succ;
            edge.target = UnconditionalControlNode::target(NodeBase::cast::<Jump>(
                BasicBlock::control_node(succ) as *mut NodeBase
            ) as *const UnconditionalControlNode);
        } else {
            edge.original_es = std::ptr::null_mut::<BasicBlock>();
            edge.target = succ;
        }
        if BasicBlock::has_state(edge.target) && BasicBlock::is_merge_block(edge.target) {
            // Record the exit's slot in the merge target's predecessor array:
            // rewire_loop_connections anchors the PEM at the lowest such slot and
            // removes the others; build_peel_exit_merge folds it into pem_pred_id.
            let immediate_pred: *mut BasicBlock =
                if !edge.original_es.is_null() { edge.original_es } else { *(*this).b };
            let predecessor_id = BasicBlock::get_predecessor_index(edge.target, immediate_pred);
            edge.predecessor_id = predecessor_id;
        } else {
            edge.predecessor_id = -1;
        }
        ZoneVector::<ExitEdge>::push_back(&raw mut (*(*this).loop_).exits, &raw const edge);
    }
}

impl maglev_basic_block::Call for BuildLoopInfoClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, succ: *mut BasicBlock) { BuildLoopInfoClosure::call(this, succ) }
}

impl MaglevLoopPeeler {
    pub unsafe fn is_cloneable(this: *const Self, loop_: *mut MaglevLoopPeelerLoopInfo) -> bool {
        let header_offset = loop_header_bytecode_offset(MaglevLoopPeelerLoopInfo::header(loop_));
        // Collect every value defined in the loop body so the walk further below can
        // reject any body value that is used outside the body (peeling would break
        // its dominance on the body-skipped path), and so peel_loop can prune them
        // from other loops' saved backedge KNAs.
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*loop_).body),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*loop_).body),
        ) {
            if !BasicBlock::is_loop(block) && BasicBlock::has_phi(block) {
                let range = BasicBlock::phis(block);
                let mut begin = <ThreadedListBase<Phi>>::begin(range);
                let end = <ThreadedListBase<Phi>>::end(range);
                while !begin.eq(end) {
                    let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                    RawHashSetValueNodePtrZoneAllocator::insert_value_phi(
                        &raw mut (*loop_).body_values.base.base,
                        &raw const phi,
                    );
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
                }
            }
            let range = BasicBlock::nodes(block);
            for node in rt::values(ZoneVector::<*mut Node>::begin(range), ZoneVector::<*mut Node>::end(range)) {
                if node.is_null() {
                    continue;
                }
                if is_skippable_in_peel(node) {
                    continue;
                }
                // TODO(victorgomes): support throwable nodes with a live catch block;
                // cloning one means cloning/sharing the catch block and its exception
                // merge state. Nodes with no live catch edge (no handler / lazy-deopt)
                // are cloned; see remap_cloned_exception_handler_info.
                if NodeBase::properties(node as *const NodeBase).can_throw() {
                    let info = NodeBase::exception_handler_info(node as *mut NodeBase);
                    if ExceptionHandlerInfo::has_exception_handler(info)
                        && !ExceptionHandlerInfo::should_lazy_deopt(info)
                    {
                        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                            && Tracer::is_enabled(&raw const (*this).tracer)
                        {
                            {
                                rt::temp!(t, TraceLogger);
                                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_2::<*const i8, CharTraitsI8>(
                                        TraceLogger::shl_i8::<46>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<2>(
                                                    TraceLogger::shl_4::<TraceColor>(
                                                        TraceLogger::shl_i8::<16>(
                                                            t.live(),
                                                            rt::literal(b"[loop-peeling] \0"),
                                                        ),
                                                        TraceColor::DarkRed,
                                                    ),
                                                    rt::literal(b"@\0"),
                                                ),
                                                header_offset,
                                            ),
                                            rt::literal(b": skip (throwable node with live catch block \0"),
                                        ),
                                        opcode_to_string(NodeBase::opcode(node as *const NodeBase)),
                                    ),
                                    rt::literal(b")\0"),
                                );
                            }
                        }
                        return false;
                    }
                }
                if node_has_untrackable_side_state(node) {
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl_i8::<24>(
                                TraceLogger::shl_2::<*const i8, CharTraitsI8>(
                                    TraceLogger::shl_i8::<26>(
                                        TraceLogger::shl::<i32>(
                                            TraceLogger::shl_i8::<2>(
                                                TraceLogger::shl_4::<TraceColor>(
                                                    TraceLogger::shl_i8::<16>(
                                                        t.live(),
                                                        rt::literal(b"[loop-peeling] \0"),
                                                    ),
                                                    TraceColor::DarkRed,
                                                ),
                                                rt::literal(b"@\0"),
                                            ),
                                            header_offset,
                                        ),
                                        rt::literal(b": skip (uncloneable node \0"),
                                    ),
                                    opcode_to_string(NodeBase::opcode(node as *const NodeBase)),
                                ),
                                rt::literal(b"untrackable side state)\0"),
                            );
                        }
                    }
                    return false;
                }
                let v = NodeBase::try_cast_value_node(node as *mut NodeBase);
                if !v.is_null() {
                    RawHashSetValueNodePtrZoneAllocator::insert_value(
                        &raw mut (*loop_).body_values.base.base,
                        &raw const v,
                    );
                }
            }
            let control = BasicBlock::control_node(block);
            if block != MaglevLoopPeelerLoopInfo::backedge(loop_) {
                if NodeBase::is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>(control as *const NodeBase) {
                    // TODO(victorgomes): Support Switch control nodes in loop peeling.
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl_i8::<41>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_4::<TraceColor>(
                                            TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                            TraceColor::DarkRed,
                                        ),
                                        rt::literal(b"@\0"),
                                    ),
                                    header_offset,
                                ),
                                rt::literal(b": skip (unsupported switch control node)\0"),
                            );
                        }
                    }
                    return false;
                }
                if NodeBase::is::<{ NodeBase::OPCODE_OF_THROW as u16 }>(control as *const NodeBase)
                    && ExceptionHandlerInfo::has_exception_handler(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                    && !ExceptionHandlerInfo::should_lazy_deopt(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                {
                    // TODO(victorgomes): Support live catch blocks.
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl_i8::<49>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_4::<TraceColor>(
                                            TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                            TraceColor::DarkRed,
                                        ),
                                        rt::literal(b"@\0"),
                                    ),
                                    header_offset,
                                ),
                                rt::literal(b": skip (unsupported throw with live catch block)\0"),
                            );
                        }
                    }
                    return false;
                }
                // This is not the backedge, and the loop is innermost.
            }
        }
        // TODO(victorgomes): bail if any non-header-phi body value has an use
        // outside the loop body. After peeling, body values are defined only
        // on the body-ran path (through the original header); body-skipped
        // paths go through PEM and bypass the body. A downstream use of a
        // non-phi body value would no longer be dominated by its definition
        // on the body-skipped path. Header phis are exempt because the
        // peeler rewires their downstream uses to the matching PEM phi.
        // Follow-up work: we could use Identities to relax this invariant and
        // avoid iterating the entire graph.
        if RawHashSetValueNodePtrZoneAllocator::empty(&raw const (*loop_).body_values.base.base) {
            return true;
        }
        let mut is_body_value = MaglevLoopPeelerIsCloneableClosure_3 { loop_ };
        let range = Graph::blocks((*this).graph);
        for b in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range)) {
            if RawHashSetBasicBlockPtrZoneAllocator::contains::<
                *mut BasicBlock,
                *mut BasicBlock,
                FlatHashSetPolicy<*mut BasicBlock>,
            >(&raw const (*loop_).body_set.base.base, &raw const b)
            {
                continue;
            }
            if BasicBlock::is_dead(b) {
                continue;
            }
            let mut uses_body_value = false;
            BasicBlock::for_each_node_and_control::<MaglevLoopPeelerIsCloneableClosure_4>(
                b,
                &mut MaglevLoopPeelerIsCloneableClosure_4 {
                    is_body_value: &raw mut is_body_value,
                    uses_body_value: &raw mut uses_body_value,
                },
            );
            if uses_body_value {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<36>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_4::<TraceColor>(
                                        TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                        TraceColor::DarkRed,
                                    ),
                                    rt::literal(b"@\0"),
                                ),
                                header_offset,
                            ),
                            rt::literal(b": skip (body value used downstream)\0"),
                        );
                    }
                }
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerIsCloneableClosure_3 {
    pub loop_: *mut MaglevLoopPeelerLoopInfo,
}

impl MaglevLoopPeelerIsCloneableClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, in_: *mut ValueNode) -> bool {
        if in_.is_null() {
            return false;
        }
        RawHashSetValueNodePtrZoneAllocator::contains::<*mut ValueNode, *mut ValueNode, FlatHashSetPolicy<*mut ValueNode>>(
            &raw const (*(*this).loop_).body_values.base.base,
            &raw const in_,
        ) || RawHashSetValueNodePtrZoneAllocator::contains::<
            *mut ValueNode,
            *mut ValueNode,
            FlatHashSetPolicy<*mut ValueNode>,
        >(&raw const (*(*this).loop_).body_values.base.base, &ValueNode::unwrap_identities_and_phis(in_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerIsCloneableClosure_4 {
    pub is_body_value: *mut MaglevLoopPeelerIsCloneableClosure_3,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeelerIsCloneableClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(n) {
            if MaglevLoopPeelerIsCloneableClosure_3::call((*this).is_body_value, NodeBase::input(n, i).node()) {
                *(*this).uses_body_value = true;
            }
            i += 1;
        }
        // Deopt frames also reference body values; a downstream frame-state
        // reference to a body value breaks dominance on the body-skipped path
        // just like a regular input would.
        if NodeBase::properties(n).has_eager_deopt_info() {
            EagerDeoptInfo::for_each_input::<MaglevLoopPeelerIsCloneableClosure>(
                NodeBase::eager_deopt_info(n),
                &mut MaglevLoopPeelerIsCloneableClosure {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            LazyDeoptInfo::for_each_input::<MaglevLoopPeelerIsCloneableClosure_2>(
                NodeBase::lazy_deopt_info(n),
                &mut MaglevLoopPeelerIsCloneableClosure_2 {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerIsCloneableClosure {
    pub is_body_value: *mut MaglevLoopPeelerIsCloneableClosure_3,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeelerIsCloneableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeelerIsCloneableClosure_3::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerIsCloneableClosure_2 {
    pub is_body_value: *mut MaglevLoopPeelerIsCloneableClosure_3,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeelerIsCloneableClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeelerIsCloneableClosure_3::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
}

impl maglev_graph::Call for MaglevLoopPeelerIsCloneableClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut NodeBase) { MaglevLoopPeelerIsCloneableClosure_4::call(this, n) }
}

impl maglev_code_generator::Call for MaglevLoopPeelerIsCloneableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut ValueNode) { MaglevLoopPeelerIsCloneableClosure::call(this, slot) }
}

impl maglev_code_generator::Call for MaglevLoopPeelerIsCloneableClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut ValueNode) { MaglevLoopPeelerIsCloneableClosure_2::call(this, slot) }
}

impl MaglevLoopPeeler {
    /// Peels the first iteration of a loop. For every control transfer leaving
    /// the loop body (the "exit edge"), the peeler joins the *cloned* (peeled)
    /// and the *original* iteration's exit-side at a dedicated Peel Exit Merge
    /// (PEM) block before reaching the original target.
    ///
    /// ─────────────────── Before peeling ───────────────────
    ///
    ///                ┌─────────────┐
    ///                │  Preheader  │
    ///                └──────┬──────┘
    ///                       │
    ///                       ▼
    ///                ┌─────────────┐   ◄────┐
    ///                │    Header   │        │
    ///                └──┬───────┬──┘        │
    ///             body  │       │ exit      │
    ///                   ▼       ▼           │  backedge
    ///                ┌──────┐  ┌─────────┐  │
    ///                │ Body │  │ loop_exit│  │
    ///                └──┬───┘  └─────────┘  │
    ///                   │                   │
    ///                   ▼                   │
    ///                ┌──────────┐           │
    ///                │ Backedge ├───────────┘
    ///                └──────────┘
    ///
    /// ─────────────────── After peeling ────────────────────
    ///
    /// (The diagram below shows the single-exit case for clarity. For a
    ///  multi-exit loop, the same per-exit structure repeats independently
    ///  for each exit edge. See note below.)
    ///
    ///          ┌─────────────┐
    ///          │  Preheader  │
    ///          └──────┬──────┘
    ///                 │
    ///                 ▼
    ///          ┌─────────────────┐
    ///          │  Cloned Header  │  (the peeled iteration)
    ///          └──┬───────────┬──┘
    ///       body  │           │ exit
    ///             ▼           ▼
    ///        ┌────────┐  ┌─────────┐
    ///        │ Cloned │  │  Edge   │
    ///        │  Body  │  │ Split A │
    ///        └────┬───┘  └────┬────┘
    ///             │           |
    ///             ▼           |
    ///        ┌──────────┐     └─────────┐
    ///        │  Cloned  │               |
    ///        │ Backedge │               |
    ///        └────┬─────┘               |
    ///             │                     |
    ///             ▼                     |
    ///  ┌────►┌─────────────┐            |
    ///  |     │    Header   │   (the original loop;
    ///  |     └──┬───────┬──┘    runs at most N - 1 more times)
    ///  |  body  │       │ exit          |
    ///  |        ▼       ▼               |
    ///  |      ┌──────┐  ┌─────────┐     |
    ///  |      │ Body │  │  Edge   │     |
    ///  |      └──┬───┘  │ Split B │     |
    ///  | back    │      └────┬────┘     |
    ///  | edge    ▼           |          |
    ///  |      ┌──────────┐   |          |
    ///  └──────┤ Backedge │   |          |
    ///         └──────────┘   |          |
    ///                        |          |
    ///                        ▼          ▼
    ///                ┌──────────────────────────┐
    ///                │            PEM           │ ◄─── 2-pred merge.
    ///                │  pred 0 ← Edge Split A   │      Phis merge
    ///                │  pred 1 ← Edge Split B   │      values from
    ///                └────────────┬─────────────┘      both paths.
    ///                             │
    ///                             ▼
    ///                        ┌──────────┐
    ///                        │ loop_exit │
    ///                        └──────────┘
    ///
    /// Multi-exit note: exits that share the same downstream target SHARE
    /// a PEM. For K exits all going to the same merge target T, the peeler
    /// builds ONE PEM with 2K predecessors and 2K-input phis.
    pub unsafe fn peel_loop(this: *mut Self, loop_: *const MaglevLoopPeelerLoopInfo) {
        rt::object!(ctx = PeelContext::construct(loop_, Self::zone(this)));
        Self::clone_body_subgraph(this, ctx);
        Self::build_peel_exit_merge(this, ctx);
        Self::wire_exit_control(this, ctx);
        Self::clone_loop_body_control(this, ctx);
        Self::rewire_downstream_phi_refs(this, ctx);
        Self::retarget_original_loop_exits(this, ctx);
        Self::rewire_loop_connections(this, ctx);
        Self::splice_peeled_blocks(this, ctx);
        if Graph::may_have_unreachable_blocks((*this).graph) {
            Graph::remove_unreachable_blocks((*this).graph);
        }
        let mut begin = RawHashSetValueNodePtrZoneAllocator::begin_const::<*mut ValueNode>(
            &raw const (*loop_).body_values.base.base,
        );
        let end =
            RawHashSetValueNodePtrZoneAllocator::end_const::<*mut ValueNode>(&raw const (*loop_).body_values.base.base);
        while ne_const_iterator::<
            FlatHashSetPolicy<*mut ValueNode>,
            HashEqHash<*mut ValueNode>,
            HashEqEq<*mut ValueNode>,
            *mut ValueNode,
            *mut ValueNode,
        >(&raw const begin, &raw const end)
        {
            let mut v = *RawHashSetConstIteratorValueNodePtrFlatHashSetPolicy::deref_2(&raw const begin);
            RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::emplace::<*mut BasicBlock>(
                &raw mut (*this).peeled_body_values.base.base.base,
                &raw mut v,
                &mut MaglevLoopPeelerLoopInfo::header(loop_),
            );
            RawHashSetConstIteratorValueNodePtrFlatHashSetPolicy::inc(&raw mut begin);
        }
        MergePointInterpreterFrameState::set_is_loop_with_peeled_iteration(BasicBlock::state(
            MaglevLoopPeelerLoopInfo::header(loop_),
        ));
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl::<usize>(
                    TraceLogger::shl_i8::<18>(
                        TraceLogger::shl::<usize>(
                            TraceLogger::shl_i8::<16>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_4::<TraceColor>(
                                            TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                            TraceColor::DarkGreen,
                                        ),
                                        rt::literal(b"@\0"),
                                    ),
                                    loop_header_bytecode_offset(MaglevLoopPeelerLoopInfo::header(loop_)),
                                ),
                                rt::literal(b": peeled (body=\0"),
                            ),
                            ZoneVector::<*mut BasicBlock>::size(&raw const (*loop_).body),
                        ),
                        rt::literal(b" block(s), exits=\0"),
                    ),
                    ZoneVector::<ExitEdge>::size(&raw const (*loop_).exits),
                );
            }
        }
    }

    /// Allocate one cloned BB per body block, then clone internal merge-block phis
    /// and non-control nodes. Populates ctx.block_map and ctx.value_map (with header
    /// phis pre-seeded to their pre-header inputs).
    pub unsafe fn clone_body_subgraph(this: *mut Self, ctx: *mut PeelContext) {
        // Header phis resolve to their pre-header input.
        if BasicBlock::has_phi(MaglevLoopPeelerLoopInfo::header((*ctx).loop_)) {
            let range = BasicBlock::phis(MaglevLoopPeelerLoopInfo::header((*ctx).loop_));
            let mut begin = <ThreadedListBase<Phi>>::begin(range);
            let end = <ThreadedListBase<Phi>>::end(range);
            while !begin.eq(end) {
                let mut phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                *RawHashMapValueNodeValueNode::index_phi(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                    Phi::forward_edge(phi);
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
        // Allocate one cloned block per body block, in RPO order.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            if block == MaglevLoopPeelerLoopInfo::header((*ctx).loop_) {
                let preds = Zone::allocate_array::<*mut BasicBlock>(Self::zone(this), 1);
                *preds.add(0) = (*(*ctx).loop_).preheader;
                let state = MergePointInterpreterFrameState::new_for_peel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    1,
                );
                let cloned_block = Zone::make::<BasicBlock>(Self::zone(this), BasicBlock::new(state, Self::zone(this)));
                *RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut block) =
                    cloned_block;
            } else if BasicBlock::is_merge_block(block) {
                let predecessor_count = BasicBlock::predecessor_count(block);
                let preds = Zone::allocate_array::<*mut BasicBlock>(Self::zone(this), predecessor_count as usize);
                for i in 0..predecessor_count {
                    *preds.offset(i as isize) = *RawHashMapBasicBlockBasicBlock_2::at::<*mut BasicBlock>(
                        &raw mut (*ctx).block_map.base.base,
                        &BasicBlock::predecessor_at(block, i),
                    );
                }
                let state = MergePointInterpreterFrameState::new_for_peel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    predecessor_count,
                );
                *RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut block) =
                    Zone::make::<BasicBlock>(Self::zone(this), BasicBlock::new(state, Self::zone(this)));
            } else {
                // kOther or EDGE_SPLIT: single predecessor.
                let cloned_block = Zone::make::<BasicBlock>(
                    Self::zone(this),
                    BasicBlock::new(
                        /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                        Self::zone(this),
                    ),
                );
                let pred = BasicBlock::predecessor(block);
                BasicBlock::set_predecessor(
                    cloned_block,
                    *RawHashMapBasicBlockBasicBlock_2::at::<*mut BasicBlock>(
                        &raw mut (*ctx).block_map.base.base,
                        &raw const pred,
                    ),
                );
                *RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut block) =
                    cloned_block;
            }
        }
        // Clone nodes per block.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            let dst_block =
                *RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut block);
            // Clone phis at internal merge blocks.
            if block != MaglevLoopPeelerLoopInfo::header((*ctx).loop_) && BasicBlock::has_phi(block) {
                let range = BasicBlock::phis(block);
                let mut begin = <ThreadedListBase<Phi>>::begin(range);
                let end = <ThreadedListBase<Phi>>::end(range);
                while !begin.eq(end) {
                    let mut phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                    let input_count = NodeBase::input_count(&raw const (*phi).base.base);
                    let clone_phi = NodeBase::make_usize_zone_move::<
                        *mut MergePointInterpreterFrameState,
                        Register,
                        NodeType,
                        Phi,
                        { NodeBase::OPCODE_OF_PHI as u16 },
                    >(
                        Self::zone(this),
                        input_count as usize,
                        &mut BasicBlock::state(dst_block),
                        &mut Phi::owner(phi),
                        &mut Phi::type_(phi),
                    );
                    for i in 0..input_count {
                        NodeBase::set_input(
                            &raw mut (*clone_phi).base.base,
                            i,
                            remap(&raw const (*ctx).value_map, NodeBase::input(&raw mut (*phi).base.base, i).node()),
                        );
                    }
                    <ThreadedListBase<Phi>>::add(
                        MergePointInterpreterFrameState::phis(BasicBlock::state(dst_block)),
                        clone_phi,
                    );
                    *RawHashMapValueNodeValueNode::index_phi(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                        clone_phi as *mut ValueNode;
                    register_cloned_node((*this).graph, &raw mut (*clone_phi).base.base, &raw const (*phi).base.base);
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
                }
            }
            ZoneVector::<*mut Node>::reserve(
                BasicBlock::nodes(dst_block),
                ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let range = BasicBlock::nodes(block);
            for node in rt::each(ZoneVector::<*mut Node>::begin(range), ZoneVector::<*mut Node>::end(range)) {
                if (*node).is_null() {
                    continue;
                }
                // This loop is being peeled now. A %AssertPeeled marker asserts exactly
                // that, so drop it from the original body (so it never reaches the
                // Turbolev backend) and don't clone it into the peeled iteration. A
                // %AssertNotPeeled marker asserts the opposite, so peeling violates it.
                let assert_peeled = NodeBase::try_cast::<AssertPeeled, { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 }>(
                    *node as *mut NodeBase,
                );
                if !assert_peeled.is_null() {
                    if !AssertPeeled::expect_peeled(assert_peeled) {
                        fatal!(c"%%AssertNotPeeled: loop was peeled");
                    }
                    *node = std::ptr::null_mut::<Node>();
                    continue;
                }
                if is_skippable_in_peel(*node) {
                    continue;
                }
                // Don't clone Identity nodes; fold each one away by mapping it to its
                // underlying value. That value may itself be defined earlier in the body
                // and thus already cloned, so Remap it to the clone (Remap leaves
                // loop-invariant values unchanged).
                if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(*node as *const NodeBase) {
                    let mut identity = NodeBase::cast::<ValueNode>(*node as *mut NodeBase);
                    *RawHashMapValueNodeValueNode::index_ptr_ref(
                        &raw mut (*ctx).value_map.base.base,
                        &raw mut identity,
                    ) = remap(&raw const (*ctx).value_map, ValueNode::unwrap_identities(identity));
                    continue;
                }
                let cloned = clone_node_with_remap(*node, &raw const (*ctx).value_map, Self::zone(this));
                NodeBase::set_owner(cloned as *mut NodeBase, dst_block);
                remap_cloned_exception_handler_info(*node as *mut NodeBase, cloned as *mut NodeBase);
                ZoneVector::<*mut Node>::push_back(BasicBlock::nodes(dst_block), &raw const cloned);
                let vn = NodeBase::try_cast_value_node(cloned as *mut NodeBase);
                if !vn.is_null() {
                    *RawHashMapValueNodeValueNode::index(
                        &raw mut (*ctx).value_map.base.base,
                        &mut NodeBase::cast::<ValueNode>(*node as *mut NodeBase),
                    ) = vn;
                }
                register_cloned_node((*this).graph, cloned as *mut NodeBase, *node as *const NodeBase);
            }
            // Control nodes are cloned later, in clone_loop_body_control, because a
            // cloned control node may target blocks/merges not created yet.
        }
    }

    /// For each exit edge, allocate edge-split blocks (Branch sources only) and a
    /// single shared PEM. The PEM gets one phi per loop-header phi, with the same
    /// owner: for every exit it merges the loop-entry value (the header phi's
    /// pre-header input, on the peeled path) with the header phi itself (on the
    /// original path). Mirroring the header phis this way lets the downstream rewire
    /// redirect each header-phi use to its PEM phi. All exits target the same no-phi
    /// block (build_loop_info guarantees this). Populates ctx.exit_edge_splits,
    /// ctx.pem and ctx.exit_target.
    ///
    ///                     PEM (Peel Exit Merge) block
    ///             ┌────────────────────────────────────────┐
    ///             │  Predecessors:                         │
    ///             │  [0]: Cloned ES 0 (or Cloned Src 0)    │ ◄── peeled path
    ///             │  [1]: Original ES 0 (or Original Src 0)│ ◄── original path
    ///             │  [2]: Cloned ES 1 (or Cloned Src 1)    │ ◄── peeled path
    ///             │  [3]: Original ES 1 (or Original Src 1)│ ◄── original path
    ///             │  ...                                   │
    ///             ├────────────────────────────────────────┤
    ///             │  Phis (pem_phi):                       │
    ///             │  inputs matching above predecessors:   │
    ///             │  [2*idx]:   loop-entry value (input 0) │
    ///             │  [2*idx+1]: loop phi value             │
    ///             └────────────────────────────────────────┘
    pub unsafe fn build_peel_exit_merge(this: *mut Self, ctx: *mut PeelContext) {
        // Allocate cloned_es / original_es per exit and classify the original side.
        let mut i: usize = 0;
        while i < ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge = ZoneVector::<ExitEdge>::index_const(&raw const (*(*ctx).loop_).exits, i);
                let cloned_src = *RawHashMapBasicBlockBasicBlock_2::index_2(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                let src_is_branch =
                    NodeBase::is_branch_control_node(BasicBlock::control_node((*exit_edge).src) as *const NodeBase);
                let splits = ZoneVector::<ExitEdgeSplits>::index(&raw mut (*ctx).exit_edge_splits, i);
                if !src_is_branch {
                    // Jump source: no edge split; the original Jump retargets to the PEM.
                    (*splits).kind = OriginalSplitKind::None;
                    break 'next;
                }
                (*splits).cloned_es = Zone::make::<BasicBlock>(
                    Self::zone(this),
                    BasicBlock::new(
                        /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                        Self::zone(this),
                    ),
                );
                BasicBlock::set_predecessor((*splits).cloned_es, cloned_src);
                if !(*exit_edge).original_es.is_null() {
                    // Absorb the pre-existing EDGE_SPLIT on the original side.
                    (*splits).kind = OriginalSplitKind::Existing;
                    (*splits).original_es = (*exit_edge).original_es;
                } else {
                    // The Branch's exit-side targets a single-predecessor block (split-edge
                    // form inserts no EDGE_SPLIT there). Allocate one, because the post-peel
                    // PEM is a merge that the original Branch now feeds. (A non-merge target
                    // has a single predecessor inherently; a merge target must have exactly
                    // one, else split-edge form would have inserted a EDGE_SPLIT.)
                    (*splits).kind = OriginalSplitKind::New;
                    (*splits).original_es = Zone::make::<BasicBlock>(
                        Self::zone(this),
                        BasicBlock::new(
                            /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                            Self::zone(this),
                        ),
                    );
                    BasicBlock::set_predecessor((*splits).original_es, (*exit_edge).src);
                }
            }
            i += 1;
        }
        // Initialize the single exit target. build_loop_info guarantees
        // at least one exit, every exit's target is no-phi, and all share the
        // same target.
        (*ctx).exit_target = (*ZoneVector::<ExitEdge>::index_const(&raw const (*(*ctx).loop_).exits, 0)).target;
        // Build the PEM with header-phi-mirror phis.
        let exit_edge_count = ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits) as i32;
        let pem_preds =
            Zone::allocate_array::<*mut BasicBlock>(Self::zone(this), 2i32.wrapping_mul(exit_edge_count) as usize);
        // The PEM's predecessors alternate per exit: slot 2*idx is the peeled side,
        // 2*idx+1 the original side. pem_pred_id tracks the lowest slot the exits
        // occupy in a (merge) exit target; that becomes the PEM's anchor slot.
        let mut pem_pred_id: i32 = i32::MAX;
        for idx in 0..exit_edge_count {
            let exit_edge = ZoneVector::<ExitEdge>::index_const(&raw const (*(*ctx).loop_).exits, idx as usize);
            let exit_splits = ZoneVector::<ExitEdgeSplits>::index(&raw mut (*ctx).exit_edge_splits, idx as usize)
                as *const ExitEdgeSplits;
            if matches!((*exit_splits).kind, OriginalSplitKind::None) {
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize) = *RawHashMapBasicBlockBasicBlock_2::index_2(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize) = (*exit_edge).src;
            } else {
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize) = (*exit_splits).cloned_es;
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize) = (*exit_splits).original_es;
            }
            if (*exit_edge).predecessor_id >= 0 {
                pem_pred_id = pem_pred_id.min((*exit_edge).predecessor_id);
            }
        }
        // The PEM mirrors the loop header's frame layout: its phis must line up with
        // the header phis so a downstream use redirected from a header phi to its PEM
        // phi resolves to the same owner. The values copied from the header are valid
        // at the exit too — phi'd registers are overwritten by the pem_phis below,
        // and non-phi registers are loop-invariant (same value at header and exit).
        // Liveness is copied from the header, a conservative superset of the exit's
        // (it may over-extend a few lifetimes but is never wrong).
        let mut pem_state = MergePointInterpreterFrameState::new_for_peel(
            MergePointInterpreterFrameState::unit(BasicBlock::state(MaglevLoopPeelerLoopInfo::header((*ctx).loop_))),
            BasicBlock::state(MaglevLoopPeelerLoopInfo::header((*ctx).loop_)),
            pem_preds,
            2i32.wrapping_mul(exit_edge_count),
        );
        (*ctx).pem = Zone::make::<BasicBlock>(Self::zone(this), BasicBlock::new(pem_state, Self::zone(this)));
        (*ctx).pem_pred_id = if BasicBlock::has_state((*ctx).exit_target) { pem_pred_id } else { 0 };
        if BasicBlock::has_phi(MaglevLoopPeelerLoopInfo::header((*ctx).loop_)) {
            let range = BasicBlock::phis(MaglevLoopPeelerLoopInfo::header((*ctx).loop_));
            let mut begin = <ThreadedListBase<Phi>>::begin(range);
            let end = <ThreadedListBase<Phi>>::end(range);
            while !begin.eq(end) {
                let mut phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                // The peeled-path value of a header phi is its pre-header input — exactly
                // what clone_body_subgraph seeds into value_map for the header phis.
                let pem_phi = NodeBase::make_usize_zone_move::<
                    *mut MergePointInterpreterFrameState,
                    Register,
                    NodeType,
                    Phi,
                    { NodeBase::OPCODE_OF_PHI as u16 },
                >(
                    Self::zone(this),
                    2i32.wrapping_mul(exit_edge_count) as usize,
                    &raw mut pem_state,
                    &mut Phi::owner(phi),
                    &mut Phi::type_(phi),
                );
                for idx in 0..exit_edge_count {
                    NodeBase::set_input(&raw mut (*pem_phi).base.base, 2i32.wrapping_mul(idx), Phi::forward_edge(phi));
                    NodeBase::set_input(
                        &raw mut (*pem_phi).base.base,
                        2i32.wrapping_mul(idx).wrapping_add(1),
                        phi as *mut ValueNode,
                    );
                }
                <ThreadedListBase<Phi>>::add(MergePointInterpreterFrameState::phis(pem_state), pem_phi);
                register_if_labelled((*this).graph, &raw mut (*pem_phi).base.base);
                *RawHashMapPhiPhi::index_ptr_ref(&raw mut (*ctx).header_phi_to_pem_phi.base.base, &raw mut phi) =
                    pem_phi;
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
    }

    /// Emit Jumps that wire each edge-split into the PEM, and emit the
    /// PEM's outgoing Jump to its target.
    ///
    ///  Peeled (Cloned) iteration       Original iteration
    ///     ┌──────────────┐             ┌──────────────┐
    ///     │  Cloned Src  │             │ Original Src │
    ///     └──────┬───────┘             └──────┬───────┘
    ///            │ (Branch)                   │ (Branch)
    ///            ▼                            ▼
    ///     ┌──────────────┐             ┌──────────────┐
    ///     │  Cloned ES   │             │ Original ES  │
    ///     └──────┬───────┘             └──────┬───────┘
    ///            │                            │
    ///            │ Jump (pred 2*idx)          │ Jump (pred 2*idx + 1)
    ///            └─────────────┐  ┌───────────┘
    ///                          ▼  ▼
    ///                    ┌────────────┐
    ///                    │    PEM     │
    ///                    └─────┬──────┘
    ///                          │ Jump (pred pem_pred_id)
    ///                          ▼
    ///                    ┌────────────┐
    ///                    │Exit Target │
    ///                    └────────────┘
    pub unsafe fn wire_exit_control(this: *mut Self, ctx: *mut PeelContext) {
        let build_jump = WireExitControlClosure { this_: this };
        // Wire the per-exit edge-splits into the PEM. Predecessor slots alternate:
        // the peeled side at 2*i, the original side at 2*i + 1. kNone (Jump source)
        // has no edge split here; its original Jump is retargeted to the PEM in
        // retarget_original_loop_exits.
        let mut i: usize = 0;
        while i < ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge = ZoneVector::<ExitEdge>::index_const(&raw const (*(*ctx).loop_).exits, i);
                let exit_splits =
                    ZoneVector::<ExitEdgeSplits>::index(&raw mut (*ctx).exit_edge_splits, i) as *const ExitEdgeSplits;
                if matches!((*exit_splits).kind, OriginalSplitKind::None) {
                    break 'next;
                }
                let peeled_slot: i32 = 2i32.wrapping_mul(i as i32);
                let cloned_src = *RawHashMapBasicBlockBasicBlock_2::index_2(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                // Peeled side: cloned_es -> PEM at peeled_slot.
                WireExitControlClosure::call(&raw const build_jump, (*exit_splits).cloned_es, (*ctx).pem, peeled_slot);
                BasicBlock::set_edge_split_block((*exit_splits).cloned_es, cloned_src);
                // Original side: original_es -> PEM at peeled_slot + 1. For a freshly
                // allocated split (New) emit the Jump now; for an absorbed existing
                // EDGE_SPLIT (Existing) retarget its Jump. (Mutations of the ORIGINAL
                // Branch's exit-side are deferred to retarget_original_loop_exits.)
                if matches!((*exit_splits).kind, OriginalSplitKind::New) {
                    WireExitControlClosure::call(
                        &raw const build_jump,
                        (*exit_splits).original_es,
                        (*ctx).pem,
                        peeled_slot.wrapping_add(1),
                    );
                    BasicBlock::set_edge_split_block((*exit_splits).original_es, (*exit_edge).src);
                } else {
                    let existing_jmp =
                        NodeBase::cast::<Jump>(BasicBlock::control_node((*exit_splits).original_es) as *mut NodeBase);
                    UnconditionalControlNode::set_target(&raw mut (*existing_jmp).base.base.base.base, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(
                        &raw mut (*existing_jmp).base.base.base.base,
                        peeled_slot.wrapping_add(1),
                    );
                }
            }
            i += 1;
        }
        // PEM → target Jump. predecessor_id is 0 for kEdgeSplit/kOther targets,
        // and the group's pem_pred_id for kMerge no-phi targets (after
        // compaction the PEM occupies that slot).
        WireExitControlClosure::call(
            &raw const build_jump,
            (*ctx).pem,
            (*ctx).exit_target,
            if BasicBlock::has_state((*ctx).exit_target) { (*ctx).pem_pred_id } else { 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireExitControlClosure {
    pub this_: *mut MaglevLoopPeeler,
}

impl WireExitControlClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        from: *mut BasicBlock,
        to: *mut BasicBlock,
        predecessor_id: i32,
    ) -> *mut Jump {
        let mut ref_ = Zone::make::<BasicBlockRef>(MaglevLoopPeeler::zone((*this).this_), BasicBlockRef::new());
        let jmp = NodeBase::make_usize_3::<*mut *mut BasicBlockRef, Jump, *mut *mut BasicBlockRef, 0>(
            MaglevLoopPeeler::zone((*this).this_),
            0,
            &raw mut ref_,
        );
        BasicBlockRef::bind(ref_, to);
        NodeBase::set_owner(&raw mut (*jmp).base.base.base.base.base.base, from);
        UnconditionalControlNode::set_predecessor_id(&raw mut (*jmp).base.base.base.base, predecessor_id);
        BasicBlock::set_control_node(from, &raw mut (*jmp).base.base.base.base.base);
        register_if_labelled((*(*this).this_).graph, &raw mut (*jmp).base.base.base.base.base.base);
        jmp
    }
}

impl MaglevLoopPeeler {
    /// Clone the control nodes of all body blocks in the cloned body, and
    /// apply the deferred original-source retargets so that the original
    /// exits now point to original_es / PEM.
    pub unsafe fn clone_loop_body_control(this: *mut Self, ctx: *mut PeelContext) {
        let clone_control_and_remap_inputs = MaglevLoopPeelerCloneLoopBodyControlClosure_2 { this_: this, ctx };
        let mut find_exit_target = MaglevLoopPeelerCloneLoopBodyControlClosure { ctx };
        let retarget_successors =
            MaglevLoopPeelerCloneLoopBodyControlClosure_3 { ctx, find_exit_target: &raw mut find_exit_target };
        // Emit control for each cloned body block. We do this after node-cloning
        // because the cloned body's control may reference the tail merge.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            let cloned_block =
                *RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut block);
            let control = BasicBlock::control_node(block);
            let cloned_control: *mut ControlNode;
            if block == MaglevLoopPeelerLoopInfo::backedge((*ctx).loop_) {
                // Back-edge: original is JumpLoop. Replace with a CheckpointedJump (not a
                // plain Jump) targeting the original loop header directly at predecessor
                // slot 0 (the forward pre-header slot). The header's pre-header phi
                // inputs get rewired below to consume the cloned-backedge values. It must
                // stay checkpointed: JumpLoop carries a deopt checkpoint that phi
                // untagging depends on -- MaglevPhiRepresentationSelector hoists loop-phi
                // untagging onto the forward predecessor and unconditionally casts its
                // control node to CheckpointedJump. Clone the JumpLoop's checkpoint frame
                // (remapped to the peeled values) into the new node.
                let orig = NodeBase::cast::<JumpLoop>(control as *mut NodeBase);
                let mut ref_ = Zone::make::<BasicBlockRef>(Self::zone(this), BasicBlockRef::new());
                let jump = NodeBase::make_usize_3::<
                    *mut *mut BasicBlockRef,
                    CheckpointedJump,
                    *mut *mut BasicBlockRef,
                    0,
                >(Self::zone(this), 0, &raw mut ref_);
                BasicBlockRef::bind(ref_, MaglevLoopPeelerLoopInfo::header((*ctx).loop_));
                UnconditionalControlNode::set_predecessor_id(&raw mut (*jump).base.base.base.base, 0);
                let top = clone_deopt_frame(
                    DeoptInfo::top_frame(
                        NodeBase::eager_deopt_info(&raw mut (*orig).base.base.base.base.base.base) as *mut DeoptInfo
                    ),
                    &raw const (*ctx).value_map,
                    Self::zone(this),
                );
                NodeBase::set_eager_deopt_info(
                    &raw mut (*jump).base.base.base.base.base.base,
                    Self::zone(this),
                    top,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info(
                        &raw mut (*orig).base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                );
                cloned_control = &raw mut (*jump).base.base.base.base.base;
            } else {
                cloned_control = MaglevLoopPeelerCloneLoopBodyControlClosure_2::call(
                    &raw const clone_control_and_remap_inputs,
                    control,
                );
                MaglevLoopPeelerCloneLoopBodyControlClosure_3::call(
                    &raw const retarget_successors,
                    block,
                    control,
                    cloned_control,
                );
            }
            NodeBase::set_owner(cloned_control as *mut NodeBase, cloned_block);
            BasicBlock::set_control_node(cloned_block, cloned_control);
            // The clone was allocated as a plain kOther block; restore edge-split-ness
            // now that its Jump control is set.
            if BasicBlock::is_edge_split_block(block) {
                BasicBlock::set_edge_split_block(cloned_block, BasicBlock::predecessor(cloned_block));
            }
            register_cloned_node((*this).graph, cloned_control as *mut NodeBase, control as *const NodeBase);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerCloneLoopBodyControlClosure_2 {
    pub this_: *mut MaglevLoopPeeler,
    pub ctx: *mut PeelContext,
}

impl MaglevLoopPeelerCloneLoopBodyControlClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, control: *mut ControlNode) -> *mut ControlNode {
        let clone: *mut ControlNode = match NodeBase::opcode(control as *const NodeBase) {
            Opcode::Switch => NodeBase::clone_raw_2::<Switch, 0, 1, ConditionalControlNode, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Switch>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::BranchIfSmi => NodeBase::clone_raw_2::<BranchIfSmi, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                NodeBase::cast::<BranchIfSmi>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::BranchIfRootConstant => {
                NodeBase::clone_raw_2::<BranchIfRootConstant, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfRootConstant>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfToBooleanTrue => {
                NodeBase::clone_raw_2::<BranchIfToBooleanTrue, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfToBooleanTrue>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfInt32ToBooleanTrue => {
                NodeBase::clone_raw_2::<BranchIfInt32ToBooleanTrue, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfInt32ToBooleanTrue>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfInt32BitwiseAndNonZero => {
                NodeBase::clone_raw_2::<BranchIfInt32BitwiseAndNonZero, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfInt32BitwiseAndNonZero>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfIntPtrToBooleanTrue => {
                NodeBase::clone_raw_2::<BranchIfIntPtrToBooleanTrue, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfIntPtrToBooleanTrue>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfFloat64ToBooleanTrue => {
                NodeBase::clone_raw_2::<BranchIfFloat64ToBooleanTrue, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfFloat64ToBooleanTrue>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfHoleyFloat64ToBooleanTrue => {
                NodeBase::clone_raw_2::<BranchIfHoleyFloat64ToBooleanTrue, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfHoleyFloat64ToBooleanTrue>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfFloat64IsHole => {
                NodeBase::clone_raw_2::<BranchIfFloat64IsHole, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfFloat64IsHole>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfFloat64IsUndefinedOrHole => {
                NodeBase::clone_raw_2::<BranchIfFloat64IsUndefinedOrHole, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfFloat64IsUndefinedOrHole>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfReferenceEqual => {
                NodeBase::clone_raw_2::<BranchIfReferenceEqual, 0, 2, BranchControlNode, { INPUT_COUNT_2 }>(
                    NodeBase::cast::<BranchIfReferenceEqual>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfInt32Compare => {
                NodeBase::clone_raw_2::<BranchIfInt32Compare, 0, 2, BranchControlNode, { INPUT_COUNT_2 }>(
                    NodeBase::cast::<BranchIfInt32Compare>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfUint32Compare => {
                NodeBase::clone_raw_2::<BranchIfUint32Compare, 0, 2, BranchControlNode, { INPUT_COUNT_2 }>(
                    NodeBase::cast::<BranchIfUint32Compare>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfFloat64Compare => {
                NodeBase::clone_raw_2::<BranchIfFloat64Compare, 0, 2, BranchControlNode, { INPUT_COUNT_2 }>(
                    NodeBase::cast::<BranchIfFloat64Compare>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfUndefinedOrNull => {
                NodeBase::clone_raw_2::<BranchIfUndefinedOrNull, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfUndefinedOrNull>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfUndetectable => {
                NodeBase::clone_raw_2::<BranchIfUndetectable, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfUndetectable>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfJSReceiver => {
                NodeBase::clone_raw_2::<BranchIfJSReceiver, 0, 1, BranchControlNode, { INPUT_COUNT_1 }>(
                    NodeBase::cast::<BranchIfJSReceiver>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::BranchIfTypedArrayBounds => {
                NodeBase::clone_raw_2::<BranchIfTypedArrayBounds, 0, 2, BranchControlNode, { INPUT_COUNT_2 }>(
                    NodeBase::cast::<BranchIfTypedArrayBounds>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::Jump => NodeBase::clone_raw_2::<Jump, 0, 0, UnconditionalControlNode, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Jump>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::CheckpointedJump => {
                NodeBase::clone_raw_2::<CheckpointedJump, 56, 0, UnconditionalControlNode, { INPUT_COUNT_0 }>(
                    NodeBase::cast::<CheckpointedJump>(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ) as *mut ControlNode
            }
            Opcode::JumpLoop => NodeBase::clone_raw_2::<JumpLoop, 56, 0, UnconditionalControlNode, { INPUT_COUNT_0 }>(
                NodeBase::cast::<JumpLoop>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::Abort => NodeBase::clone_raw_2::<Abort, 0, 0, TerminalControlNode, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Abort>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::Return => NodeBase::clone_raw_2::<Return, 0, 1, TerminalControlNode, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Return>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::Deopt => NodeBase::clone_raw_2::<Deopt, 56, 0, TerminalControlNode, { INPUT_COUNT_0 }>(
                NodeBase::cast::<Deopt>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            Opcode::Throw => NodeBase::clone_raw_2::<Throw, 88, 1, TerminalControlNode, { INPUT_COUNT_1 }>(
                NodeBase::cast::<Throw>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            _ => unreachable!(),
        };
        check_not_null!(clone, c"(clone) != nullptr");
        let mut i: i32 = 0;
        while i < NodeBase::input_count(clone as *const NodeBase) {
            NodeBase::set_input(
                clone as *mut NodeBase,
                i,
                remap(&raw const (*(*this).ctx).value_map, NodeBase::input(control as *mut NodeBase, i).node()),
            );
            i += 1;
        }
        remap_cloned_deopt_info(
            control as *mut NodeBase,
            clone as *mut NodeBase,
            &raw const (*(*this).ctx).value_map,
            MaglevLoopPeeler::zone((*this).this_),
        );
        remap_cloned_exception_handler_info(control as *mut NodeBase, clone as *mut NodeBase);
        clone
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClonedExit {
    pub target: *mut BasicBlock,
    pub predecessor_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerCloneLoopBodyControlClosure {
    pub ctx: *mut PeelContext,
}

impl MaglevLoopPeelerCloneLoopBodyControlClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, block: *mut BasicBlock, original_target: *mut BasicBlock) -> ClonedExit {
        for i in 0..ZoneVector::<ExitEdge>::size(&raw const (*(*(*this).ctx).loop_).exits) {
            let exit_edge = ZoneVector::<ExitEdge>::index_const(&raw const (*(*(*this).ctx).loop_).exits, i);
            if (*exit_edge).src == block {
                let immediate_orig_target: *mut BasicBlock =
                    if !(*exit_edge).original_es.is_null() { (*exit_edge).original_es } else { (*exit_edge).target };
                if immediate_orig_target == original_target {
                    let exit_splits = ZoneVector::<ExitEdgeSplits>::index(&raw mut (*(*this).ctx).exit_edge_splits, i)
                        as *const ExitEdgeSplits;
                    if !matches!((*exit_splits).kind, OriginalSplitKind::None) {
                        return ClonedExit { target: (*exit_splits).cloned_es, predecessor_id: 0 };
                    }
                    return ClonedExit { target: (*(*this).ctx).pem, predecessor_id: 2i32.wrapping_mul(i as i32) };
                }
            }
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerCloneLoopBodyControlClosure_3 {
    pub ctx: *mut PeelContext,
    pub find_exit_target: *mut MaglevLoopPeelerCloneLoopBodyControlClosure,
}

impl MaglevLoopPeelerCloneLoopBodyControlClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut block: *mut BasicBlock,
        control: *mut ControlNode,
        cloned_control: *mut ControlNode,
    ) {
        let target_for = MaglevLoopPeelerCloneLoopBodyControlClosure_4 {
            ctx: (*this).ctx,
            find_exit_target: (*this).find_exit_target,
            block: &raw mut block,
        };
        if NodeBase::is_branch_control_node(control as *const NodeBase) {
            let original_br = NodeBase::cast::<BranchControlNode>(control as *mut NodeBase);
            let cloned_br = NodeBase::cast::<BranchControlNode>(cloned_control as *mut NodeBase);
            BranchControlNode::set_if_true(
                cloned_br,
                MaglevLoopPeelerCloneLoopBodyControlClosure_4::call(
                    &raw const target_for,
                    BranchControlNode::if_true(original_br),
                ),
            );
            BranchControlNode::set_if_false(
                cloned_br,
                MaglevLoopPeelerCloneLoopBodyControlClosure_4::call(
                    &raw const target_for,
                    BranchControlNode::if_false(original_br),
                ),
            );
        } else if NodeBase::is_unconditional_control_node(control as *const NodeBase) {
            let uc = NodeBase::cast::<UnconditionalControlNode>(control as *mut NodeBase);
            let clone_uc = NodeBase::cast::<UnconditionalControlNode>(cloned_control as *mut NodeBase);
            let it = RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::find::<
                *mut BasicBlock,
                map_slot_type<*mut BasicBlock, *mut BasicBlock>,
                FlatHashMapPolicyBase,
            >(
                &raw mut (*(*this).ctx).block_map.base.base.base, &UnconditionalControlNode::target(uc)
            );
            if ne_4::<
                FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
                HashEqHash<*mut BasicBlock>,
                HashEqEq<*mut BasicBlock>,
                pair<*mut BasicBlock, *mut BasicBlock>,
                map_slot_type<*mut BasicBlock, *mut BasicBlock>,
            >(
                &raw const it,
                &RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::end::<
                    map_slot_type<*mut BasicBlock, *mut BasicBlock>,
                >(&raw mut (*(*this).ctx).block_map.base.base.base),
            ) {
                UnconditionalControlNode::set_target(
                    clone_uc,
                    (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyBasicBlock_2::arrow(&raw const it)).second,
                );
            } else {
                // Exit edge: target the PEM/edge-split at this exit's slot, not slot 0.
                let cloned_exit = MaglevLoopPeelerCloneLoopBodyControlClosure::call(
                    (*this).find_exit_target,
                    block,
                    UnconditionalControlNode::target(uc),
                );
                UnconditionalControlNode::set_target(clone_uc, cloned_exit.target);
                UnconditionalControlNode::set_predecessor_id(clone_uc, cloned_exit.predecessor_id);
            }
        } else if NodeBase::is_terminal_control_node(control as *const NodeBase) {
            // Terminal control nodes have no successors, nothing to retarget.
        } else {
            unreachable!();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerCloneLoopBodyControlClosure_4 {
    pub ctx: *mut PeelContext,
    pub find_exit_target: *mut MaglevLoopPeelerCloneLoopBodyControlClosure,
    pub block: *mut *mut BasicBlock,
}

impl MaglevLoopPeelerCloneLoopBodyControlClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, original_target: *mut BasicBlock) -> *mut BasicBlock {
        let it = RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::find::<
            *mut BasicBlock,
            map_slot_type<*mut BasicBlock, *mut BasicBlock>,
            FlatHashMapPolicyBase,
        >(&raw mut (*(*this).ctx).block_map.base.base.base, &raw const original_target);
        if ne_4::<
            FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
            HashEqHash<*mut BasicBlock>,
            HashEqEq<*mut BasicBlock>,
            pair<*mut BasicBlock, *mut BasicBlock>,
            map_slot_type<*mut BasicBlock, *mut BasicBlock>,
        >(
            &raw const it,
            &RawHashSetBasicBlockPtrPairZoneAllocatorBasicBlock_2::end::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                &raw mut (*(*this).ctx).block_map.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyBasicBlock_2::arrow(&raw const it)).second;
        }
        MaglevLoopPeelerCloneLoopBodyControlClosure::call((*this).find_exit_target, *(*this).block, original_target)
            .target
    }
}

impl MaglevLoopPeeler {
    /// Apply deferred mutations to the original loop's exit control nodes (original
    /// Jumps and Branches) now that all cloned body blocks and their control nodes
    /// have been fully emitted. We must defer these mutations until this point so
    /// that clone_loop_body_control reads the original control flow topology instead
    /// of the mutated exit topology.
    ///
    /// Before retargeting:
    ///   Branch case:                 Jump case:
    ///     [Src] ──► [Target]           [Src] ──► [Target] (Jump)
    ///
    /// After retargeting:
    ///   Branch case (with fresh ES):  Jump case (retarget to PEM):
    ///     [Src] ──► [Original ES]      [Src] ──► [PEM] (Jump)
    pub unsafe fn retarget_original_loop_exits(this: *mut Self, ctx: *mut PeelContext) {
        let mut i: usize = 0;
        while i < ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            let exit_edge = ZoneVector::<ExitEdge>::index_const(&raw const (*(*ctx).loop_).exits, i);
            let edge_splits =
                ZoneVector::<ExitEdgeSplits>::index(&raw mut (*ctx).exit_edge_splits, i) as *const ExitEdgeSplits;
            match (*edge_splits).kind {
                OriginalSplitKind::New => {
                    // Freshly allocated original_es: retarget the Branch's exit-side to it.
                    retarget_control_successors(
                        BasicBlock::control_node((*exit_edge).src),
                        (*exit_edge).target,
                        (*edge_splits).original_es,
                    );
                }
                OriginalSplitKind::None => {
                    // Jump source: retarget the original Jump from exit_edge.target (or
                    // exit_edge.original_es) to the PEM at its original-side slot
                    // (2*i + 1).
                    let uc = NodeBase::cast::<UnconditionalControlNode>(
                        BasicBlock::control_node((*exit_edge).src) as *mut NodeBase
                    );
                    UnconditionalControlNode::set_target(uc, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(uc, 2i32.wrapping_mul(i as i32).wrapping_add(1));
                    if !(*exit_edge).original_es.is_null() {
                        // A pre-existing EDGE_SPLIT left over from a folded Branch is now
                        // bypassed on both the peeled and original paths.
                        BasicBlock::set_predecessor((*exit_edge).original_es, std::ptr::null_mut::<BasicBlock>());
                        Graph::set_may_have_unreachable_blocks((*this).graph, true);
                    }
                }
                OriginalSplitKind::Existing => {
                    // The absorbed EDGE_SPLIT's Jump was already retargeted to the PEM in
                    // wire_exit_control; the original Branch's exit-side still points at the
                    // EDGE_SPLIT, which is correct. Nothing to do.
                }
            }
            i += 1;
        }
    }

    /// Rewire connections from the original loop to the new peeled loop structure:
    /// 1. Connect the cloned backedge block to predecessor slot 0 of the original
    /// loop header.
    /// 2. Funnel all exiting edges to the Peeled Exit Merge (PEM) block at the exit
    /// target.
    /// 3. Retarget the pre-header block's control flow to the cloned loop header.
    ///
    /// Before rewiring:
    ///      ┌─────────────┐
    ///      │  Preheader  │────────┐
    ///      └─────────────┘        │
    ///                             ▼
    ///                      ┌─────────────┐
    ///                      │   Header    │
    ///                      └─────────────┘
    ///
    /// After rewiring:
    ///      ┌─────────────┐
    ///      │  Preheader  │
    ///      └──────┬──────┘
    ///             │
    ///             ▼
    ///      ┌─────────────┐
    ///      │Cloned Header│
    ///      └─────────────┘
    ///            ...
    ///      ┌─────────────┐
    ///      │ Cloned Back │────────┐
    ///      └─────────────┘        │
    ///                             ▼ (slot 0)
    ///                      ┌─────────────┐
    ///                      │   Header    │
    ///                      └─────────────┘
    pub unsafe fn rewire_loop_connections(this: *mut Self, ctx: *mut PeelContext) {
        let clone_back = *RawHashMapBasicBlockBasicBlock_2::index(
            &raw mut (*ctx).block_map.base.base,
            &mut MaglevLoopPeelerLoopInfo::backedge((*ctx).loop_),
        );
        MergePointInterpreterFrameState::set_predecessor_at(
            BasicBlock::state(MaglevLoopPeelerLoopInfo::header((*ctx).loop_)),
            0,
            clone_back,
        );
        // Update the no-phi target (at most one target block):
        //   - kEdgeSplit/kOther (no merge state): set_predecessor(PEM).
        //   - kMerge: We replace the multiple original loop-exit predecessors
        //     with the single funneling PEM block. To avoid index shifting issues
        //     when calling `remove_predecessor_at`, we sort the slots in descending
        //     order and anchor the PEM at the lowest predecessor ID (pem_pred_id).
        if !BasicBlock::has_state((*ctx).exit_target) {
            BasicBlock::set_predecessor((*ctx).exit_target, (*ctx).pem);
        } else {
            let mut exit_slots = ZoneVector::<i32>::new(Self::zone(this));
            ZoneVector::<i32>::reserve(
                &raw mut exit_slots,
                ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits),
            );
            TRANSFORM.call(
                &raw const (*(*ctx).loop_).exits,
                back_inserter::<ZoneVector<i32>>(&raw mut exit_slots),
                RewireLoopConnectionsClosure { _empty: 0 },
                identity { _empty: 0 },
            );
            SORT.call::<i32, greater<i32>, identity>(
                &raw mut exit_slots,
                rt::zeroed!(greater<i32>),
                identity { _empty: 0 },
            );
            MergePointInterpreterFrameState::set_predecessor_at(
                BasicBlock::state((*ctx).exit_target),
                (*ctx).pem_pred_id,
                (*ctx).pem,
            );
            for pred_id in
                rt::values(ZoneVector::<i32>::begin(&raw mut exit_slots), ZoneVector::<i32>::end(&raw mut exit_slots))
            {
                if pred_id != (*ctx).pem_pred_id {
                    MergePointInterpreterFrameState::remove_predecessor_at(
                        BasicBlock::state((*ctx).exit_target),
                        pred_id,
                    );
                }
            }
        }
        // Retarget the pre-header's control flow to the cloned loop header block.
        retarget_control_successors(
            BasicBlock::control_node((*(*ctx).loop_).preheader),
            MaglevLoopPeelerLoopInfo::header((*ctx).loop_),
            *RawHashMapBasicBlockBasicBlock_2::index(
                &raw mut (*ctx).block_map.base.base,
                &mut MaglevLoopPeelerLoopInfo::header((*ctx).loop_),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireLoopConnectionsClosure {
    pub _empty: u8,
}

impl RewireLoopConnectionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: *const ExitEdge) -> i32 { (*e).predecessor_id }
}

impl container_utils::Call<*const ExitEdge, i32, ExitEdge, 0, 0, 0> for RewireLoopConnectionsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, e: *const ExitEdge) -> i32 { RewireLoopConnectionsClosure::call(this, e) }
}

impl MaglevLoopPeeler {
    /// Swaps downstream references to the original loop header phis with the
    /// corresponding Peeled Exit Merge (PEM) phis. We skip the original loop
    /// body blocks because they must continue to reference local values. (Cloned
    /// body blocks and the PEM are not yet spliced into the graph, so they are
    /// naturally skipped).
    ///
    /// Before rewiring:
    ///
    ///      [Preheader]           [Backedge]
    ///           │                    │
    ///           ▼                    ▼
    ///     ┌────────────────────────────────┐
    ///     │ Loop Header                    │
    ///     │  old_phi = Phi(pre_val, back) ◄┼─── Used inside loop body and
    ///     └────────────────────────────────┘    downstream.
    ///
    /// After rewiring:
    ///
    ///     ┌────────────────────────────────┐
    ///     │ Loop Header                    │
    ///     │  loop_phi = Phi(cloned, back) ◄┼─── Used only inside loop body
    ///     └────────────────────────────────┘
    ///
    ///     ┌────────────────────────────────────┐
    ///     │ PEM Block                          │
    ///     │  pem_phi = Phi(pre_val, loop_phi) ◄┼─ Merges peeled and loop values
    ///     │  old_phi = Identity(pem_phi)      ◄┼─── Satisfies all downstream
    ///     └────────────────────────────────────┘    uses of old_phi.
    ///
    /// TODO(victorgomes): Investigate whether we might want to change Maglev (or
    /// loop peeling) to use LCSSA, which would avoid downstream uses of loop phis
    /// and body values and eliminate this in-place Identity/KNA rewiring.
    pub unsafe fn rewire_downstream_phi_refs(this: *mut Self, ctx: *mut PeelContext) {
        if RawHashSetPhiPtrPairZoneAllocatorPhi::empty(&raw const (*ctx).header_phi_to_pem_phi.base.base.base) {
            return;
        }
        let mut rewires = ZoneVector::<PhiRewire>::new(Self::zone(this));
        ZoneVector::<PhiRewire>::reserve(
            &raw mut rewires,
            RawHashSetPhiPtrPairZoneAllocatorPhi::size(&raw const (*ctx).header_phi_to_pem_phi.base.base.base),
        );
        rt::object!(replacements = ZoneAbslFlatHashMapPhiPtr::construct(Self::zone(this), 0));
        // After peeling, the loop header's only predecessors are the peeled back-edge
        // (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
        // two inputs after peeling.
        // Create a new loop phi for each header phi and collect the rewires.
        let mut begin = RawHashSetPhiPtrPairZoneAllocatorPhi::begin::<map_slot_type<*mut Phi, *mut Phi>>(
            &raw mut (*ctx).header_phi_to_pem_phi.base.base.base,
        );
        let end = RawHashSetPhiPtrPairZoneAllocatorPhi::end::<map_slot_type<*mut Phi, *mut Phi>>(
            &raw mut (*ctx).header_phi_to_pem_phi.base.base.base,
        );
        while ne_4::<
            FlatHashMapPolicy<*mut Phi, *mut Phi>,
            HashEqHash<*mut Phi>,
            HashEqEq<*mut Phi>,
            pair<*mut Phi, *mut Phi>,
            map_slot_type<*mut Phi, *mut Phi>,
        >(&raw const begin, &raw const end)
        {
            let parts = RawHashSetIteratorPhiPtrFlatHashMapPolicyPhi::deref(&raw const begin);
            let old_phi = &raw const (*parts).first;
            let pem_phi = &raw mut (*parts).second;
            let loop_phi = NodeBase::make_usize_zone_move::<
                *mut MergePointInterpreterFrameState,
                Register,
                NodeType,
                Phi,
                { NodeBase::OPCODE_OF_PHI as u16 },
            >(
                Self::zone(this),
                PHI_INPUT_COUNT as usize,
                &mut Phi::merge_state_mut(*old_phi),
                &mut Phi::owner(*old_phi),
                &mut Phi::type_(*old_phi),
            );
            // Slot 0 takes the peeled clone of the back-edge value (via value_map);
            // slot 1 the original back-edge value. If the back-edge value is itself a
            // header phi (a recursive loop phi), slot 1 still points at the old phi
            // here; it is rewired to the matching loop phi in the cross-reference pass
            // below, once every old->loop phi mapping has been recorded.
            NodeBase::set_input(
                &raw mut (*loop_phi).base.base,
                0,
                remap(&raw const (*ctx).value_map, Phi::backedge(*old_phi)),
            );
            NodeBase::set_input(&raw mut (*loop_phi).base.base, Phi::backedge_index(loop_phi), Phi::backedge(*old_phi));
            register_if_labelled((*this).graph, &raw mut (*loop_phi).base.base);
            *RawHashMapPhiPhi::index_2(&raw mut (*replacements).base.base, old_phi) = loop_phi;
            ZoneVector::<PhiRewire>::push_back_move(
                &raw mut rewires,
                &mut PhiRewire { old_phi: *old_phi, pem_phi: *pem_phi, loop_phi },
            );
            RawHashSetIteratorPhiPtrFlatHashMapPolicyPhi::inc(&raw mut begin);
        }
        // Fix loop-phi cross-references (including self-references) now that the
        // combined map is complete.
        for r in
            rt::each(ZoneVector::<PhiRewire>::begin(&raw mut rewires), ZoneVector::<PhiRewire>::end(&raw mut rewires))
        {
            rewire_node_inputs(&raw mut (*(*r).loop_phi).base.base, replacements);
        }
        // Rewrite references to the old header phis in the loop's saved backedge KNA
        // before the old phis are overwritten with identities to the PEM phis.
        KnownNodeAspects::remap_loop_header_phis(
            LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::as_loop_header(BasicBlock::state(MaglevLoopPeelerLoopInfo::header(
                    (*ctx).loop_,
                ))),
            ),
            replacements,
        );
        // Rewrite all references inside the loop body blocks from the old header
        // phis to their loop phis in a single walk. Body blocks are never dead:
        // clone_body_subgraph and clone_loop_body_control already clone every body block
        // unconditionally, so a dead one would have broken earlier.
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            BasicBlock::for_each_node_and_control::<MaglevLoopPeelerRewireDownstreamPhiRefsClosure>(
                block,
                &mut MaglevLoopPeelerRewireDownstreamPhiRefsClosure { replacements },
            );
        }
        // Downstream deopt frames reference the old header phi (soon an Identity to
        // the PEM phi). Later passes can't move deopt-frame uses off an Identity, so
        // point them straight at the PEM phi to keep it live.
        let range = Graph::blocks((*this).graph);
        for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            if BasicBlock::is_dead(block)
                || RawHashSetBasicBlockPtrZoneAllocator::contains::<
                    *mut BasicBlock,
                    *mut BasicBlock,
                    FlatHashSetPolicy<*mut BasicBlock>,
                >(&raw const (*(*ctx).loop_).body_set.base.base, &raw const block)
            {
                continue;
            }
            BasicBlock::for_each_node_and_control::<MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2>(
                block,
                &mut MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2 { ctx },
            );
        }
        // Every header phi is being replaced, so drop them all at once rather than
        // removing each one individually (which would be O(n^2)).
        <ThreadedListBase<Phi>>::clear(MergePointInterpreterFrameState::phis(BasicBlock::state(
            MaglevLoopPeelerLoopInfo::header((*ctx).loop_),
        )));
        // Finalize each rewire: redirect the PEM phi, turn the old header phi into
        // an Identity to the PEM phi, move it into the PEM block, and install the new
        // loop phi on the header.
        for r in
            rt::each(ZoneVector::<PhiRewire>::begin(&raw mut rewires), ZoneVector::<PhiRewire>::end(&raw mut rewires))
        {
            // Rewrite the PEM phi's inputs to point to loop_phi instead of old_phi.
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*(*r).pem_phi).base.base) {
                if NodeBase::input(&raw mut (*(*r).pem_phi).base.base, i).node() == (*r).old_phi as *mut ValueNode {
                    NodeBase::change_input(&raw mut (*(*r).pem_phi).base.base, i, (*r).loop_phi as *mut ValueNode);
                }
                i += 1;
            }
            // Overwrite old_phi with an Identity node pointing to pem_phi. The PEM has
            // no nodes yet, so append at the back (cheaper than inserting at the
            // front).
            NodeBase::overwrite_with_identity_to(&raw mut (*(*r).old_phi).base.base, (*r).pem_phi as *mut ValueNode);
            NodeBase::set_owner(&raw mut (*(*r).old_phi).base.base, (*ctx).pem);
            ZoneVector::<*mut Node>::push_back_move(BasicBlock::nodes((*ctx).pem), &mut ((*r).old_phi as *mut Node));
            // Add loop_phi to the loop header phis list.
            BasicBlock::add_phi(MaglevLoopPeelerLoopInfo::header((*ctx).loop_), (*r).loop_phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiRewire {
    pub old_phi: *mut Phi,
    pub pem_phi: *mut Phi,
    pub loop_phi: *mut Phi,
}

/// After peeling, the loop header's only predecessors are the peeled back-edge
/// (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
/// two inputs after peeling.
pub const PHI_INPUT_COUNT: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerRewireDownstreamPhiRefsClosure {
    pub replacements: *mut ZoneAbslFlatHashMapPhiPtr,
}

impl MaglevLoopPeelerRewireDownstreamPhiRefsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        rewire_node_inputs(n, (*this).replacements);
        if NodeBase::properties(n).has_eager_deopt_info() {
            rewire_deopt_frame_phi_refs::<EagerDeoptInfo>(NodeBase::eager_deopt_info(n), (*this).replacements);
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            rewire_deopt_frame_phi_refs::<LazyDeoptInfo>(NodeBase::lazy_deopt_info(n), (*this).replacements);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2 {
    pub ctx: *mut PeelContext,
}

impl MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        if NodeBase::properties(n).has_eager_deopt_info() {
            rewire_deopt_frame_phi_refs::<EagerDeoptInfo>(
                NodeBase::eager_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            rewire_deopt_frame_phi_refs::<LazyDeoptInfo>(
                NodeBase::lazy_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
    }
}

impl maglev_graph::Call for MaglevLoopPeelerRewireDownstreamPhiRefsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut NodeBase) {
        MaglevLoopPeelerRewireDownstreamPhiRefsClosure::call(this, n)
    }
}

impl maglev_graph::Call for MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut NodeBase) {
        MaglevLoopPeelerRewireDownstreamPhiRefsClosure_2::call(this, n)
    }
}

impl MaglevLoopPeeler {
    /// Before peeling, any path exiting an inner loop had to enter its body first.
    /// After peeling, the cloned first iteration can exit straight to the PEM
    /// without entering the remaining loop body, so non-header values defined in
    /// that body no longer dominate code after the loop. Remove them from other
    /// loops' saved backedge KNAs.
    pub unsafe fn remove_peeled_body_values_from_backedge_knas(this: *mut Self) {
        if RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::empty(
            &raw const (*this).peeled_body_values.base.base.base,
        ) || ZoneVector::<*mut BasicBlock>::size(&raw const (*this).loop_headers) <= 1
        {
            return;
        }
        // TODO(victorgomes): Only loops whose backedge is dominated by a peeled
        // loop's header can reference that loop's body values in their backedge KNA.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).loop_headers),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).loop_headers),
        ) {
            if BasicBlock::is_dead(block) || !BasicBlock::is_loop(block) {
                continue;
            }
            KnownNodeAspects::remove_backedge_nodes_if(
                LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                    MergePointInterpreterFrameState::as_loop_header(BasicBlock::state(block)),
                ),
                FunctionRef_2::new::<RemovePeeledBodyValuesFromBackedgeKNAsClosure>(
                    &RemovePeeledBodyValuesFromBackedgeKNAsClosure { this_: this, block: &raw mut block },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemovePeeledBodyValuesFromBackedgeKNAsClosure {
    pub this_: *mut MaglevLoopPeeler,
    pub block: *mut *mut BasicBlock,
}

impl RemovePeeledBodyValuesFromBackedgeKNAsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        let it = RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::find::<
            *mut ValueNode,
            map_slot_type<*mut ValueNode, *mut BasicBlock>,
            FlatHashMapPolicyBase,
        >(&raw mut (*(*this).this_).peeled_body_values.base.base.base, &raw const node);
        ne_4::<
            FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
            HashEqHash<*mut ValueNode>,
            HashEqEq<*mut ValueNode>,
            pair<*mut ValueNode, *mut BasicBlock>,
            map_slot_type<*mut ValueNode, *mut BasicBlock>,
        >(
            &raw const it,
            &RawHashSetValueNodePtrPairZoneAllocatorBasicBlock::end::<map_slot_type<*mut ValueNode, *mut BasicBlock>>(
                &raw mut (*(*this).this_).peeled_body_values.base.base.base,
            ),
        ) && (*RawHashSetIteratorValueNodePtrFlatHashMapPolicyBasicBlock::arrow(&raw const it)).second != *(*this).block
    }
}

impl
    maglev_graph_builder::Call<
        *const RemovePeeledBodyValuesFromBackedgeKNAsClosure,
        *mut ValueNode,
        bool,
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
    > for RemovePeeledBodyValuesFromBackedgeKNAsClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        RemovePeeledBodyValuesFromBackedgeKNAsClosure::call(this, node)
    }
}

impl MaglevLoopPeeler {
    /// Splice cloned body / edge-splits / PEM into graph->blocks().
    /// Cloned body and cloned_es blocks go immediately before the original
    /// loop header. Freshly-allocated original_es and the PEM go before the
    /// exit's target.
    pub unsafe fn splice_peeled_blocks(this: *mut Self, ctx: *mut PeelContext) {
        let mut new_blocks_before_header = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        ZoneVector::<*mut BasicBlock>::reserve(
            &raw mut new_blocks_before_header,
            ZoneVector::<*mut BasicBlock>::size(&raw const (*(*ctx).loop_).body)
                .wrapping_add(ZoneVector::<ExitEdge>::size(&raw const (*(*ctx).loop_).exits)),
        );
        // Cloned body for peeled iteration.
        for mut b in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            ZoneVector::<*mut BasicBlock>::push_back(
                &raw mut new_blocks_before_header,
                RawHashMapBasicBlockBasicBlock_2::index_ptr_ref(&raw mut (*ctx).block_map.base.base, &raw mut b),
            );
        }
        // Cloned exit edge split blocks.
        for w in rt::each(
            ZoneVector::<ExitEdgeSplits>::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector::<ExitEdgeSplits>::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if !(*w).cloned_es.is_null() {
                ZoneVector::<*mut BasicBlock>::push_back(&raw mut new_blocks_before_header, &raw const (*w).cloned_es);
            }
        }
        // Freshly-allocated original_es blocks (New) aren't in the graph yet; splice
        // them before ctx.exit_target. (Existing absorbed splits are already in the
        // graph; kNone has no original_es.)
        let mut new_blocks_before_exit_target = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        for w in rt::each(
            ZoneVector::<ExitEdgeSplits>::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector::<ExitEdgeSplits>::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if matches!((*w).kind, OriginalSplitKind::New) {
                ZoneVector::<*mut BasicBlock>::push_back(
                    &raw mut new_blocks_before_exit_target,
                    &raw const (*w).original_es,
                );
            }
        }
        // ... and PEM.
        ZoneVector::<*mut BasicBlock>::push_back(&raw mut new_blocks_before_exit_target, &raw const (*ctx).pem);
        let blocks = Graph::blocks((*this).graph);
        let header_it = find_ptr::<*mut *mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &MaglevLoopPeelerLoopInfo::header((*ctx).loop_),
        );
        let _cmp = cmp_ne_impl_ptr_2::<*mut BasicBlock>(header_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, v8_fatal, c"header_it != blocks.end()");
        let header_idx =
            distance::<*mut *mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), header_it) as usize;
        let preheader_it = find_ptr::<*mut *mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &raw const (*(*ctx).loop_).preheader,
        );
        let _cmp = cmp_ne_impl_ptr_2::<*mut BasicBlock>(preheader_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, v8_fatal, c"preheader_it != blocks.end()");
        let preheader_idx =
            distance::<*mut *mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), preheader_it) as usize;
        Graph::add_blocks_at((*this).graph, &raw mut new_blocks_before_header, preheader_idx);
        // Find the exit target in the updated blocks vector. The search can start
        // after the newly inserted blocks.
        let exit_target_it = find_ptr::<*mut *mut BasicBlock, *const *mut BasicBlock, *mut BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks)
                .add(header_idx)
                .add(ZoneVector::<*mut BasicBlock>::size(&raw const new_blocks_before_header)),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &raw const (*ctx).exit_target,
        );
        let _cmp = cmp_ne_impl_ptr_2::<*mut BasicBlock>(exit_target_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, v8_fatal, c"exit_target_it != blocks.end()");
        let exit_target_idx =
            distance::<*mut *mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), exit_target_it) as usize;
        Graph::add_blocks_at((*this).graph, &raw mut new_blocks_before_exit_target, exit_target_idx.wrapping_sub(1));
    }

    pub unsafe fn run(this: *mut Self) -> bool {
        let mut mutated = false;
        Self::resolve_loop_header(this);
        while !ZoneVector::<MaglevLoopPeelInfo>::empty(Graph::peelable_loops((*this).graph)) {
            let info = *ZoneVector::<MaglevLoopPeelInfo>::back(Graph::peelable_loops((*this).graph));
            ZoneVector::<MaglevLoopPeelInfo>::pop_back(Graph::peelable_loops((*this).graph));
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<7>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<18>(
                                    TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                    rt::literal(b"candidate offset=\0"),
                                ),
                                info.loop_header_offset,
                            ),
                            rt::literal(b" size=\0"),
                        ),
                        info.bytecode_size,
                    );
                }
            }
            if info.header.is_null() || BasicBlock::is_dead(info.header) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_loop_peeling
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<56>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_4::<TraceColor>(
                                        TraceLogger::shl_i8::<16>(t.live(), rt::literal(b"[loop-peeling] \0")),
                                        TraceColor::DarkRed,
                                    ),
                                    rt::literal(b"@\0"),
                                ),
                                info.loop_header_offset,
                            ),
                            rt::literal(b": skip (no matching loop header in post-inlining graph)\0"),
                        );
                    }
                }
                continue;
            }
            rt::object!(optional_2<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>, loop_ = Self::build_loop_info(this, info.header));
            if !optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::to_bool_2(loop_) {
                continue;
            }
            if !Self::is_cloneable(
                this,
                optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::deref_mut_2(loop_),
            ) {
                continue;
            }
            Self::peel_loop(this, optional_2::<MaglevLoopPeelerLoopInfo, OptionalMoveBaseLoopInfo>::deref_mut_2(loop_));
            mutated = true;
        }
        if mutated {
            Self::remove_peeled_body_values_from_backedge_knas(this);
        }
        mutated
    }
}
