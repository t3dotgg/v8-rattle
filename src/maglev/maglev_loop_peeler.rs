// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-loop-peeler.cc, src/maglev/maglev-loop-peeler.h

use crate::include::v8_maybe::New;
use crate::lib::algorithm::{SORT, TRANSFORM, find, find_if};
use crate::lib::functional::{greater, identity};
use crate::lib::iterator::{back_inserter, distance};
use crate::lib::optional::{NULLOPT, OptionalLoopInfo};
use crate::src::base::logging::{check_ne, check_not_null, fatal, unreachable};
use crate::src::base::vector::Vector;
use crate::src::compiler::heap_refs::OptionalJSFunctionRef;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::{Graph, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_interpreter_frame_state::{CompactInterpreterFrameState, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BasicBlockRef,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BranchControlNode, BranchIfFloat64Compare,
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
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EagerDeoptInfo,
    EnsureWritableFastElements, ExceptionHandlerInfo, ExtendPropertiesBackingStore, FastCreateClosure, Float64Abs,
    Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate,
    Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate,
    Float64Round, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract,
    Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, ForInNext,
    ForInPrepare, FrameType, FulfillPromise, FunctionEntryStackCheck, GapMove, GeneratorRestoreRegister,
    GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor,
    GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual,
    GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate,
    GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, LazyDeoptInfo,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NumberToString, ObjectIsArray, Opcode, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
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
    TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf,
    TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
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
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, Tracer};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, ZoneAbslFlatHashMapBasicBlockBasicBlock, ZoneAbslFlatHashMapBasicBlockValueNode, ZoneAbslFlatHashMapPhi,
    ZoneAbslFlatHashMapValueNodeValueNode, ZoneAbslFlatHashSetBasicBlock, ZoneAbslFlatHashSetValueNode, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetBasicBlockBasicBlockFlatHashSetPolicy, RawHashSetBasicBlockValueNode,
    RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqPhi,
    RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode, RawHashSetPhiFlatHashMapPolicy,
    RawHashSetValueNodeValueNodeFlatHashMapPolicy, RawHashSetValueNodeValueNodeFlatHashSetPolicy, eq_const_iterator,
    ne, ne_const_iterator,
};
use rt::{Place as _, Ptr, Text as _};

/// Performs non-eager loop peeling on a fully built Maglev graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler {
    pub graph: Ptr<Graph>,
    pub tracer: Tracer,
    pub loop_headers: ZoneVector<Ptr<BasicBlock>>,
    pub peeled_body_values: ZoneAbslFlatHashMapBasicBlockValueNode,
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn destroy(&self) { self.peeled_body_values.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitEdge {
    /// Exiting block inside the loop.
    pub src: Ptr<BasicBlock>,
    /// Downstream block outside the loop.
    pub target: Ptr<BasicBlock>,
    /// -1 if single predecessor.
    pub predecessor_id: i32,
    /// Original edge split if any.
    pub original_es: Ptr<BasicBlock>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeelerLoopInfo {
    /// Header's forward predecessor.
    pub preheader: Ptr<BasicBlock>,
    pub body: ZoneVector<Ptr<BasicBlock>>,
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().preheader = Ptr::null();
        self.m().body = ZoneVector::<Ptr<BasicBlock>>::new(zone);
        self.body_set.construct(zone, 0);
        self.body_values.construct(zone, 0);
        self.m().exits = ZoneVector::<ExitEdge>::new(zone);
    }

    #[inline]
    pub unsafe fn header(&self) -> Ptr<BasicBlock> { *self.body.front() }

    #[inline]
    pub unsafe fn backedge(&self) -> Ptr<BasicBlock> { *self.body.back() }
}

impl rt::Destroy for MaglevLoopPeelerLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeelerLoopInfo) { MaglevLoopPeelerLoopInfo::destroy(&*this) }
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
    pub cloned_es: Ptr<BasicBlock>,
    /// Original Edge Split Block (if any).
    pub original_es: Ptr<BasicBlock>,
    pub kind: OriginalSplitKind,
}

/// Shared state threaded through the per-phase helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeelContext {
    pub loop_: Ptr<MaglevLoopPeelerLoopInfo>,
    pub block_map: ZoneAbslFlatHashMapBasicBlockBasicBlock,
    pub value_map: ZoneAbslFlatHashMapValueNodeValueNode,
    pub exit_edge_splits: ZoneVector<ExitEdgeSplits>,
    /// Flattened Peel-Exit-Merge (PEM) state.
    pub pem: Ptr<BasicBlock>,
    pub exit_target: Ptr<BasicBlock>,
    pub header_phi_to_pem_phi: ZoneAbslFlatHashMapPhi,
    /// Predecessor slot the PEM occupies in the (merge) exit target's state:
    /// the lowest of the original exit edges' predecessor ids. After
    /// rewire_loop_connections anchors the PEM there and removes the other exit
    /// slots, this is the slot the PEM->target Jump uses. 0 for non-merge
    /// targets.
    pub pem_pred_id: i32,
}

impl PeelContext {
    #[inline]
    pub unsafe fn construct(&self, loop_: Ptr<MaglevLoopPeelerLoopInfo>, zone: Ptr<Zone>) {
        self.m().loop_ = loop_;
        self.block_map.construct_basic_block(zone, 0);
        self.value_map.construct(zone, 0);
        self.m().exit_edge_splits = ZoneVector::<ExitEdgeSplits>::with_size(loop_.exits.size(), zone);
        self.m().pem = Ptr::null();
        self.m().exit_target = Ptr::null();
        self.header_phi_to_pem_phi.construct(zone, 0);
        self.m().pem_pred_id = 0;
    }
}

impl rt::Destroy for PeelContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut PeelContext) { PeelContext::destroy(&*this) }
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.m().tracer = Tracer::new(graph.compilation_info());
        self.m().loop_headers = ZoneVector::<Ptr<BasicBlock>>::new(graph.zone());
        self.peeled_body_values.construct(graph.zone(), 0);
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }
}

impl ExitEdge {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { src: Ptr::null(), target: Ptr::null(), predecessor_id: -1, original_es: Ptr::null() }
    }
}

impl MaglevLoopPeelerLoopInfo {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().preheader = other.preheader;
        self.body.construct_move(other.body.p());
        self.m().body_set = ZoneAbslFlatHashSetBasicBlock::new_move(other.body_set.p());
        self.m().body_values = ZoneAbslFlatHashSetValueNode::new_move(other.body_values.p());
        self.exits.construct_move(other.exits.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.body_values.destroy();
        self.body_set.destroy();
    }
}

impl ExitEdgeSplits {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { cloned_es: Ptr::null(), original_es: Ptr::null(), kind: OriginalSplitKind::None }
    }
}

impl PeelContext {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.header_phi_to_pem_phi.destroy();
        self.value_map.destroy();
        self.block_map.destroy_basic_block();
    }
}

impl rt::Destroy for MaglevLoopPeeler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler) { MaglevLoopPeeler::destroy(&*this) }
}

rt::forward!(ExitEdgeSplits as New: new() -> Self = Self::new);

macro_rules! trace_peel_skip {
    ($this:expr, $a:expr, $a_2:expr, $a_3:expr) => {
        if $this.tracer.info().flags().trace_loop_peeling && $this.tracer.is_enabled() {
            rt::object!(
                crate::src::maglev::maglev_tracer::TraceLogger,
                t = crate::src::maglev::maglev_tracer::TraceLogger::construct($this.tracer)
            );
            t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                .shl_2(crate::src::maglev::maglev_tracer::TraceColor::DarkRed)
                .shl_i8::<2>($a)
                .shl($a_2)
                .shl_i8::<23>($a_3);
        }
    };
}
pub(crate) use trace_peel_skip;

pub unsafe fn remap(vmap: Ptr<ZoneAbslFlatHashMapValueNodeValueNode>, v: Ptr<ValueNode>) -> Ptr<ValueNode> {
    if v.is_null() {
        return Ptr::null();
    }
    let it = RawHashSetValueNodeValueNodeFlatHashMapPolicy::find::<
        Ptr<ValueNode>,
        map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>,
    >(&*vmap, v.p());
    if ne_const_iterator(
        it.p(),
        Ptr::to(
            &mut RawHashSetValueNodeValueNodeFlatHashMapPolicy::end::<map_slot_type<Ptr<ValueNode>, Ptr<ValueNode>>>(
                &*vmap,
            ),
        ),
    ) {
        it.arrow().second
    } else {
        v
    }
}

pub unsafe fn register_if_labelled(graph: Ptr<Graph>, node: Ptr<NodeBase>) {
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node(node);
    }
}

pub unsafe fn register_cloned_node(graph: Ptr<Graph>, clone: Ptr<NodeBase>, src: Ptr<NodeBase>) {
    if graph.has_graph_labeller() {
        graph.graph_labeller().register_node_with_provenance(clone, graph.graph_labeller().get_node_provenance(src));
    }
    // Register the cloned deopt top frame(s) so passes walking the graph's frame
    // sets (e.g. RecomputePhiUseHintsProcessor) see the peeled iteration.
    if clone.properties().has_eager_deopt_info() {
        graph.add_eager_top_frame(clone.eager_deopt_info_mut().top_frame_mut());
    }
    if clone.properties().can_lazy_deopt() {
        let (top_frame, result_location, result_size) = clone.lazy_deopt_info_mut().get_frame_for_cloning().parts();
        graph.add_lazy_top_frame(top_frame, result_location, result_size);
    }
}

pub unsafe fn loop_header_bytecode_offset(block: Ptr<BasicBlock>) -> i32 {
    if !block.has_state() {
        return -1;
    }
    block.state().merge_offset()
}

/// Bumps `node`'s deopt-use counter the same way the graph builder does when
/// it stores a ValueNode into a deopt frame.
pub unsafe fn remap_and_add_deopt_use(
    vmap: Ptr<ZoneAbslFlatHashMapValueNodeValueNode>,
    v: Ptr<ValueNode>,
    virtual_objects: Ptr<VirtualObjectList>,
) -> Ptr<ValueNode> {
    let mapped = remap(vmap, v);
    if mapped.is_null() {
        return Ptr::null();
    }
    if mapped.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
        return mapped;
    }
    mapped.add_deopt_use(virtual_objects);
    mapped
}

/// Recursively clone a DeoptFrame, remapping ValueNode references through
/// `vmap`. Frame-state values not in `vmap` are kept as-is (they're loop-
/// invariant relative to the body we're peeling). Bumps the use-count of
/// every ValueNode referenced by the cloned frame so subsequent dead-node
/// sweeping doesn't drop them.
pub unsafe fn clone_deopt_frame(
    src: Ptr<DeoptFrame>,
    vmap: Ptr<ZoneAbslFlatHashMapValueNodeValueNode>,
    zone: Ptr<Zone>,
) -> Ptr<DeoptFrame> {
    if src.is_null() {
        return Ptr::null();
    }
    let parent_clone = clone_deopt_frame(src.parent_mut(), vmap, zone);
    let remapped_vos: VirtualObjectList =
        if !parent_clone.is_null() { parent_clone.get_virtual_objects() } else { VirtualObjectList::new() };
    match src.type_() {
        FrameType::InterpretedFrame => {
            let f = src.as_interpreted_mut();
            let info = f.unit();
            let mut lvo = f.last_virtual_object();
            if !lvo.is_null() {
                lvo = (*remap(vmap, lvo.cast())).cast_mut::<VirtualObject>();
            }
            let mut frame_vos = VirtualObjectList::with_head(lvo);
            let new_fs = zone.make(CompactInterpreterFrameState::new(info, f.frame_state().liveness()));
            new_fs.for_each_value_mut(info, {
                let frame_vos = frame_vos.p();
                move |dst: Ptr<Ptr<ValueNode>>, reg: Register| {
                    let src_val = f.frame_state().get_value_of(reg, info);
                    *dst.m() = remap_and_add_deopt_use(vmap, src_val, frame_vos);
                }
            });
            let closure = remap_and_add_deopt_use(vmap, *f.closure_mut(), frame_vos.p());
            zone.make_interpreted_deopt_frame(
                info,
                new_fs,
                closure,
                lvo,
                f.bytecode_position(),
                f.source_position(),
                parent_clone,
            )
            .cast()
        }
        FrameType::InlinedArgumentsFrame => {
            let f = src.as_inlined_arguments_mut();
            let closure = remap_and_add_deopt_use(vmap, *f.closure_mut(), remapped_vos.p());
            let args = zone.allocate_array::<Ptr<ValueNode>>(f.arguments().size());
            let mut i: usize = 0;
            while i < f.arguments().size() {
                *args.add(i).m() = remap_and_add_deopt_use(vmap, *f.arguments().index(i), remapped_vos.p());
                i += 1;
            }
            zone.make_inlined_arguments_deopt_frame(
                f.unit(),
                f.bytecode_position(),
                closure,
                Vector::with_data(args, f.arguments().size()),
                parent_clone,
            )
            .cast()
        }
        FrameType::ConstructInvokeStubFrame => {
            let f = src.as_construct_stub_mut();
            let p = f.unit();
            let a = f.source_position();
            let a_2 = remap_and_add_deopt_use(vmap, *f.receiver_mut(), remapped_vos.p());
            let a_3 = remap_and_add_deopt_use(vmap, *f.context_mut(), remapped_vos.p());
            zone.make_construct_invoke_stub_deopt_frame(p, a, a_2, a_3, parent_clone).cast()
        }
        FrameType::BuiltinContinuationFrame => {
            let f = src.as_builtin_continuation_mut();
            let params = zone.allocate_array::<Ptr<ValueNode>>(f.parameters().size());
            let mut i: usize = 0;
            while i < f.parameters().size() {
                *params.add(i).m() = remap_and_add_deopt_use(vmap, *f.parameters().index(i), remapped_vos.p());
                i += 1;
            }
            let mut js_target = OptionalJSFunctionRef::new();
            if f.is_javascript() {
                js_target = OptionalJSFunctionRef::from_ref_js_function_ref(f.javascript_target());
            }
            let p = f.builtin_id();
            let a = Vector::with_data(params, f.parameters().size());
            let a_2 = remap_and_add_deopt_use(vmap, *f.context_mut(), remapped_vos.p());
            zone.make_builtin_continuation_deopt_frame(*p, a, a_2, js_target, parent_clone).cast()
        }
    }
}

pub unsafe fn remap_cloned_deopt_info(
    src: Ptr<NodeBase>,
    clone: Ptr<NodeBase>,
    vmap: Ptr<ZoneAbslFlatHashMapValueNodeValueNode>,
    zone: Ptr<Zone>,
) {
    if clone.properties().has_eager_deopt_info() {
        let cloned_top = clone_deopt_frame(src.eager_deopt_info_mut().top_frame_mut(), vmap, zone);
        clone.eager_deopt_info_mut().set_top_frame(cloned_top);
    }
    if clone.properties().can_lazy_deopt() {
        let cloned_top = clone_deopt_frame(src.lazy_deopt_info_mut().top_frame_mut(), vmap, zone);
        clone.lazy_deopt_info_mut().set_top_frame(cloned_top);
    }
}

pub unsafe fn remap_cloned_exception_handler_info(src: Ptr<NodeBase>, clone: Ptr<NodeBase>) {
    if !clone.properties().can_throw() {
        return;
    }
    let src_info = src.exception_handler_info_mut();
    rt::dcheck!(!src_info.has_exception_handler() || src_info.should_lazy_deopt());
    if src_info.should_lazy_deopt() {
        rt::new_at(clone.exception_handler_info_mut(), ExceptionHandlerInfo::new(ExceptionHandlerInfo::LAZY_DEOPT));
    } else {
        rt::new_at(
            clone.exception_handler_info_mut(),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::NO_EXCEPTION_HANDLER),
        );
    }
}

/// Clone a single non-phi, non-control Node by raw byte copy; rewires its
/// inputs via vmap; for nodes carrying eager/lazy deopt info, also clones the
/// deopt frame chain in-place.
pub unsafe fn clone_node_with_remap(
    src: Ptr<Node>,
    vmap: Ptr<ZoneAbslFlatHashMapValueNodeValueNode>,
    zone: Ptr<Zone>,
) -> Ptr<Node> {
    let mut clone: Ptr<Node> = Ptr::null();
    match src.opcode() {
        Opcode::AssertInt32 => {
            clone = NodeBase::clone_raw_assert_int32((*src).cast_mut::<AssertInt32>(), zone).cast();
        }
        Opcode::AssertRangeInt32 => {
            clone = NodeBase::clone_raw_assert_range_int32((*src).cast_mut::<AssertRangeInt32>(), zone).cast();
        }
        Opcode::AssertRangeFloat64 => {
            clone = NodeBase::clone_raw_assert_range_float64((*src).cast_mut::<AssertRangeFloat64>(), zone).cast();
        }
        Opcode::CheckDynamicValue => {
            clone = NodeBase::clone_raw_check_dynamic_value((*src).cast_mut::<CheckDynamicValue>(), zone).cast();
        }
        Opcode::CheckInt32IsSmi => {
            clone = NodeBase::clone_raw_check_int32_is_smi((*src).cast_mut::<CheckInt32IsSmi>(), zone).cast();
        }
        Opcode::CheckUint32IsSmi => {
            clone = NodeBase::clone_raw_check_uint32_is_smi((*src).cast_mut::<CheckUint32IsSmi>(), zone).cast();
        }
        Opcode::CheckIntPtrIsSmi => {
            clone = NodeBase::clone_raw_check_int_ptr_is_smi((*src).cast_mut::<CheckIntPtrIsSmi>(), zone).cast();
        }
        Opcode::CheckFloat64IsSmi => {
            clone = NodeBase::clone_raw_check_float64_is_smi((*src).cast_mut::<CheckFloat64IsSmi>(), zone).cast();
        }
        Opcode::CheckHoleyFloat64IsSmi => {
            clone = NodeBase::clone_raw_check_holey_float64_is_smi((*src).cast_mut::<CheckHoleyFloat64IsSmi>(), zone)
                .cast();
        }
        Opcode::CheckHeapObject => {
            clone = NodeBase::clone_raw_check_heap_object((*src).cast_mut::<CheckHeapObject>(), zone).cast();
        }
        Opcode::CheckInt32Condition => {
            clone = NodeBase::clone_raw_check_int32_condition((*src).cast_mut::<CheckInt32Condition>(), zone).cast();
        }
        Opcode::CheckCacheIndicesNotCleared => {
            clone = NodeBase::clone_raw_check_cache_indices_not_cleared(
                (*src).cast_mut::<CheckCacheIndicesNotCleared>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckJSDataViewBounds => {
            clone =
                NodeBase::clone_raw_check_js_data_view_bounds((*src).cast_mut::<CheckJSDataViewBounds>(), zone).cast();
        }
        Opcode::CheckTypedArrayBounds => {
            clone =
                NodeBase::clone_raw_check_typed_array_bounds((*src).cast_mut::<CheckTypedArrayBounds>(), zone).cast();
        }
        Opcode::CheckTypedArrayValid => {
            clone = NodeBase::clone_raw_check_typed_array_valid((*src).cast_mut::<CheckTypedArrayValid>(), zone).cast();
        }
        Opcode::CheckMaps => {
            clone = NodeBase::clone_raw_check_maps((*src).cast_mut::<CheckMaps>(), zone).cast();
        }
        Opcode::CheckHomomorphicMap => {
            clone = NodeBase::clone_raw_check_homomorphic_map((*src).cast_mut::<CheckHomomorphicMap>(), zone).cast();
        }
        Opcode::CheckMapsWithMigrationAndDeopt => {
            clone = NodeBase::clone_raw_check_maps_with_migration_and_deopt(
                (*src).cast_mut::<CheckMapsWithMigrationAndDeopt>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckMapsWithMigration => {
            clone =
                NodeBase::clone_raw_check_maps_with_migration((*src).cast_mut::<CheckMapsWithMigration>(), zone).cast();
        }
        Opcode::CheckMapsWithAlreadyLoadedMap => {
            clone = NodeBase::clone_raw_check_maps_with_already_loaded_map(
                (*src).cast_mut::<CheckMapsWithAlreadyLoadedMap>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckDetectableCallable => {
            clone = NodeBase::clone_raw_check_detectable_callable((*src).cast_mut::<CheckDetectableCallable>(), zone)
                .cast();
        }
        Opcode::CheckJSReceiverOrNullOrUndefined => {
            clone = NodeBase::clone_raw_check_js_receiver_or_null_or_undefined(
                (*src).cast_mut::<CheckJSReceiverOrNullOrUndefined>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckNotHole => {
            clone = NodeBase::clone_raw_check_not_hole((*src).cast_mut::<CheckNotHole>(), zone).cast();
        }
        Opcode::CheckNotUndefined => {
            clone = NodeBase::clone_raw_check_not_undefined((*src).cast_mut::<CheckNotUndefined>(), zone).cast();
        }
        Opcode::CheckHoleyFloat64NotHoleOrUndefined => {
            clone = NodeBase::clone_raw_check_holey_float64_not_hole_or_undefined(
                (*src).cast_mut::<CheckHoleyFloat64NotHoleOrUndefined>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckNumber => {
            clone = NodeBase::clone_raw_check_number((*src).cast_mut::<CheckNumber>(), zone).cast();
        }
        Opcode::CheckSmi => {
            clone = NodeBase::clone_raw_check_smi((*src).cast_mut::<CheckSmi>(), zone).cast();
        }
        Opcode::CheckString => {
            clone = NodeBase::clone_raw_check_string((*src).cast_mut::<CheckString>(), zone).cast();
        }
        Opcode::CheckStringOrStringWrapper => {
            clone = NodeBase::clone_raw_check_string_or_string_wrapper(
                (*src).cast_mut::<CheckStringOrStringWrapper>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckStringOrOddball => {
            clone = NodeBase::clone_raw_check_string_or_oddball((*src).cast_mut::<CheckStringOrOddball>(), zone).cast();
        }
        Opcode::CheckSymbol => {
            clone = NodeBase::clone_raw_check_symbol((*src).cast_mut::<CheckSymbol>(), zone).cast();
        }
        Opcode::CheckValue => {
            clone = NodeBase::clone_raw_check_value((*src).cast_mut::<CheckValue>(), zone).cast();
        }
        Opcode::CheckValueEqualsInt32 => {
            clone =
                NodeBase::clone_raw_check_value_equals_int32((*src).cast_mut::<CheckValueEqualsInt32>(), zone).cast();
        }
        Opcode::CheckFloat64SameValue => {
            clone =
                NodeBase::clone_raw_check_float64_same_value((*src).cast_mut::<CheckFloat64SameValue>(), zone).cast();
        }
        Opcode::CheckValueEqualsString => {
            clone =
                NodeBase::clone_raw_check_value_equals_string((*src).cast_mut::<CheckValueEqualsString>(), zone).cast();
        }
        Opcode::CheckInstanceType => {
            clone = NodeBase::clone_raw_check_instance_type((*src).cast_mut::<CheckInstanceType>(), zone).cast();
        }
        Opcode::Dead => {
            clone = NodeBase::clone_raw_dead((*src).cast_mut::<Dead>(), zone).cast();
        }
        Opcode::DebugBreak => {
            clone = NodeBase::clone_raw_debug_break((*src).cast_mut::<DebugBreak>(), zone).cast();
        }
        Opcode::Retain => {
            clone = NodeBase::clone_raw_retain((*src).cast_mut::<Retain>(), zone).cast();
        }
        Opcode::MajorGCForCompilerTesting => {
            clone =
                NodeBase::clone_raw_major_gc_for_compiler_testing((*src).cast_mut::<MajorGCForCompilerTesting>(), zone)
                    .cast();
        }
        Opcode::FunctionEntryStackCheck => {
            clone = NodeBase::clone_raw_function_entry_stack_check((*src).cast_mut::<FunctionEntryStackCheck>(), zone)
                .cast();
        }
        Opcode::GeneratorStore => {
            clone = NodeBase::clone_raw_generator_store((*src).cast_mut::<GeneratorStore>(), zone).cast();
        }
        Opcode::StoreMap => {
            clone = NodeBase::clone_raw_store_map((*src).cast_mut::<StoreMap>(), zone).cast();
        }
        Opcode::StoreFixedArrayElementWithWriteBarrier => {
            clone = NodeBase::clone_raw_store_fixed_array_element_with_write_barrier(
                (*src).cast_mut::<StoreFixedArrayElementWithWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreFixedArrayElementNoWriteBarrier => {
            clone = NodeBase::clone_raw_store_fixed_array_element_no_write_barrier(
                (*src).cast_mut::<StoreFixedArrayElementNoWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw_store_fixed_double_array_element(
                (*src).cast_mut::<StoreFixedDoubleArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreFixedDoubleArrayHole => {
            clone =
                NodeBase::clone_raw_store_fixed_double_array_hole((*src).cast_mut::<StoreFixedDoubleArrayHole>(), zone)
                    .cast();
        }
        Opcode::StoreFixedHoleyDoubleArrayElement => {
            clone = NodeBase::clone_raw_store_fixed_holey_double_array_element(
                (*src).cast_mut::<StoreFixedHoleyDoubleArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreInt32 => {
            clone = NodeBase::clone_raw_store_int32((*src).cast_mut::<StoreInt32>(), zone).cast();
        }
        Opcode::StoreFloat64 => {
            clone = NodeBase::clone_raw_store_float64((*src).cast_mut::<StoreFloat64>(), zone).cast();
        }
        Opcode::StoreIntTypedArrayElement => {
            clone =
                NodeBase::clone_raw_store_int_typed_array_element((*src).cast_mut::<StoreIntTypedArrayElement>(), zone)
                    .cast();
        }
        Opcode::StoreDoubleTypedArrayElement => {
            clone = NodeBase::clone_raw_store_double_typed_array_element(
                (*src).cast_mut::<StoreDoubleTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_store_int_constant_typed_array_element(
                (*src).cast_mut::<StoreIntConstantTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreDoubleConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_store_double_constant_typed_array_element(
                (*src).cast_mut::<StoreDoubleConstantTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreInt32DataViewElement => {
            clone =
                NodeBase::clone_raw_store_int32_data_view_element((*src).cast_mut::<StoreInt32DataViewElement>(), zone)
                    .cast();
        }
        Opcode::StoreDoubleDataViewElement => {
            clone = NodeBase::clone_raw_store_double_data_view_element(
                (*src).cast_mut::<StoreDoubleDataViewElement>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreTaggedFieldNoWriteBarrier => {
            clone = NodeBase::clone_raw_store_tagged_field_no_write_barrier(
                (*src).cast_mut::<StoreTaggedFieldNoWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreTaggedFieldWithWriteBarrier => {
            clone = NodeBase::clone_raw_store_tagged_field_with_write_barrier(
                (*src).cast_mut::<StoreTaggedFieldWithWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreSmiContextCell => {
            clone = NodeBase::clone_raw_store_smi_context_cell((*src).cast_mut::<StoreSmiContextCell>(), zone).cast();
        }
        Opcode::StoreInt32ContextCell => {
            clone =
                NodeBase::clone_raw_store_int32_context_cell((*src).cast_mut::<StoreInt32ContextCell>(), zone).cast();
        }
        Opcode::StoreFloat64ContextCell => {
            clone = NodeBase::clone_raw_store_float64_context_cell((*src).cast_mut::<StoreFloat64ContextCell>(), zone)
                .cast();
        }
        Opcode::StoreContextSlotWithWriteBarrier => {
            clone = NodeBase::clone_raw_store_context_slot_with_write_barrier(
                (*src).cast_mut::<StoreContextSlotWithWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreTrustedPointerFieldWithWriteBarrier => {
            clone = NodeBase::clone_raw_store_trusted_pointer_field_with_write_barrier(
                (*src).cast_mut::<StoreTrustedPointerFieldWithWriteBarrier>(),
                zone,
            )
            .cast();
        }
        Opcode::HandleNoHeapWritesInterrupt => {
            clone = NodeBase::clone_raw_handle_no_heap_writes_interrupt(
                (*src).cast_mut::<HandleNoHeapWritesInterrupt>(),
                zone,
            )
            .cast();
        }
        Opcode::ReduceInterruptBudgetForLoop => {
            clone = NodeBase::clone_raw_reduce_interrupt_budget_for_loop(
                (*src).cast_mut::<ReduceInterruptBudgetForLoop>(),
                zone,
            )
            .cast();
        }
        Opcode::ReduceInterruptBudgetForReturn => {
            clone = NodeBase::clone_raw_reduce_interrupt_budget_for_return(
                (*src).cast_mut::<ReduceInterruptBudgetForReturn>(),
                zone,
            )
            .cast();
        }
        Opcode::ThrowReferenceErrorIfTdzHole => {
            clone = NodeBase::clone_raw_throw_reference_error_if_tdz_hole(
                (*src).cast_mut::<ThrowReferenceErrorIfTdzHole>(),
                zone,
            )
            .cast();
        }
        Opcode::ThrowSuperNotCalledIfTdzHole => {
            clone = NodeBase::clone_raw_throw_super_not_called_if_tdz_hole(
                (*src).cast_mut::<ThrowSuperNotCalledIfTdzHole>(),
                zone,
            )
            .cast();
        }
        Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            clone = NodeBase::clone_raw_throw_super_already_called_if_not_tdz_hole(
                (*src).cast_mut::<ThrowSuperAlreadyCalledIfNotTdzHole>(),
                zone,
            )
            .cast();
        }
        Opcode::ThrowIfNotCallable => {
            clone = NodeBase::clone_raw_throw_if_not_callable((*src).cast_mut::<ThrowIfNotCallable>(), zone).cast();
        }
        Opcode::ThrowIfNotSuperConstructor => {
            clone = NodeBase::clone_raw_throw_if_not_super_constructor(
                (*src).cast_mut::<ThrowIfNotSuperConstructor>(),
                zone,
            )
            .cast();
        }
        Opcode::TransitionElementsKindOrCheckMap => {
            clone = NodeBase::clone_raw_transition_elements_kind_or_check_map(
                (*src).cast_mut::<TransitionElementsKindOrCheckMap>(),
                zone,
            )
            .cast();
        }
        Opcode::SetContinuationPreservedEmbedderData => {
            clone = NodeBase::clone_raw_set_continuation_preserved_embedder_data(
                (*src).cast_mut::<SetContinuationPreservedEmbedderData>(),
                zone,
            )
            .cast();
        }
        Opcode::FulfillPromise => {
            clone = NodeBase::clone_raw_fulfill_promise((*src).cast_mut::<FulfillPromise>(), zone).cast();
        }
        Opcode::CheckMaglevType => {
            clone = NodeBase::clone_raw_check_maglev_type((*src).cast_mut::<CheckMaglevType>(), zone).cast();
        }
        Opcode::Trap => {
            clone = NodeBase::clone_raw_trap((*src).cast_mut::<Trap>(), zone).cast();
        }
        Opcode::ConstantGapMove => {
            clone = NodeBase::clone_raw_constant_gap_move((*src).cast_mut::<ConstantGapMove>(), zone).cast();
        }
        Opcode::GapMove => {
            clone = NodeBase::clone_raw_gap_move((*src).cast_mut::<GapMove>(), zone).cast();
        }
        Opcode::TransitionAndStoreArrayElement => {
            clone = NodeBase::clone_raw_transition_and_store_array_element(
                (*src).cast_mut::<TransitionAndStoreArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::TurbofanStaticAssert => {
            clone = NodeBase::clone_raw_turbofan_static_assert((*src).cast_mut::<TurbofanStaticAssert>(), zone).cast();
        }
        Opcode::AssertPeeled => {
            clone = NodeBase::clone_raw_assert_peeled((*src).cast_mut::<AssertPeeled>(), zone).cast();
        }
        Opcode::AssertEscapeAnalysisElided => {
            clone = NodeBase::clone_raw_assert_escape_analysis_elided(
                (*src).cast_mut::<AssertEscapeAnalysisElided>(),
                zone,
            )
            .cast();
        }
        Opcode::AssumeMap => {
            clone = NodeBase::clone_raw_assume_map((*src).cast_mut::<AssumeMap>(), zone).cast();
        }
        Opcode::AssumeType => {
            clone = NodeBase::clone_raw_assume_type((*src).cast_mut::<AssumeType>(), zone).cast();
        }
        Opcode::Identity => {
            clone = NodeBase::clone_raw_identity((*src).cast_mut::<Identity>(), zone).cast();
        }
        Opcode::DeadValue => {
            clone = NodeBase::clone_raw_dead_value((*src).cast_mut::<DeadValue>(), zone).cast();
        }
        Opcode::AllocationBlock => {
            clone = NodeBase::clone_raw_allocation_block((*src).cast_mut::<AllocationBlock>(), zone).cast();
        }
        Opcode::ArgumentsElements => {
            clone = NodeBase::clone_raw_arguments_elements((*src).cast_mut::<ArgumentsElements>(), zone).cast();
        }
        Opcode::ArgumentsLength => {
            clone = NodeBase::clone_raw_arguments_length((*src).cast_mut::<ArgumentsLength>(), zone).cast();
        }
        Opcode::RestLength => {
            clone = NodeBase::clone_raw_rest_length((*src).cast_mut::<RestLength>(), zone).cast();
        }
        Opcode::Call => {
            clone = NodeBase::clone_raw_call((*src).cast_mut::<Call>(), zone).cast();
        }
        Opcode::CallBuiltin => {
            clone = NodeBase::clone_raw_call_builtin((*src).cast_mut::<CallBuiltin>(), zone).cast();
        }
        Opcode::CallForwardVarargs => {
            clone = NodeBase::clone_raw_call_forward_varargs((*src).cast_mut::<CallForwardVarargs>(), zone).cast();
        }
        Opcode::CallRuntime => {
            clone = NodeBase::clone_raw_call_runtime((*src).cast_mut::<CallRuntime>(), zone).cast();
        }
        Opcode::CallWithArrayLike => {
            clone = NodeBase::clone_raw_call_with_array_like((*src).cast_mut::<CallWithArrayLike>(), zone).cast();
        }
        Opcode::CallWithSpread => {
            clone = NodeBase::clone_raw_call_with_spread((*src).cast_mut::<CallWithSpread>(), zone).cast();
        }
        Opcode::CallKnownApiFunction => {
            clone = NodeBase::clone_raw_call_known_api_function((*src).cast_mut::<CallKnownApiFunction>(), zone).cast();
        }
        Opcode::CallKnownBuiltin => {
            clone = NodeBase::clone_raw_call_known_builtin((*src).cast_mut::<CallKnownBuiltin>(), zone).cast();
        }
        Opcode::CallKnownJSFunction => {
            clone = NodeBase::clone_raw_call_known_js_function((*src).cast_mut::<CallKnownJSFunction>(), zone).cast();
        }
        Opcode::CallSelf => {
            clone = NodeBase::clone_raw_call_self((*src).cast_mut::<CallSelf>(), zone).cast();
        }
        Opcode::Construct => {
            clone = NodeBase::clone_raw_construct((*src).cast_mut::<Construct>(), zone).cast();
        }
        Opcode::ConstructForwardVarargs => {
            clone = NodeBase::clone_raw_construct_forward_varargs((*src).cast_mut::<ConstructForwardVarargs>(), zone)
                .cast();
        }
        Opcode::CheckConstructResult => {
            clone = NodeBase::clone_raw_check_construct_result((*src).cast_mut::<CheckConstructResult>(), zone).cast();
        }
        Opcode::CheckDerivedConstructResult => {
            clone = NodeBase::clone_raw_check_derived_construct_result(
                (*src).cast_mut::<CheckDerivedConstructResult>(),
                zone,
            )
            .cast();
        }
        Opcode::ConstructWithSpread => {
            clone = NodeBase::clone_raw_construct_with_spread((*src).cast_mut::<ConstructWithSpread>(), zone).cast();
        }
        Opcode::ConvertReceiver => {
            clone = NodeBase::clone_raw_convert_receiver((*src).cast_mut::<ConvertReceiver>(), zone).cast();
        }
        Opcode::ConvertHoleToUndefined => {
            clone =
                NodeBase::clone_raw_convert_hole_to_undefined((*src).cast_mut::<ConvertHoleToUndefined>(), zone).cast();
        }
        Opcode::CreateArrayLiteral => {
            clone = NodeBase::clone_raw_create_array_literal((*src).cast_mut::<CreateArrayLiteral>(), zone).cast();
        }
        Opcode::CreateShallowArrayLiteral => {
            clone =
                NodeBase::clone_raw_create_shallow_array_literal((*src).cast_mut::<CreateShallowArrayLiteral>(), zone)
                    .cast();
        }
        Opcode::CreateObjectLiteral => {
            clone = NodeBase::clone_raw_create_object_literal((*src).cast_mut::<CreateObjectLiteral>(), zone).cast();
        }
        Opcode::CreateShallowObjectLiteral => {
            clone = NodeBase::clone_raw_create_shallow_object_literal(
                (*src).cast_mut::<CreateShallowObjectLiteral>(),
                zone,
            )
            .cast();
        }
        Opcode::CreateFunctionContext => {
            clone =
                NodeBase::clone_raw_create_function_context((*src).cast_mut::<CreateFunctionContext>(), zone).cast();
        }
        Opcode::CreateClosure => {
            clone = NodeBase::clone_raw_create_closure((*src).cast_mut::<CreateClosure>(), zone).cast();
        }
        Opcode::FastCreateClosure => {
            clone = NodeBase::clone_raw_fast_create_closure((*src).cast_mut::<FastCreateClosure>(), zone).cast();
        }
        Opcode::CreateRegExpLiteral => {
            clone = NodeBase::clone_raw_create_regexp_literal((*src).cast_mut::<CreateRegExpLiteral>(), zone).cast();
        }
        Opcode::DeleteProperty => {
            clone = NodeBase::clone_raw_delete_property((*src).cast_mut::<DeleteProperty>(), zone).cast();
        }
        Opcode::EnsureWritableFastElements => {
            clone = NodeBase::clone_raw_ensure_writable_fast_elements(
                (*src).cast_mut::<EnsureWritableFastElements>(),
                zone,
            )
            .cast();
        }
        Opcode::ExtendPropertiesBackingStore => {
            clone = NodeBase::clone_raw_extend_properties_backing_store(
                (*src).cast_mut::<ExtendPropertiesBackingStore>(),
                zone,
            )
            .cast();
        }
        Opcode::InlinedAllocation => {
            clone = NodeBase::clone_raw_inlined_allocation((*src).cast_mut::<InlinedAllocation>(), zone).cast();
        }
        Opcode::ForInPrepare => {
            clone = NodeBase::clone_raw_for_in_prepare((*src).cast_mut::<ForInPrepare>(), zone).cast();
        }
        Opcode::ForInNext => {
            clone = NodeBase::clone_raw_for_in_next((*src).cast_mut::<ForInNext>(), zone).cast();
        }
        Opcode::GeneratorRestoreRegister => {
            clone = NodeBase::clone_raw_generator_restore_register((*src).cast_mut::<GeneratorRestoreRegister>(), zone)
                .cast();
        }
        Opcode::GetIterator => {
            clone = NodeBase::clone_raw_get_iterator((*src).cast_mut::<GetIterator>(), zone).cast();
        }
        Opcode::GetSecondReturnedValue => {
            clone =
                NodeBase::clone_raw_get_second_returned_value((*src).cast_mut::<GetSecondReturnedValue>(), zone).cast();
        }
        Opcode::GetTemplateObject => {
            clone = NodeBase::clone_raw_get_template_object((*src).cast_mut::<GetTemplateObject>(), zone).cast();
        }
        Opcode::HasInPrototypeChain => {
            clone = NodeBase::clone_raw_has_in_prototype_chain((*src).cast_mut::<HasInPrototypeChain>(), zone).cast();
        }
        Opcode::InitialValue => {
            clone = NodeBase::clone_raw_initial_value((*src).cast_mut::<InitialValue>(), zone).cast();
        }
        Opcode::LoadTaggedField => {
            clone = NodeBase::clone_raw_load_tagged_field((*src).cast_mut::<LoadTaggedField>(), zone).cast();
        }
        Opcode::LoadContextSlotNoCells => {
            clone = NodeBase::clone_raw_load_context_slot_no_cells((*src).cast_mut::<LoadContextSlotNoCells>(), zone)
                .cast();
        }
        Opcode::LoadContextSlot => {
            clone = NodeBase::clone_raw_load_context_slot((*src).cast_mut::<LoadContextSlot>(), zone).cast();
        }
        Opcode::LoadFloat64 => {
            clone = NodeBase::clone_raw_load_float64((*src).cast_mut::<LoadFloat64>(), zone).cast();
        }
        Opcode::LoadInt32 => {
            clone = NodeBase::clone_raw_load_int32((*src).cast_mut::<LoadInt32>(), zone).cast();
        }
        Opcode::LoadTaggedFieldByFieldIndex => {
            clone = NodeBase::clone_raw_load_tagged_field_by_field_index(
                (*src).cast_mut::<LoadTaggedFieldByFieldIndex>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadFixedArrayElement => {
            clone =
                NodeBase::clone_raw_load_fixed_array_element((*src).cast_mut::<LoadFixedArrayElement>(), zone).cast();
        }
        Opcode::LoadFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw_load_fixed_double_array_element(
                (*src).cast_mut::<LoadFixedDoubleArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadHoleyFixedDoubleArrayElement => {
            clone = NodeBase::clone_raw_load_holey_fixed_double_array_element(
                (*src).cast_mut::<LoadHoleyFixedDoubleArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadInt32DataViewElement => {
            clone =
                NodeBase::clone_raw_load_int32_data_view_element((*src).cast_mut::<LoadInt32DataViewElement>(), zone)
                    .cast();
        }
        Opcode::LoadUint32DataViewElement => {
            clone =
                NodeBase::clone_raw_load_uint32_data_view_element((*src).cast_mut::<LoadUint32DataViewElement>(), zone)
                    .cast();
        }
        Opcode::LoadDoubleDataViewElement => {
            clone =
                NodeBase::clone_raw_load_double_data_view_element((*src).cast_mut::<LoadDoubleDataViewElement>(), zone)
                    .cast();
        }
        Opcode::LoadTypedArrayLength => {
            clone = NodeBase::clone_raw_load_typed_array_length((*src).cast_mut::<LoadTypedArrayLength>(), zone).cast();
        }
        Opcode::LoadDataViewByteLength => {
            clone = NodeBase::clone_raw_load_data_view_byte_length((*src).cast_mut::<LoadDataViewByteLength>(), zone)
                .cast();
        }
        Opcode::LoadDataViewDataPointer => {
            clone = NodeBase::clone_raw_load_data_view_data_pointer((*src).cast_mut::<LoadDataViewDataPointer>(), zone)
                .cast();
        }
        Opcode::LoadSignedIntTypedArrayElement => {
            clone = NodeBase::clone_raw_load_signed_int_typed_array_element(
                (*src).cast_mut::<LoadSignedIntTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadUnsignedIntTypedArrayElement => {
            clone = NodeBase::clone_raw_load_unsigned_int_typed_array_element(
                (*src).cast_mut::<LoadUnsignedIntTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadDoubleTypedArrayElement => {
            clone = NodeBase::clone_raw_load_double_typed_array_element(
                (*src).cast_mut::<LoadDoubleTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadSignedIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_load_signed_int_constant_typed_array_element(
                (*src).cast_mut::<LoadSignedIntConstantTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadUnsignedIntConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_load_unsigned_int_constant_typed_array_element(
                (*src).cast_mut::<LoadUnsignedIntConstantTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadDoubleConstantTypedArrayElement => {
            clone = NodeBase::clone_raw_load_double_constant_typed_array_element(
                (*src).cast_mut::<LoadDoubleConstantTypedArrayElement>(),
                zone,
            )
            .cast();
        }
        Opcode::LoadEnumCacheLength => {
            clone = NodeBase::clone_raw_load_enum_cache_length((*src).cast_mut::<LoadEnumCacheLength>(), zone).cast();
        }
        Opcode::LoadGlobal => {
            clone = NodeBase::clone_raw_load_global((*src).cast_mut::<LoadGlobal>(), zone).cast();
        }
        Opcode::LoadNamedGeneric => {
            clone = NodeBase::clone_raw_load_named_generic((*src).cast_mut::<LoadNamedGeneric>(), zone).cast();
        }
        Opcode::LoadNamedFromSuperGeneric => {
            clone =
                NodeBase::clone_raw_load_named_from_super_generic((*src).cast_mut::<LoadNamedFromSuperGeneric>(), zone)
                    .cast();
        }
        Opcode::LoadDictionaryField => {
            clone = NodeBase::clone_raw_load_dictionary_field((*src).cast_mut::<LoadDictionaryField>(), zone).cast();
        }
        Opcode::MaybeGrowFastElements => {
            clone =
                NodeBase::clone_raw_maybe_grow_fast_elements((*src).cast_mut::<MaybeGrowFastElements>(), zone).cast();
        }
        Opcode::MigrateMapIfNeeded => {
            clone = NodeBase::clone_raw_migrate_map_if_needed((*src).cast_mut::<MigrateMapIfNeeded>(), zone).cast();
        }
        Opcode::SetNamedGeneric => {
            clone = NodeBase::clone_raw_set_named_generic((*src).cast_mut::<SetNamedGeneric>(), zone).cast();
        }
        Opcode::DefineNamedOwnGeneric => {
            clone =
                NodeBase::clone_raw_define_named_own_generic((*src).cast_mut::<DefineNamedOwnGeneric>(), zone).cast();
        }
        Opcode::StoreInArrayLiteralGeneric => {
            clone = NodeBase::clone_raw_store_in_array_literal_generic(
                (*src).cast_mut::<StoreInArrayLiteralGeneric>(),
                zone,
            )
            .cast();
        }
        Opcode::StoreGlobal => {
            clone = NodeBase::clone_raw_store_global((*src).cast_mut::<StoreGlobal>(), zone).cast();
        }
        Opcode::GetKeyedGeneric => {
            clone = NodeBase::clone_raw_get_keyed_generic((*src).cast_mut::<GetKeyedGeneric>(), zone).cast();
        }
        Opcode::SetKeyedGeneric => {
            clone = NodeBase::clone_raw_set_keyed_generic((*src).cast_mut::<SetKeyedGeneric>(), zone).cast();
        }
        Opcode::DefineKeyedOwnGeneric => {
            clone =
                NodeBase::clone_raw_define_keyed_own_generic((*src).cast_mut::<DefineKeyedOwnGeneric>(), zone).cast();
        }
        Opcode::Phi => {}
        Opcode::RegisterInput => {
            clone = NodeBase::clone_raw_register_input((*src).cast_mut::<RegisterInput>(), zone).cast();
        }
        Opcode::CheckedInternalizedString => {
            clone =
                NodeBase::clone_raw_checked_internalized_string((*src).cast_mut::<CheckedInternalizedString>(), zone)
                    .cast();
        }
        Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {
            clone = NodeBase::clone_raw_truncate_checked_number_as_safe_int_to_int32(
                (*src).cast_mut::<TruncateCheckedNumberAsSafeIntToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {
            clone = NodeBase::clone_raw_truncate_unsafe_number_as_safe_int_to_int32(
                (*src).cast_mut::<TruncateUnsafeNumberAsSafeIntToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateFloat64AsSafeIntToInt32 => {
            clone = NodeBase::clone_raw_truncate_float64_as_safe_int_to_int32(
                (*src).cast_mut::<TruncateFloat64AsSafeIntToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {
            clone = NodeBase::clone_raw_truncate_holey_float64_as_safe_int_to_int32(
                (*src).cast_mut::<TruncateHoleyFloat64AsSafeIntToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateCheckedNumberOrOddballToInt32 => {
            clone = NodeBase::clone_raw_truncate_checked_number_or_oddball_to_int32(
                (*src).cast_mut::<TruncateCheckedNumberOrOddballToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateUnsafeNumberOrOddballToInt32 => {
            clone = NodeBase::clone_raw_truncate_unsafe_number_or_oddball_to_int32(
                (*src).cast_mut::<TruncateUnsafeNumberOrOddballToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateFloat64ToInt32 => {
            clone =
                NodeBase::clone_raw_truncate_float64_to_int32((*src).cast_mut::<TruncateFloat64ToInt32>(), zone).cast();
        }
        Opcode::TruncateHoleyFloat64ToInt32 => {
            clone = NodeBase::clone_raw_truncate_holey_float64_to_int32(
                (*src).cast_mut::<TruncateHoleyFloat64ToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::TruncateUint32ToInt32 => {
            clone =
                NodeBase::clone_raw_truncate_uint32_to_int32((*src).cast_mut::<TruncateUint32ToInt32>(), zone).cast();
        }
        Opcode::Int32ToUint8Clamped => {
            clone = NodeBase::clone_raw_int32_to_uint8_clamped((*src).cast_mut::<Int32ToUint8Clamped>(), zone).cast();
        }
        Opcode::Uint32ToUint8Clamped => {
            clone = NodeBase::clone_raw_uint32_to_uint8_clamped((*src).cast_mut::<Uint32ToUint8Clamped>(), zone).cast();
        }
        Opcode::Float64ToUint8Clamped => {
            clone =
                NodeBase::clone_raw_float64_to_uint8_clamped((*src).cast_mut::<Float64ToUint8Clamped>(), zone).cast();
        }
        Opcode::CheckedNumberOrOddballToUint8Clamped => {
            clone = NodeBase::clone_raw_checked_number_or_oddball_to_uint8_clamped(
                (*src).cast_mut::<CheckedNumberOrOddballToUint8Clamped>(),
                zone,
            )
            .cast();
        }
        Opcode::Int32CountLeadingZeros => {
            clone =
                NodeBase::clone_raw_int32_count_leading_zeros((*src).cast_mut::<Int32CountLeadingZeros>(), zone).cast();
        }
        Opcode::TaggedCountLeadingZeros => {
            clone = NodeBase::clone_raw_tagged_count_leading_zeros((*src).cast_mut::<TaggedCountLeadingZeros>(), zone)
                .cast();
        }
        Opcode::Float64CountLeadingZeros => {
            clone =
                NodeBase::clone_raw_float64_count_leading_zeros((*src).cast_mut::<Float64CountLeadingZeros>(), zone)
                    .cast();
        }
        Opcode::IntPtrToBoolean => {
            clone = NodeBase::clone_raw_int_ptr_to_boolean((*src).cast_mut::<IntPtrToBoolean>(), zone).cast();
        }
        Opcode::CheckedNumberOrOddballToFloat64 => {
            clone = NodeBase::clone_raw_checked_number_or_oddball_to_float64(
                (*src).cast_mut::<CheckedNumberOrOddballToFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::clone_raw_checked_number_or_oddball_to_holey_float64(
                (*src).cast_mut::<CheckedNumberOrOddballToHoleyFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::UnsafeNumberOrOddballToFloat64 => {
            clone = NodeBase::clone_raw_unsafe_number_or_oddball_to_float64(
                (*src).cast_mut::<UnsafeNumberOrOddballToFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::clone_raw_unsafe_number_or_oddball_to_holey_float64(
                (*src).cast_mut::<UnsafeNumberOrOddballToHoleyFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::UnsafeHoleyFloat64ToFloat64 => {
            clone = NodeBase::clone_raw_unsafe_holey_float64_to_float64(
                (*src).cast_mut::<UnsafeHoleyFloat64ToFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::UnsafeFloat64ToHoleyFloat64 => {
            clone = NodeBase::clone_raw_unsafe_float64_to_holey_float64(
                (*src).cast_mut::<UnsafeFloat64ToHoleyFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::Float64ToSilencedFloat64 => {
            clone =
                NodeBase::clone_raw_float64_to_silenced_float64((*src).cast_mut::<Float64ToSilencedFloat64>(), zone)
                    .cast();
        }
        Opcode::HoleyFloat64IsUndefinedOrHole => {
            clone = NodeBase::clone_raw_holey_float64_is_undefined_or_hole(
                (*src).cast_mut::<HoleyFloat64IsUndefinedOrHole>(),
                zone,
            )
            .cast();
        }
        Opcode::LogicalNot => {
            clone = NodeBase::clone_raw_logical_not((*src).cast_mut::<LogicalNot>(), zone).cast();
        }
        Opcode::SetPendingMessage => {
            clone = NodeBase::clone_raw_set_pending_message((*src).cast_mut::<SetPendingMessage>(), zone).cast();
        }
        Opcode::StringAt => {
            clone = NodeBase::clone_raw_string_at((*src).cast_mut::<StringAt>(), zone).cast();
        }
        Opcode::StringEqual => {
            clone = NodeBase::clone_raw_string_equal((*src).cast_mut::<StringEqual>(), zone).cast();
        }
        Opcode::StringLength => {
            clone = NodeBase::clone_raw_string_length((*src).cast_mut::<StringLength>(), zone).cast();
        }
        Opcode::StringConcat => {
            clone = NodeBase::clone_raw_string_concat((*src).cast_mut::<StringConcat>(), zone).cast();
        }
        Opcode::StringIndexOf => {
            clone = NodeBase::clone_raw_string_index_of((*src).cast_mut::<StringIndexOf>(), zone).cast();
        }
        Opcode::StringLocaleCompareIntl => {
            clone = NodeBase::clone_raw_string_locale_compare_intl((*src).cast_mut::<StringLocaleCompareIntl>(), zone)
                .cast();
        }
        Opcode::ConsStringMap => {
            clone = NodeBase::clone_raw_cons_string_map((*src).cast_mut::<ConsStringMap>(), zone).cast();
        }
        Opcode::UnwrapStringWrapper => {
            clone = NodeBase::clone_raw_unwrap_string_wrapper((*src).cast_mut::<UnwrapStringWrapper>(), zone).cast();
        }
        Opcode::ToBoolean => {
            clone = NodeBase::clone_raw_to_boolean((*src).cast_mut::<ToBoolean>(), zone).cast();
        }
        Opcode::ToBooleanLogicalNot => {
            clone = NodeBase::clone_raw_to_boolean_logical_not((*src).cast_mut::<ToBooleanLogicalNot>(), zone).cast();
        }
        Opcode::AllocateElementsArray => {
            clone =
                NodeBase::clone_raw_allocate_elements_array((*src).cast_mut::<AllocateElementsArray>(), zone).cast();
        }
        Opcode::TaggedEqual => {
            clone = NodeBase::clone_raw_tagged_equal((*src).cast_mut::<TaggedEqual>(), zone).cast();
        }
        Opcode::TaggedNotEqual => {
            clone = NodeBase::clone_raw_tagged_not_equal((*src).cast_mut::<TaggedNotEqual>(), zone).cast();
        }
        Opcode::TestInstanceOf => {
            clone = NodeBase::clone_raw_test_instance_of((*src).cast_mut::<TestInstanceOf>(), zone).cast();
        }
        Opcode::TestUndetectable => {
            clone = NodeBase::clone_raw_test_undetectable((*src).cast_mut::<TestUndetectable>(), zone).cast();
        }
        Opcode::TestTypeOf => {
            clone = NodeBase::clone_raw_test_type_of((*src).cast_mut::<TestTypeOf>(), zone).cast();
        }
        Opcode::ToName => {
            clone = NodeBase::clone_raw_to_name((*src).cast_mut::<ToName>(), zone).cast();
        }
        Opcode::ToNumberOrNumeric => {
            clone = NodeBase::clone_raw_to_number_or_numeric((*src).cast_mut::<ToNumberOrNumeric>(), zone).cast();
        }
        Opcode::ToObject => {
            clone = NodeBase::clone_raw_to_object((*src).cast_mut::<ToObject>(), zone).cast();
        }
        Opcode::ToString => {
            clone = NodeBase::clone_raw_to_string((*src).cast_mut::<ToString>(), zone).cast();
        }
        Opcode::TransitionElementsKind => {
            clone =
                NodeBase::clone_raw_transition_elements_kind((*src).cast_mut::<TransitionElementsKind>(), zone).cast();
        }
        Opcode::Int32ToString => {
            clone = NodeBase::clone_raw_int32_to_string((*src).cast_mut::<Int32ToString>(), zone).cast();
        }
        Opcode::Float64ToString => {
            clone = NodeBase::clone_raw_float64_to_string((*src).cast_mut::<Float64ToString>(), zone).cast();
        }
        Opcode::SmiToString => {
            clone = NodeBase::clone_raw_smi_to_string((*src).cast_mut::<SmiToString>(), zone).cast();
        }
        Opcode::NumberToString => {
            clone = NodeBase::clone_raw_number_to_string((*src).cast_mut::<NumberToString>(), zone).cast();
        }
        Opcode::UpdateJSArrayLength => {
            clone = NodeBase::clone_raw_update_js_array_length((*src).cast_mut::<UpdateJSArrayLength>(), zone).cast();
        }
        Opcode::VirtualObject => {
            clone = NodeBase::clone_raw_virtual_object((*src).cast_mut::<VirtualObject>(), zone).cast();
        }
        Opcode::GetContinuationPreservedEmbedderData => {
            clone = NodeBase::clone_raw_get_continuation_preserved_embedder_data(
                (*src).cast_mut::<GetContinuationPreservedEmbedderData>(),
                zone,
            )
            .cast();
        }
        Opcode::ReturnedValue => {
            clone = NodeBase::clone_raw_returned_value((*src).cast_mut::<ReturnedValue>(), zone).cast();
        }
        Opcode::StringSlice => {
            clone = NodeBase::clone_raw_string_slice((*src).cast_mut::<StringSlice>(), zone).cast();
        }
        Opcode::StringSubstring => {
            clone = NodeBase::clone_raw_string_substring((*src).cast_mut::<StringSubstring>(), zone).cast();
        }
        Opcode::HeapConstant => {
            clone = NodeBase::clone_raw_heap_constant((*src).cast_mut::<HeapConstant>(), zone).cast();
        }
        Opcode::Float64Constant => {
            clone = NodeBase::clone_raw_float64_constant((*src).cast_mut::<Float64Constant>(), zone).cast();
        }
        Opcode::HoleyFloat64Constant => {
            clone = NodeBase::clone_raw_holey_float64_constant((*src).cast_mut::<HoleyFloat64Constant>(), zone).cast();
        }
        Opcode::Int32Constant => {
            clone = NodeBase::clone_raw_int32_constant((*src).cast_mut::<Int32Constant>(), zone).cast();
        }
        Opcode::Uint32Constant => {
            clone = NodeBase::clone_raw_uint32_constant((*src).cast_mut::<Uint32Constant>(), zone).cast();
        }
        Opcode::IntPtrConstant => {
            clone = NodeBase::clone_raw_int_ptr_constant((*src).cast_mut::<IntPtrConstant>(), zone).cast();
        }
        Opcode::RootConstant => {
            clone = NodeBase::clone_raw_root_constant((*src).cast_mut::<RootConstant>(), zone).cast();
        }
        Opcode::SmiConstant => {
            clone = NodeBase::clone_raw_smi_constant((*src).cast_mut::<SmiConstant>(), zone).cast();
        }
        Opcode::TaggedIndexConstant => {
            clone = NodeBase::clone_raw_tagged_index_constant((*src).cast_mut::<TaggedIndexConstant>(), zone).cast();
        }
        Opcode::TrustedConstant => {
            clone = NodeBase::clone_raw_trusted_constant((*src).cast_mut::<TrustedConstant>(), zone).cast();
        }
        Opcode::ChangeInt32ToFloat64 => {
            clone = NodeBase::clone_raw_change_int32_to_float64((*src).cast_mut::<ChangeInt32ToFloat64>(), zone).cast();
        }
        Opcode::ChangeInt32ToHoleyFloat64 => {
            clone =
                NodeBase::clone_raw_change_int32_to_holey_float64((*src).cast_mut::<ChangeInt32ToHoleyFloat64>(), zone)
                    .cast();
        }
        Opcode::ChangeIntPtrToFloat64 => {
            clone =
                NodeBase::clone_raw_change_int_ptr_to_float64((*src).cast_mut::<ChangeIntPtrToFloat64>(), zone).cast();
        }
        Opcode::ChangeUint32ToFloat64 => {
            clone =
                NodeBase::clone_raw_change_uint32_to_float64((*src).cast_mut::<ChangeUint32ToFloat64>(), zone).cast();
        }
        Opcode::ChangeUint32ToHoleyFloat64 => {
            clone = NodeBase::clone_raw_change_uint32_to_holey_float64(
                (*src).cast_mut::<ChangeUint32ToHoleyFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::ChangeFloat64ToHoleyFloat64 => {
            clone = NodeBase::clone_raw_change_float64_to_holey_float64(
                (*src).cast_mut::<ChangeFloat64ToHoleyFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedFloat64ToInt32 => {
            clone =
                NodeBase::clone_raw_checked_float64_to_int32((*src).cast_mut::<CheckedFloat64ToInt32>(), zone).cast();
        }
        Opcode::CheckedFloat64ToUint32 => {
            clone =
                NodeBase::clone_raw_checked_float64_to_uint32((*src).cast_mut::<CheckedFloat64ToUint32>(), zone).cast();
        }
        Opcode::CheckedFloat64ToSmiSizedInt32 => {
            clone = NodeBase::clone_raw_checked_float64_to_smi_sized_int32(
                (*src).cast_mut::<CheckedFloat64ToSmiSizedInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {
            clone = NodeBase::clone_raw_checked_holey_float64_to_smi_sized_int32(
                (*src).cast_mut::<CheckedHoleyFloat64ToSmiSizedInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedHoleyFloat64ToInt32 => {
            clone = NodeBase::clone_raw_checked_holey_float64_to_int32(
                (*src).cast_mut::<CheckedHoleyFloat64ToInt32>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedHoleyFloat64ToUint32 => {
            clone = NodeBase::clone_raw_checked_holey_float64_to_uint32(
                (*src).cast_mut::<CheckedHoleyFloat64ToUint32>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedHoleyFloat64ToFloat64 => {
            clone = NodeBase::clone_raw_checked_holey_float64_to_float64(
                (*src).cast_mut::<CheckedHoleyFloat64ToFloat64>(),
                zone,
            )
            .cast();
        }
        Opcode::CheckedInt32ToUint32 => {
            clone = NodeBase::clone_raw_checked_int32_to_uint32((*src).cast_mut::<CheckedInt32ToUint32>(), zone).cast();
        }
        Opcode::CheckedIntPtrToInt32 => {
            clone =
                NodeBase::clone_raw_checked_int_ptr_to_int32((*src).cast_mut::<CheckedIntPtrToInt32>(), zone).cast();
        }
        Opcode::CheckedIntPtrToUint32 => {
            clone =
                NodeBase::clone_raw_checked_int_ptr_to_uint32((*src).cast_mut::<CheckedIntPtrToUint32>(), zone).cast();
        }
        Opcode::CheckedObjectToIndex => {
            clone = NodeBase::clone_raw_checked_object_to_index((*src).cast_mut::<CheckedObjectToIndex>(), zone).cast();
        }
        Opcode::CheckedNumberToInt32 => {
            clone = NodeBase::clone_raw_checked_number_to_int32((*src).cast_mut::<CheckedNumberToInt32>(), zone).cast();
        }
        Opcode::CheckedNumberToFloat64 => {
            clone =
                NodeBase::clone_raw_checked_number_to_float64((*src).cast_mut::<CheckedNumberToFloat64>(), zone).cast();
        }
        Opcode::CheckedSmiSizedInt32 => {
            clone = NodeBase::clone_raw_checked_smi_sized_int32((*src).cast_mut::<CheckedSmiSizedInt32>(), zone).cast();
        }
        Opcode::CheckedSmiTagFloat64 => {
            clone = NodeBase::clone_raw_checked_smi_tag_float64((*src).cast_mut::<CheckedSmiTagFloat64>(), zone).cast();
        }
        Opcode::CheckedSmiTagHoleyFloat64 => {
            clone =
                NodeBase::clone_raw_checked_smi_tag_holey_float64((*src).cast_mut::<CheckedSmiTagHoleyFloat64>(), zone)
                    .cast();
        }
        Opcode::CheckedSmiTagInt32 => {
            clone = NodeBase::clone_raw_checked_smi_tag_int32((*src).cast_mut::<CheckedSmiTagInt32>(), zone).cast();
        }
        Opcode::CheckedSmiTagIntPtr => {
            clone = NodeBase::clone_raw_checked_smi_tag_int_ptr((*src).cast_mut::<CheckedSmiTagIntPtr>(), zone).cast();
        }
        Opcode::CheckedSmiTagUint32 => {
            clone = NodeBase::clone_raw_checked_smi_tag_uint32((*src).cast_mut::<CheckedSmiTagUint32>(), zone).cast();
        }
        Opcode::CheckedSmiUntag => {
            clone = NodeBase::clone_raw_checked_smi_untag((*src).cast_mut::<CheckedSmiUntag>(), zone).cast();
        }
        Opcode::CheckedUint32ToInt32 => {
            clone = NodeBase::clone_raw_checked_uint32_to_int32((*src).cast_mut::<CheckedUint32ToInt32>(), zone).cast();
        }
        Opcode::Float64ToTagged => {
            clone = NodeBase::clone_raw_float64_to_tagged((*src).cast_mut::<Float64ToTagged>(), zone).cast();
        }
        Opcode::HoleyFloat64ToTagged => {
            clone = NodeBase::clone_raw_holey_float64_to_tagged((*src).cast_mut::<HoleyFloat64ToTagged>(), zone).cast();
        }
        Opcode::Int32ToNumber => {
            clone = NodeBase::clone_raw_int32_to_number((*src).cast_mut::<Int32ToNumber>(), zone).cast();
        }
        Opcode::IntPtrToNumber => {
            clone = NodeBase::clone_raw_int_ptr_to_number((*src).cast_mut::<IntPtrToNumber>(), zone).cast();
        }
        Opcode::Uint32ToNumber => {
            clone = NodeBase::clone_raw_uint32_to_number((*src).cast_mut::<Uint32ToNumber>(), zone).cast();
        }
        Opcode::UnsafeFloat64ToInt32 => {
            clone = NodeBase::clone_raw_unsafe_float64_to_int32((*src).cast_mut::<UnsafeFloat64ToInt32>(), zone).cast();
        }
        Opcode::UnsafeHoleyFloat64ToInt32 => {
            clone =
                NodeBase::clone_raw_unsafe_holey_float64_to_int32((*src).cast_mut::<UnsafeHoleyFloat64ToInt32>(), zone)
                    .cast();
        }
        Opcode::UnsafeInt32ToUint32 => {
            clone = NodeBase::clone_raw_unsafe_int32_to_uint32((*src).cast_mut::<UnsafeInt32ToUint32>(), zone).cast();
        }
        Opcode::UnsafeNumberToFloat64 => {
            clone =
                NodeBase::clone_raw_unsafe_number_to_float64((*src).cast_mut::<UnsafeNumberToFloat64>(), zone).cast();
        }
        Opcode::UnsafeSmiTagInt32 => {
            clone = NodeBase::clone_raw_unsafe_smi_tag_int32((*src).cast_mut::<UnsafeSmiTagInt32>(), zone).cast();
        }
        Opcode::UnsafeSmiTagFloat64 => {
            clone = NodeBase::clone_raw_unsafe_smi_tag_float64((*src).cast_mut::<UnsafeSmiTagFloat64>(), zone).cast();
        }
        Opcode::UnsafeSmiTagHoleyFloat64 => {
            clone =
                NodeBase::clone_raw_unsafe_smi_tag_holey_float64((*src).cast_mut::<UnsafeSmiTagHoleyFloat64>(), zone)
                    .cast();
        }
        Opcode::UnsafeSmiTagIntPtr => {
            clone = NodeBase::clone_raw_unsafe_smi_tag_int_ptr((*src).cast_mut::<UnsafeSmiTagIntPtr>(), zone).cast();
        }
        Opcode::UnsafeSmiTagUint32 => {
            clone = NodeBase::clone_raw_unsafe_smi_tag_uint32((*src).cast_mut::<UnsafeSmiTagUint32>(), zone).cast();
        }
        Opcode::UnsafeSmiUntag => {
            clone = NodeBase::clone_raw_unsafe_smi_untag((*src).cast_mut::<UnsafeSmiUntag>(), zone).cast();
        }
        Opcode::Int32BitwiseAnd => {
            clone = NodeBase::clone_raw_int32_bitwise_and((*src).cast_mut::<Int32BitwiseAnd>(), zone).cast();
        }
        Opcode::Int32BitwiseOr => {
            clone = NodeBase::clone_raw_int32_bitwise_or((*src).cast_mut::<Int32BitwiseOr>(), zone).cast();
        }
        Opcode::Int32BitwiseXor => {
            clone = NodeBase::clone_raw_int32_bitwise_xor((*src).cast_mut::<Int32BitwiseXor>(), zone).cast();
        }
        Opcode::Int32ShiftLeft => {
            clone = NodeBase::clone_raw_int32_shift_left((*src).cast_mut::<Int32ShiftLeft>(), zone).cast();
        }
        Opcode::Int32ShiftRight => {
            clone = NodeBase::clone_raw_int32_shift_right((*src).cast_mut::<Int32ShiftRight>(), zone).cast();
        }
        Opcode::Int32ShiftRightLogical => {
            clone =
                NodeBase::clone_raw_int32_shift_right_logical((*src).cast_mut::<Int32ShiftRightLogical>(), zone).cast();
        }
        Opcode::Int32AbsWithOverflow => {
            clone = NodeBase::clone_raw_int32_abs_with_overflow((*src).cast_mut::<Int32AbsWithOverflow>(), zone).cast();
        }
        Opcode::Int32Add => {
            clone = NodeBase::clone_raw_int32_add((*src).cast_mut::<Int32Add>(), zone).cast();
        }
        Opcode::Int32Subtract => {
            clone = NodeBase::clone_raw_int32_subtract((*src).cast_mut::<Int32Subtract>(), zone).cast();
        }
        Opcode::Int32Multiply => {
            clone = NodeBase::clone_raw_int32_multiply((*src).cast_mut::<Int32Multiply>(), zone).cast();
        }
        Opcode::Int32MultiplyOverflownBits => {
            clone = NodeBase::clone_raw_int32_multiply_overflown_bits(
                (*src).cast_mut::<Int32MultiplyOverflownBits>(),
                zone,
            )
            .cast();
        }
        Opcode::Int32Divide => {
            clone = NodeBase::clone_raw_int32_divide((*src).cast_mut::<Int32Divide>(), zone).cast();
        }
        Opcode::Int32Increment => {
            clone = NodeBase::clone_raw_int32_increment((*src).cast_mut::<Int32Increment>(), zone).cast();
        }
        Opcode::Int32Decrement => {
            clone = NodeBase::clone_raw_int32_decrement((*src).cast_mut::<Int32Decrement>(), zone).cast();
        }
        Opcode::Int32AddWithOverflow => {
            clone = NodeBase::clone_raw_int32_add_with_overflow((*src).cast_mut::<Int32AddWithOverflow>(), zone).cast();
        }
        Opcode::Int32SubtractWithOverflow => {
            clone =
                NodeBase::clone_raw_int32_subtract_with_overflow((*src).cast_mut::<Int32SubtractWithOverflow>(), zone)
                    .cast();
        }
        Opcode::Int32MultiplyWithOverflow => {
            clone =
                NodeBase::clone_raw_int32_multiply_with_overflow((*src).cast_mut::<Int32MultiplyWithOverflow>(), zone)
                    .cast();
        }
        Opcode::Int32DivideWithOverflow => {
            clone = NodeBase::clone_raw_int32_divide_with_overflow((*src).cast_mut::<Int32DivideWithOverflow>(), zone)
                .cast();
        }
        Opcode::Int32ModulusWithOverflow => {
            clone =
                NodeBase::clone_raw_int32_modulus_with_overflow((*src).cast_mut::<Int32ModulusWithOverflow>(), zone)
                    .cast();
        }
        Opcode::Int32BitwiseNot => {
            clone = NodeBase::clone_raw_int32_bitwise_not((*src).cast_mut::<Int32BitwiseNot>(), zone).cast();
        }
        Opcode::Int32NegateWithOverflow => {
            clone = NodeBase::clone_raw_int32_negate_with_overflow((*src).cast_mut::<Int32NegateWithOverflow>(), zone)
                .cast();
        }
        Opcode::Int32IncrementWithOverflow => {
            clone = NodeBase::clone_raw_int32_increment_with_overflow(
                (*src).cast_mut::<Int32IncrementWithOverflow>(),
                zone,
            )
            .cast();
        }
        Opcode::Int32DecrementWithOverflow => {
            clone = NodeBase::clone_raw_int32_decrement_with_overflow(
                (*src).cast_mut::<Int32DecrementWithOverflow>(),
                zone,
            )
            .cast();
        }
        Opcode::Int32Compare => {
            clone = NodeBase::clone_raw_int32_compare((*src).cast_mut::<Int32Compare>(), zone).cast();
        }
        Opcode::Int32ToBoolean => {
            clone = NodeBase::clone_raw_int32_to_boolean((*src).cast_mut::<Int32ToBoolean>(), zone).cast();
        }
        Opcode::Float64Abs => {
            clone = NodeBase::clone_raw_float64_abs((*src).cast_mut::<Float64Abs>(), zone).cast();
        }
        Opcode::Float64Add => {
            clone = NodeBase::clone_raw_float64_add((*src).cast_mut::<Float64Add>(), zone).cast();
        }
        Opcode::Float64SpeculateSafeAdd => {
            clone = NodeBase::clone_raw_float64_speculate_safe_add((*src).cast_mut::<Float64SpeculateSafeAdd>(), zone)
                .cast();
        }
        Opcode::Float64Subtract => {
            clone = NodeBase::clone_raw_float64_subtract((*src).cast_mut::<Float64Subtract>(), zone).cast();
        }
        Opcode::Float64Multiply => {
            clone = NodeBase::clone_raw_float64_multiply((*src).cast_mut::<Float64Multiply>(), zone).cast();
        }
        Opcode::Float64Divide => {
            clone = NodeBase::clone_raw_float64_divide((*src).cast_mut::<Float64Divide>(), zone).cast();
        }
        Opcode::Float64Exponentiate => {
            clone = NodeBase::clone_raw_float64_exponentiate((*src).cast_mut::<Float64Exponentiate>(), zone).cast();
        }
        Opcode::Float64Modulus => {
            clone = NodeBase::clone_raw_float64_modulus((*src).cast_mut::<Float64Modulus>(), zone).cast();
        }
        Opcode::Float64Negate => {
            clone = NodeBase::clone_raw_float64_negate((*src).cast_mut::<Float64Negate>(), zone).cast();
        }
        Opcode::Float64Max => {
            clone = NodeBase::clone_raw_float64_max((*src).cast_mut::<Float64Max>(), zone).cast();
        }
        Opcode::Float64Min => {
            clone = NodeBase::clone_raw_float64_min((*src).cast_mut::<Float64Min>(), zone).cast();
        }
        Opcode::Float64RoundToFloat32 => {
            clone =
                NodeBase::clone_raw_float64_round_to_float32((*src).cast_mut::<Float64RoundToFloat32>(), zone).cast();
        }
        Opcode::Float64Round => {
            clone = NodeBase::clone_raw_float64_round((*src).cast_mut::<Float64Round>(), zone).cast();
        }
        Opcode::Float64Compare => {
            clone = NodeBase::clone_raw_float64_compare((*src).cast_mut::<Float64Compare>(), zone).cast();
        }
        Opcode::Float64SameValue => {
            clone = NodeBase::clone_raw_float64_same_value((*src).cast_mut::<Float64SameValue>(), zone).cast();
        }
        Opcode::Float64ToBoolean => {
            clone = NodeBase::clone_raw_float64_to_boolean((*src).cast_mut::<Float64ToBoolean>(), zone).cast();
        }
        Opcode::Float64Ieee754Unary => {
            clone = NodeBase::clone_raw_float64_ieee754_unary((*src).cast_mut::<Float64Ieee754Unary>(), zone).cast();
        }
        Opcode::Float64Ieee754Binary => {
            clone = NodeBase::clone_raw_float64_ieee754_binary((*src).cast_mut::<Float64Ieee754Binary>(), zone).cast();
        }
        Opcode::Float64Sqrt => {
            clone = NodeBase::clone_raw_float64_sqrt((*src).cast_mut::<Float64Sqrt>(), zone).cast();
        }
        Opcode::CheckedSmiIncrement => {
            clone = NodeBase::clone_raw_checked_smi_increment((*src).cast_mut::<CheckedSmiIncrement>(), zone).cast();
        }
        Opcode::CheckedSmiDecrement => {
            clone = NodeBase::clone_raw_checked_smi_decrement((*src).cast_mut::<CheckedSmiDecrement>(), zone).cast();
        }
        Opcode::GenericAdd => {
            clone = NodeBase::clone_raw_generic_add((*src).cast_mut::<GenericAdd>(), zone).cast();
        }
        Opcode::GenericSubtract => {
            clone = NodeBase::clone_raw_generic_subtract((*src).cast_mut::<GenericSubtract>(), zone).cast();
        }
        Opcode::GenericMultiply => {
            clone = NodeBase::clone_raw_generic_multiply((*src).cast_mut::<GenericMultiply>(), zone).cast();
        }
        Opcode::GenericDivide => {
            clone = NodeBase::clone_raw_generic_divide((*src).cast_mut::<GenericDivide>(), zone).cast();
        }
        Opcode::GenericModulus => {
            clone = NodeBase::clone_raw_generic_modulus((*src).cast_mut::<GenericModulus>(), zone).cast();
        }
        Opcode::GenericExponentiate => {
            clone = NodeBase::clone_raw_generic_exponentiate((*src).cast_mut::<GenericExponentiate>(), zone).cast();
        }
        Opcode::GenericBitwiseAnd => {
            clone = NodeBase::clone_raw_generic_bitwise_and((*src).cast_mut::<GenericBitwiseAnd>(), zone).cast();
        }
        Opcode::GenericBitwiseOr => {
            clone = NodeBase::clone_raw_generic_bitwise_or((*src).cast_mut::<GenericBitwiseOr>(), zone).cast();
        }
        Opcode::GenericBitwiseXor => {
            clone = NodeBase::clone_raw_generic_bitwise_xor((*src).cast_mut::<GenericBitwiseXor>(), zone).cast();
        }
        Opcode::GenericShiftLeft => {
            clone = NodeBase::clone_raw_generic_shift_left((*src).cast_mut::<GenericShiftLeft>(), zone).cast();
        }
        Opcode::GenericShiftRight => {
            clone = NodeBase::clone_raw_generic_shift_right((*src).cast_mut::<GenericShiftRight>(), zone).cast();
        }
        Opcode::GenericShiftRightLogical => {
            clone =
                NodeBase::clone_raw_generic_shift_right_logical((*src).cast_mut::<GenericShiftRightLogical>(), zone)
                    .cast();
        }
        Opcode::GenericBitwiseNot => {
            clone = NodeBase::clone_raw_generic_bitwise_not((*src).cast_mut::<GenericBitwiseNot>(), zone).cast();
        }
        Opcode::GenericNegate => {
            clone = NodeBase::clone_raw_generic_negate((*src).cast_mut::<GenericNegate>(), zone).cast();
        }
        Opcode::GenericIncrement => {
            clone = NodeBase::clone_raw_generic_increment((*src).cast_mut::<GenericIncrement>(), zone).cast();
        }
        Opcode::GenericDecrement => {
            clone = NodeBase::clone_raw_generic_decrement((*src).cast_mut::<GenericDecrement>(), zone).cast();
        }
        Opcode::GenericEqual => {
            clone = NodeBase::clone_raw_generic_equal((*src).cast_mut::<GenericEqual>(), zone).cast();
        }
        Opcode::GenericStrictEqual => {
            clone = NodeBase::clone_raw_generic_strict_equal((*src).cast_mut::<GenericStrictEqual>(), zone).cast();
        }
        Opcode::GenericLessThan => {
            clone = NodeBase::clone_raw_generic_less_than((*src).cast_mut::<GenericLessThan>(), zone).cast();
        }
        Opcode::GenericLessThanOrEqual => {
            clone = NodeBase::clone_raw_generic_less_than_or_equal((*src).cast_mut::<GenericLessThanOrEqual>(), zone)
                .cast();
        }
        Opcode::GenericGreaterThan => {
            clone = NodeBase::clone_raw_generic_greater_than((*src).cast_mut::<GenericGreaterThan>(), zone).cast();
        }
        Opcode::GenericGreaterThanOrEqual => {
            clone =
                NodeBase::clone_raw_generic_greater_than_or_equal((*src).cast_mut::<GenericGreaterThanOrEqual>(), zone)
                    .cast();
        }
        Opcode::BigIntBinaryOperation => {
            clone =
                NodeBase::clone_raw_bigint_binary_operation((*src).cast_mut::<BigIntBinaryOperation>(), zone).cast();
        }
        Opcode::BigIntCompare => {
            clone = NodeBase::clone_raw_bigint_compare((*src).cast_mut::<BigIntCompare>(), zone).cast();
        }
        Opcode::BigIntNegate => {
            clone = NodeBase::clone_raw_bigint_negate((*src).cast_mut::<BigIntNegate>(), zone).cast();
        }
        Opcode::BuiltinStringFromCharCode => {
            clone =
                NodeBase::clone_raw_builtin_string_from_char_code((*src).cast_mut::<BuiltinStringFromCharCode>(), zone)
                    .cast();
        }
        Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {
            clone = NodeBase::clone_raw_builtin_string_prototype_char_code_or_code_point_at(
                (*src).cast_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>(),
                zone,
            )
            .cast();
        }
        Opcode::CreateFastArrayElements => {
            clone = NodeBase::clone_raw_create_fast_array_elements((*src).cast_mut::<CreateFastArrayElements>(), zone)
                .cast();
        }
        Opcode::NewConsString => {
            clone = NodeBase::clone_raw_new_cons_string((*src).cast_mut::<NewConsString>(), zone).cast();
        }
        Opcode::MapPrototypeGet => {
            clone = NodeBase::clone_raw_map_prototype_get((*src).cast_mut::<MapPrototypeGet>(), zone).cast();
        }
        Opcode::MapPrototypeGetInt32Key => {
            clone = NodeBase::clone_raw_map_prototype_get_int32_key((*src).cast_mut::<MapPrototypeGetInt32Key>(), zone)
                .cast();
        }
        Opcode::SetPrototypeHas => {
            clone = NodeBase::clone_raw_set_prototype_has((*src).cast_mut::<SetPrototypeHas>(), zone).cast();
        }
        Opcode::WeakMapPrototypeGet => {
            clone = NodeBase::clone_raw_weak_map_prototype_get((*src).cast_mut::<WeakMapPrototypeGet>(), zone).cast();
        }
        Opcode::ObjectIsArray => {
            clone = NodeBase::clone_raw_object_is_array((*src).cast_mut::<ObjectIsArray>(), zone).cast();
        }
        Opcode::ProcessWasmArgument => {
            clone = NodeBase::clone_raw_process_wasm_argument((*src).cast_mut::<ProcessWasmArgument>(), zone).cast();
        }
        _ => {}
    }
    check_not_null!(clone, c"(clone) != nullptr");
    // Wire inputs: read each input from `src`, remap, set on clone. A src input
    // can be null (a dead node whose inputs were cleared without shrinking
    // input_count); clone_raw already nulled the clone's input slots and set_input
    // DCHECKs non-null, so leave those slots null.
    rt::dcheck!(NodeBase::input_count(&*clone) == NodeBase::input_count(&*src));
    let mut i: i32 = 0;
    while i < clone.input_count() {
        'next: {
            let in_ = src.input_mut(i).node();
            if in_.is_null() {
                break 'next;
            }
            clone.set_input(i, remap(vmap, in_));
        }
        i += 1;
    }
    // Patch eager/lazy deopt info: clone the deopt frame chain.
    remap_cloned_deopt_info(src.cast(), clone.cast(), vmap, zone);
    clone
}

/// Returns true if the node is safe to omit from the peeled iteration.
/// These nodes (loop-interrupt + OSR triggers) are only meaningful at the
/// loop's back-edge and produce no value used elsewhere.
pub unsafe fn is_skippable_in_peel(node: Ptr<Node>) -> bool {
    node.is::<{ NodeBase::OPCODE_OF_HANDLE_NO_HEAP_WRITES_INTERRUPT as u16 }>()
        || node.is::<{ NodeBase::OPCODE_OF_REDUCE_INTERRUPT_BUDGET_FOR_LOOP as u16 }>()
}

/// TODO(victorgomes): This might be too conservative. To investigate.
/// Returns true if cloning `node` would corrupt graph-level bookkeeping that
/// the peeler cannot replicate (escape/elide maps for allocations, context
/// allocation tracking, etc.). Conservative; opcodes get added here as their
/// side tables are understood.
pub unsafe fn node_has_untrackable_side_state(node: Ptr<Node>) -> bool {
    match node.opcode() {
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
pub unsafe fn rewire_deopt_frame_phi_refs_eager_deopt_info(
    info: Ptr<EagerDeoptInfo>,
    replacements: Ptr<ZoneAbslFlatHashMapPhi>,
) {
    info.for_each_input::<Ptr<ValueNode>>(move |slot: Ptr<Ptr<ValueNode>>| {
        let phi = (*slot).try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if phi.is_null() {
            return;
        }
        let it = RawHashSetPhiFlatHashMapPolicy::find::<Ptr<Phi>, map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
            &*replacements,
            phi.p(),
        );
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetPhiFlatHashMapPolicy::end::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(&*replacements)),
        ) {
            return;
        }
        *slot.m() = it.arrow().second.cast();
        phi.cast::<ValueNode>().remove_use();
        (*slot).add_use();
    });
}

pub unsafe fn rewire_deopt_frame_phi_refs_lazy_deopt_info(
    info: Ptr<LazyDeoptInfo>,
    replacements: Ptr<ZoneAbslFlatHashMapPhi>,
) {
    info.for_each_input::<Ptr<ValueNode>>(move |slot: Ptr<Ptr<ValueNode>>| {
        let phi = (*slot).try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if phi.is_null() {
            return;
        }
        let it = RawHashSetPhiFlatHashMapPolicy::find::<Ptr<Phi>, map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
            &*replacements,
            phi.p(),
        );
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetPhiFlatHashMapPolicy::end::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(&*replacements)),
        ) {
            return;
        }
        *slot.m() = it.arrow().second.cast();
        phi.cast::<ValueNode>().remove_use();
        (*slot).add_use();
    });
}

/// Rewrites a node's input references that match the replacements map.
pub unsafe fn rewire_node_inputs(node: Ptr<NodeBase>, replacements: Ptr<ZoneAbslFlatHashMapPhi>) {
    let mut i: i32 = 0;
    while i < node.input_count() {
        'next: {
            let in_ = node.input_mut(i).node();
            if in_.is_null() {
                break 'next;
            }
            let in_phi = in_.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
            if !in_phi.is_null() {
                let it = RawHashSetPhiFlatHashMapPolicy::find::<Ptr<Phi>, map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
                    &*replacements,
                    in_phi.p(),
                );
                if ne_const_iterator(
                    it.p(),
                    Ptr::to(&mut RawHashSetPhiFlatHashMapPolicy::end::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(
                        &*replacements,
                    )),
                ) {
                    node.change_input(i, it.arrow().second.cast());
                }
            }
        }
        i += 1;
    }
}

/// Rewrites every successor target of `control` from `from` to `to` in place.
/// Returns the number of edges retargeted.
pub unsafe fn retarget_control_successors(control: Ptr<ControlNode>, from: Ptr<BasicBlock>, to: Ptr<BasicBlock>) {
    let uc = control.try_cast_mut_unconditional_control_node();
    if !uc.is_null() {
        if uc.target() == from {
            uc.set_target(to);
        }
    } else {
        let br = control.try_cast_mut_branch_control_node();
        if !br.is_null() {
            if br.if_true() == from {
                br.set_if_true(to);
            }
            if br.if_false() == from {
                br.set_if_false(to);
            }
        } else {
            let sw = control.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
            if !sw.is_null() {
                let mut i: i32 = 0;
                while i < sw.size() {
                    if sw.targets().offset(i as isize).block_ptr() == from {
                        sw.targets().offset(i as isize).set_block_ptr(to);
                    }
                    i += 1;
                }
                if sw.has_fallthrough() && sw.fallthrough() == from {
                    sw.set_fallthrough(to);
                }
            }
        }
    }
}

impl MaglevLoopPeeler {
    /// Matches each recorded peelable loop (identified during graph building by its
    /// owning compilation unit and loop-header bytecode offset) to its loop-header
    /// BasicBlock in the final, post-inlining graph, caching it in info.header.
    pub unsafe fn resolve_loop_header(&self) {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if !block.is_loop() {
                continue;
            }
            if !block.is_dead() && !block.state().is_resumable_loop() {
                self.loop_headers.push_back_copy(block.p());
            }
            let header_offset = loop_header_bytecode_offset(block);
            let unit = block.state().unit();
            let it = find_if(
                self.graph.peelable_loops().begin_mut(),
                self.graph.peelable_loops().end_mut(),
                move |info: Ptr<MaglevLoopPeelInfo>| info.unit == unit && info.loop_header_offset == header_offset,
            );
            if it != self.graph.peelable_loops().end_mut() {
                it.m().header = block;
            }
        }
    }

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
    pub unsafe fn build_loop_info(&self, ret: Ptr<OptionalLoopInfo>, header: Ptr<BasicBlock>) {
        let header_offset = loop_header_bytecode_offset(header);
        // resolve_loop_header only tags loop blocks, and Run() rejects dead headers.
        rt::dcheck!(header.is_loop());
        rt::dcheck!(!header.state().is_resumable_loop());
        rt::dcheck!(!header.state().is_unmerged_loop());
        rt::dcheck!(header.predecessor_count() == 2);
        rt::object!(loop_ = MaglevLoopPeelerLoopInfo::construct(self.zone()));
        loop_.m().preheader = header.forward_predecessor();
        let backedge = header.backedge_predecessor();
        // With predecessor_count == 2 and a fully-merged loop, both slots are set.
        rt::dcheck!(!backedge.is_null());
        rt::dcheck!(!loop_.preheader.is_null());
        // backedge_predecessor() is the last predecessor, the back-edge by
        // construction, so its control is a JumpLoop.
        // DCHECK(backedge->control_node()->Is<JumpLoop>());
        // Walk RPO from header to backedge inclusive. For a reducible innermost
        // loop, body == RPO[header..backedge]. Build body and body_set in one
        // pass; bail on nested loops and irreducible entry blocks. After the
        // walk, body.front() == header and body.back() == backedge.
        let mut it =
            find::<_, _, *mut BasicBlock>(self.graph.blocks().begin_mut(), self.graph.blocks().end_mut(), header.p());
        // DCHECK_NE(it, graph->blocks().end());
        rt::dcheck!(*it == header);
        loop_.body.push_back_copy(header.p());
        RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::insert_value(&loop_.body_set, header.p());
        if header == backedge {
            trace_peel_skip!(
                self,
                Ptr::new(rt::literal(b"@\0")),
                header_offset,
                Ptr::new(rt::literal(b": skip (infinite loop)\0"))
            );
            *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
            return;
        }
        it = it.add(1); // Skip header.
        loop {
            // DCHECK_NE(it, graph->blocks().end());
            let b = *it;
            if b.is_loop() {
                trace_peel_skip!(
                    self,
                    Ptr::new(rt::literal(b"@\0")),
                    header_offset,
                    Ptr::new(rt::literal(b": skip (not innermost)\0"))
                );
                *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
                return;
            }
            // Reducible-entry: for a reducible loop, every predecessor of a
            // non-header body block is itself a body block at an earlier RPO
            // position — i.e., already in body_set. In Maglev an irreducible entry
            // only comes from resumable generators, which we already skip.
            // DCHECK(b->ForAllPredecessors([&](BasicBlock* p) { return loop.body_set.contains(p); }));
            loop_.body.push_back_copy(b.p());
            RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::insert_value(&loop_.body_set, b.p());
            let is = *it != backedge;
            it = it.add(1);
            if !is {
                break;
            }
        }
        // Classify out-of-body successor edges and collect exit edges.
        for b in rt::values(loop_.body.begin_mut(), loop_.body.end_mut()) {
            // TODO(victorgomes): support a catch block inside the loop body; its
            // exception merge state needs cloning support in clone_body_subgraph.
            if b.has_state() && b.state().is_exception_handler() {
                if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                        .shl_2(TraceColor::DarkRed)
                        .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                        .shl(header_offset)
                        .shl_i8::<34>(Ptr::new(rt::literal(b": skip (catch block in loop body)\0")));
                }
                *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
                return;
            }
            // For each successor outside the body, record an ExitEdge.
            // If the exit edge is already an edge split, then the original iteration
            // has to funnel through the PEM after peeling. So instead of later
            // inserting a second edge-split, walk past the existing one to the real
            // downstream target and absorb it as `original_es` (its Jump gets
            // retargeted to the PEM in wire_exit_control).
            b.for_each_successor(move |succ: Ptr<BasicBlock>| {
                if RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::contains::<Ptr<BasicBlock>, Ptr<BasicBlock>>(
                    &loop_.body_set,
                    succ.p(),
                ) {
                    return;
                }
                let mut edge = ExitEdge::new();
                edge.src = b;
                if succ.is_edge_split_block() {
                    edge.original_es = succ;
                    edge.target = (*succ.control_node()).cast_mut::<Jump>().target();
                } else {
                    edge.original_es = Ptr::null();
                    edge.target = succ;
                }
                if edge.target.has_state() && edge.target.is_merge_block() {
                    // Record the exit's slot in the merge target's predecessor array:
                    // rewire_loop_connections anchors the PEM at the lowest such slot and
                    // removes the others; build_peel_exit_merge folds it into pem_pred_id.
                    let immediate_pred: Ptr<BasicBlock> =
                        if !edge.original_es.is_null() { edge.original_es } else { b };
                    let predecessor_id = edge.target.get_predecessor_index(immediate_pred);
                    rt::dcheck!(predecessor_id >= 0);
                    edge.predecessor_id = predecessor_id;
                } else {
                    edge.predecessor_id = -1;
                }
                loop_.exits.push_back_copy(edge.p());
            });
        }
        // A loop with no exit edges never leaves via a forward edge: either a truly
        // infinite loop (e.g. `while (true)` with no break/return), or a loop whose
        // only way out is terminal control (return/throw/deopt, which isn't a
        // successor edge leaving the body).
        if loop_.exits.empty() {
            trace_peel_skip!(
                self,
                Ptr::new(rt::literal(b"@\0")),
                header_offset,
                Ptr::new(rt::literal(b": skip (no exit edges)\0"))
            );
            *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
            return;
        }
        // TODO(victorgomes): we only support exits whose target has no phi nodes,
        // and all no-phi exits must share the same downstream target. A
        // phi-bearing target or multiple distinct no-phi targets would each
        // require their own PEM with its own header-phi → pem-phi map, which
        // makes the downstream rewire walk ambiguous.
        // loop.exits is non-empty (checked above), so seed from the first target and
        // require every exit to share it.
        for e in rt::each(loop_.exits.begin_mut(), loop_.exits.end_mut()) {
            if e.target.has_phi() {
                if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                        .shl_2(TraceColor::DarkRed)
                        .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                        .shl(header_offset)
                        .shl_i8::<30>(Ptr::new(rt::literal(b": skip (exit target has phis)\0")));
                }
                *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
                return;
            }
            if loop_.exits.front_mut().target != e.target {
                if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                        .shl_2(TraceColor::DarkRed)
                        .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                        .shl(header_offset)
                        .shl_i8::<47>(Ptr::new(rt::literal(b": skip (multiple distinct no-phi exit targets)\0")));
                }
                *ret.m() = OptionalLoopInfo::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(loop_);
    }

    pub unsafe fn is_cloneable(&self, loop_: Ptr<MaglevLoopPeelerLoopInfo>) -> bool {
        let header_offset = loop_header_bytecode_offset(loop_.header());
        // DCHECK(!loop.preheader->control_node()->Is<BranchControlNode>() &&
        //     !loop.preheader->control_node()->Is<Switch>());
        // DCHECK(loop.preheader->control_node()->Is<Jump>() || loop.preheader->control_node()->Is<CheckpointedJump>());
        // Collect every value defined in the loop body so the walk further below can
        // reject any body value that is used outside the body (peeling would break
        // its dominance on the body-skipped path), and so peel_loop can prune them
        // from other loops' saved backedge KNAs.
        // DCHECK(loop.body_values.empty());
        for block in rt::values(loop_.body.begin_mut(), loop_.body.end_mut()) {
            if !block.is_loop() && block.has_phi() {
                let range = block.phis();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while !begin.eq(end) {
                    let phi = *begin.deref();
                    RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_value_phi(&loop_.body_values, phi.p());
                    begin.inc();
                }
            }
            let range = block.nodes();
            for node in rt::values(range.begin_mut(), range.end_mut()) {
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
                if node.properties().can_throw() {
                    let info = node.exception_handler_info_mut();
                    if info.has_exception_handler() && !info.should_lazy_deopt() {
                        if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                            rt::object!(t = TraceLogger::construct(self.tracer));
                            t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                                .shl_2(TraceColor::DarkRed)
                                .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                                .shl(header_offset)
                                .shl_i8::<46>(Ptr::new(rt::literal(b": skip (throwable node with live catch block \0")))
                                .shl_3(opcode_to_string(node.opcode()))
                                .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
                        }
                        return false;
                    }
                }
                if node_has_untrackable_side_state(node) {
                    if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                            .shl_2(TraceColor::DarkRed)
                            .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                            .shl(header_offset)
                            .shl_i8::<26>(Ptr::new(rt::literal(b": skip (uncloneable node \0")))
                            .shl_3(opcode_to_string(node.opcode()))
                            .shl_i8::<24>(Ptr::new(rt::literal(b"untrackable side state)\0")));
                    }
                    return false;
                }
                let v = node.try_cast_mut_value_node();
                if !v.is_null() {
                    RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_value(&loop_.body_values, v.p());
                }
            }
            let control = block.control_node();
            // DCHECK(control->Is<JumpLoop>());
            if block != loop_.backedge() {
                if control.is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>() {
                    // TODO(victorgomes): Support Switch control nodes in loop peeling.
                    if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                            .shl_2(TraceColor::DarkRed)
                            .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                            .shl(header_offset)
                            .shl_i8::<41>(Ptr::new(rt::literal(b": skip (unsupported switch control node)\0")));
                    }
                    return false;
                }
                if control.is::<{ NodeBase::OPCODE_OF_THROW as u16 }>()
                    && control.exception_handler_info_mut().has_exception_handler()
                    && !control.exception_handler_info_mut().should_lazy_deopt()
                {
                    // TODO(victorgomes): Support live catch blocks.
                    if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                            .shl_2(TraceColor::DarkRed)
                            .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                            .shl(header_offset)
                            .shl_i8::<49>(Ptr::new(rt::literal(b": skip (unsupported throw with live catch block)\0")));
                    }
                    return false;
                }
                // This is not the backedge, and the loop is innermost.
                // DCHECK(!control->Is<JumpLoop>());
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
        if RawHashSetValueNodeValueNodeFlatHashSetPolicy::empty(&loop_.body_values) {
            return true;
        }
        let is_body_value = move |in_: Ptr<ValueNode>| -> bool {
            if in_.is_null() {
                return false;
            }
            RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
                &loop_.body_values,
                in_.p(),
            ) || RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
                &loop_.body_values,
                Ptr::to(&mut in_.unwrap_identities_and_phis()),
            )
        };
        let range = self.graph.blocks();
        for b in rt::values(range.begin_mut(), range.end_mut()) {
            rt::dcheck!(!b.is_null());
            if RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::contains::<Ptr<BasicBlock>, Ptr<BasicBlock>>(
                &loop_.body_set,
                b.p(),
            ) {
                continue;
            }
            if b.is_dead() {
                continue;
            }
            let mut uses_body_value = false;
            b.for_each_node_and_control({
                let uses_body_value = uses_body_value.p();
                move |n: Ptr<NodeBase>| {
                    let mut i: i32 = 0;
                    while i < n.input_count() {
                        if is_body_value(n.input_mut(i).node()) {
                            *uses_body_value.m() = true;
                        }
                        i += 1;
                    }
                    // Deopt frames also reference body values; a downstream frame-state
                    // reference to a body value breaks dominance on the body-skipped path
                    // just like a regular input would.
                    if n.properties().has_eager_deopt_info() {
                        n.eager_deopt_info_mut().for_each_input::<ValueNode>(move |slot: Ptr<ValueNode>| {
                            if is_body_value(slot) {
                                *uses_body_value.m() = true;
                            }
                        });
                    }
                    if n.properties().can_lazy_deopt() {
                        n.lazy_deopt_info_mut().for_each_input::<ValueNode>(move |slot: Ptr<ValueNode>| {
                            if is_body_value(slot) {
                                *uses_body_value.m() = true;
                            }
                        });
                    }
                }
            });
            if uses_body_value {
                if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                        .shl_2(TraceColor::DarkRed)
                        .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                        .shl(header_offset)
                        .shl_i8::<36>(Ptr::new(rt::literal(b": skip (body value used downstream)\0")));
                }
                return false;
            }
        }
        true
    }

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
    pub unsafe fn peel_loop(&self, loop_: Ptr<MaglevLoopPeelerLoopInfo>) {
        rt::object!(ctx = PeelContext::construct(loop_, self.zone()));
        self.clone_body_subgraph(ctx);
        self.build_peel_exit_merge(ctx);
        self.wire_exit_control(ctx);
        self.clone_loop_body_control(ctx);
        self.rewire_downstream_phi_refs(ctx);
        self.retarget_original_loop_exits(ctx);
        self.rewire_loop_connections(ctx);
        self.splice_peeled_blocks(ctx);
        if self.graph.may_have_unreachable_blocks() {
            self.graph.remove_unreachable_blocks();
        }
        let begin = RawHashSetValueNodeValueNodeFlatHashSetPolicy::begin::<Ptr<ValueNode>>(&loop_.body_values);
        let end = RawHashSetValueNodeValueNodeFlatHashSetPolicy::end::<Ptr<ValueNode>>(&loop_.body_values);
        while ne_const_iterator(begin.p(), end.p()) {
            let mut v = *begin.deref();
            RawHashSetBasicBlockValueNode::emplace::<Ptr<BasicBlock>, ()>(
                &self.peeled_body_values,
                v.p(),
                Ptr::to(&mut loop_.header()),
            );
            begin.inc();
        }
        loop_.header().state().set_is_loop_with_peeled_iteration();
        if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                .shl_2(TraceColor::DarkGreen)
                .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                .shl(loop_header_bytecode_offset(loop_.header()))
                .shl_i8::<16>(Ptr::new(rt::literal(b": peeled (body=\0")))
                .shl(loop_.body.size())
                .shl_i8::<18>(Ptr::new(rt::literal(b" block(s), exits=\0")))
                .shl(loop_.exits.size());
        }
    }

    /// Allocate one cloned BB per body block, then clone internal merge-block phis
    /// and non-control nodes. Populates ctx.block_map and ctx.value_map (with header
    /// phis pre-seeded to their pre-header inputs).
    pub unsafe fn clone_body_subgraph(&self, ctx: Ptr<PeelContext>) {
        // Header phis resolve to their pre-header input.
        if ctx.loop_.header().has_phi() {
            let range = ctx.loop_.header().phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let mut phi = *begin.deref();
                *raw_hash_map::<RawHashSetValueNodeValueNodeFlatHashMapPolicy>::index::<
                    Ptr<Phi>,
                    Ptr<ValueNode>,
                    Ptr<ValueNode>,
                    RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode,
                    Ptr<Ptr<Phi>>,
                >(&ctx.value_map, phi.p())
                .m() = phi.forward_edge();
                begin.inc();
            }
        }
        // Allocate one cloned block per body block, in RPO order.
        for mut block in rt::values(ctx.loop_.body.begin(), ctx.loop_.body.end()) {
            if block == ctx.loop_.header() {
                let preds = self.zone().allocate_array::<Ptr<BasicBlock>>(1);
                *preds.add(0).m() = ctx.loop_.preheader;
                let state =
                    MergePointInterpreterFrameState::new_for_peel(block.state().unit(), block.state(), preds, 1);
                let cloned_block = self.zone().make(BasicBlock::new(state, self.zone()));
                *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(block.p()).m() = cloned_block;
            } else if block.is_merge_block() {
                let predecessor_count = block.predecessor_count();
                let preds = self.zone().allocate_array::<Ptr<BasicBlock>>(predecessor_count as usize);
                for i in 0..predecessor_count {
                    *preds.offset(i as isize).m() =
                        *ctx.block_map.at_mut::<Ptr<BasicBlock>>(Ptr::to(&mut block.predecessor_at(i)));
                }
                let state = MergePointInterpreterFrameState::new_for_peel(
                    block.state().unit(),
                    block.state(),
                    preds,
                    predecessor_count,
                );
                *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(block.p()).m() = self.zone().make(BasicBlock::new(state, self.zone()));
            } else {
                // kOther or EDGE_SPLIT: single predecessor.
                let cloned_block = self.zone().make(BasicBlock::new(/* state */ Ptr::null(), self.zone()));
                let pred = block.predecessor();
                rt::dcheck!(!pred.is_null());
                cloned_block.set_predecessor(*ctx.block_map.at_mut::<Ptr<BasicBlock>>(pred.p()));
                *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(block.p()).m() = cloned_block;
            }
        }
        // Clone nodes per block.
        for mut block in rt::values(ctx.loop_.body.begin(), ctx.loop_.body.end()) {
            let dst_block = *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(block.p());
            // Clone phis at internal merge blocks.
            if block != ctx.loop_.header() && block.has_phi() {
                let range = block.phis();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while !begin.eq(end) {
                    let mut phi = *begin.deref();
                    rt::dcheck!(!phi.is_exception_phi());
                    let input_count = phi.input_count();
                    let clone_phi = NodeBase::make_usize_with_3_args::<
                        Phi,
                        Ptr<MergePointInterpreterFrameState>,
                        Register,
                        NodeType,
                        _,
                        _,
                        _,
                    >(
                        self.zone(),
                        input_count as usize,
                        Ptr::to(&mut dst_block.state()),
                        Ptr::to(&mut phi.owner()),
                        Ptr::to(&mut phi.type_()),
                    );
                    for i in 0..input_count {
                        clone_phi.set_input(i, remap(ctx.value_map.p(), phi.input_mut(i).node()));
                    }
                    (*dst_block.state().phis()).add(clone_phi);
                    *raw_hash_map::<RawHashSetValueNodeValueNodeFlatHashMapPolicy>::index::<
                        Ptr<Phi>,
                        Ptr<ValueNode>,
                        Ptr<ValueNode>,
                        RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode,
                        Ptr<Ptr<Phi>>,
                    >(&ctx.value_map, phi.p())
                    .m() = clone_phi.cast();
                    register_cloned_node(self.graph, clone_phi.base.base.p(), phi.base.base.p());
                    begin.inc();
                }
            }
            dst_block.nodes().reserve(block.nodes().size());
            let range = block.nodes();
            for node in rt::each(range.begin_mut(), range.end_mut()) {
                if (*node).is_null() {
                    continue;
                }
                // This loop is being peeled now. A %AssertPeeled marker asserts exactly
                // that, so drop it from the original body (so it never reaches the
                // Turbolev backend) and don't clone it into the peeled iteration. A
                // %AssertNotPeeled marker asserts the opposite, so peeling violates it.
                let assert_peeled =
                    (*node).try_cast_mut::<AssertPeeled, { NodeBase::OPCODE_OF_ASSERT_PEELED as u16 }>();
                if !assert_peeled.is_null() {
                    if !assert_peeled.expect_peeled() {
                        fatal!(c"%%AssertNotPeeled: loop was peeled");
                    }
                    *node.m() = Ptr::null();
                    continue;
                }
                if is_skippable_in_peel(*node) {
                    continue;
                }
                // Don't clone Identity nodes; fold each one away by mapping it to its
                // underlying value. That value may itself be defined earlier in the body
                // and thus already cloned, so Remap it to the clone (Remap leaves
                // loop-invariant values unchanged).
                if (*node).is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    let mut identity = (*(*node)).cast_mut::<ValueNode>();
                    *raw_hash_map::<RawHashSetValueNodeValueNodeFlatHashMapPolicy>::index::<
                        Ptr<ValueNode>,
                        Ptr<ValueNode>,
                        Ptr<ValueNode>,
                        RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode,
                        Ptr<Ptr<ValueNode>>,
                    >(&ctx.value_map, identity.p())
                    .m() = remap(ctx.value_map.p(), identity.unwrap_identities_mut());
                    continue;
                }
                let cloned = clone_node_with_remap(*node, ctx.value_map.p(), self.zone());
                cloned.set_owner(dst_block);
                remap_cloned_exception_handler_info((*node).cast(), cloned.cast());
                dst_block.nodes().push_back_copy(cloned.p());
                let vn = cloned.try_cast_mut_value_node();
                if !vn.is_null() {
                    *raw_hash_map::<RawHashSetValueNodeValueNodeFlatHashMapPolicy>::index::<
                        Ptr<ValueNode>,
                        Ptr<ValueNode>,
                        Ptr<ValueNode>,
                        RawHashSetIteratorValueNodeFlatHashMapPolicyValueNode,
                        Ptr<ValueNode>,
                    >(&ctx.value_map, Ptr::to(&mut (*(*node)).cast_mut::<ValueNode>()))
                    .m() = vn;
                }
                register_cloned_node(self.graph, cloned.cast(), (*node).cast());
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
    pub unsafe fn build_peel_exit_merge(&self, ctx: Ptr<PeelContext>) {
        // Allocate cloned_es / original_es per exit and classify the original side.
        let mut i: usize = 0;
        while i < ctx.loop_.exits.size() {
            'next: {
                let exit_edge = ctx.loop_.exits.index(i);
                let cloned_src = *ctx.block_map.index_flat_hash_map_policy::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock>(exit_edge.src.p());
                let src_is_branch = exit_edge.src.control_node().is_branch_control_node();
                let splits = ctx.exit_edge_splits.index_mut(i);
                if !src_is_branch {
                    // Jump source: no edge split; the original Jump retargets to the PEM.
                    splits.m().kind = OriginalSplitKind::None;
                    break 'next;
                }
                splits.m().cloned_es = self.zone().make(BasicBlock::new(/* state */ Ptr::null(), self.zone()));
                splits.cloned_es.set_predecessor(cloned_src);
                if !exit_edge.original_es.is_null() {
                    // Absorb the pre-existing EDGE_SPLIT on the original side.
                    splits.m().kind = OriginalSplitKind::Existing;
                    splits.m().original_es = exit_edge.original_es;
                } else {
                    // The Branch's exit-side targets a single-predecessor block (split-edge
                    // form inserts no EDGE_SPLIT there). Allocate one, because the post-peel
                    // PEM is a merge that the original Branch now feeds. (A non-merge target
                    // has a single predecessor inherently; a merge target must have exactly
                    // one, else split-edge form would have inserted a EDGE_SPLIT.)
                    rt::dcheck!(!exit_edge.target.has_state() || exit_edge.target.predecessor_count() == 1);
                    splits.m().kind = OriginalSplitKind::New;
                    splits.m().original_es =
                        self.zone().make(BasicBlock::new(/* state */ Ptr::null(), self.zone()));
                    splits.original_es.set_predecessor(exit_edge.src);
                }
            }
            i += 1;
        }
        // Initialize the single exit target. build_loop_info guarantees
        // at least one exit, every exit's target is no-phi, and all share the
        // same target.
        // DCHECK(!ctx.loop.exits.empty());
        ctx.m().exit_target = ctx.loop_.exits.index(0).target;
        // Build the PEM with header-phi-mirror phis.
        let exit_edge_count = ctx.loop_.exits.size() as i32;
        let pem_preds = self.zone().allocate_array::<Ptr<BasicBlock>>(2i32.wrapping_mul(exit_edge_count) as usize);
        // The PEM's predecessors alternate per exit: slot 2*idx is the peeled side,
        // 2*idx+1 the original side. pem_pred_id tracks the lowest slot the exits
        // occupy in a (merge) exit target; that becomes the PEM's anchor slot.
        let mut pem_pred_id: i32 = i32::MAX;
        for idx in 0..exit_edge_count {
            let exit_edge = ctx.loop_.exits.index(idx as usize);
            let exit_splits = ctx.exit_edge_splits.index_mut(idx as usize);
            if matches!(exit_splits.kind, OriginalSplitKind::None) {
                rt::dcheck!(exit_splits.cloned_es.is_null());
                rt::dcheck!(exit_splits.original_es.is_null());
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize).m() = *ctx.block_map.index_flat_hash_map_policy::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock>(exit_edge.src.p());
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize).m() = exit_edge.src;
            } else {
                rt::dcheck!(!exit_splits.cloned_es.is_null());
                rt::dcheck!(!exit_splits.original_es.is_null());
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize).m() = exit_splits.cloned_es;
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize).m() = exit_splits.original_es;
            }
            if exit_edge.predecessor_id >= 0 {
                pem_pred_id = pem_pred_id.min(exit_edge.predecessor_id);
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
            ctx.loop_.header().state().unit(),
            ctx.loop_.header().state(),
            pem_preds,
            2i32.wrapping_mul(exit_edge_count),
        );
        ctx.m().pem = self.zone().make(BasicBlock::new(pem_state, self.zone()));
        rt::dcheck!(!ctx.exit_target.has_state() || pem_pred_id != i32::MAX);
        ctx.m().pem_pred_id = if ctx.exit_target.has_state() { pem_pred_id } else { 0 };
        if ctx.loop_.header().has_phi() {
            let range = ctx.loop_.header().phis();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let mut phi = *begin.deref();
                rt::dcheck!(!phi.is_exception_phi());
                // The peeled-path value of a header phi is its pre-header input — exactly
                // what clone_body_subgraph seeds into value_map for the header phis.
                rt::dcheck!(remap(ctx.value_map.p(), phi.cast()) == phi.forward_edge());
                let pem_phi = NodeBase::make_usize_with_3_args::<
                    Phi,
                    Ptr<Ptr<MergePointInterpreterFrameState>>,
                    Register,
                    NodeType,
                    _,
                    _,
                    _,
                >(
                    self.zone(),
                    2i32.wrapping_mul(exit_edge_count) as usize,
                    pem_state.p(),
                    Ptr::to(&mut phi.owner()),
                    Ptr::to(&mut phi.type_()),
                );
                for idx in 0..exit_edge_count {
                    pem_phi.set_input(2i32.wrapping_mul(idx), phi.forward_edge());
                    pem_phi.set_input(2i32.wrapping_mul(idx).wrapping_add(1), phi.cast());
                }
                (*pem_state.phis()).add(pem_phi);
                register_if_labelled(self.graph, pem_phi.base.base.p());
                *raw_hash_map::<RawHashSetPhiFlatHashMapPolicy>::index::<
                    Ptr<Phi>,
                    Ptr<Phi>,
                    Ptr<Phi>,
                    RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqPhi,
                    Ptr<Ptr<Phi>>,
                >(&ctx.header_phi_to_pem_phi, phi.p())
                .m() = pem_phi;
                begin.inc();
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
    pub unsafe fn wire_exit_control(&self, ctx: Ptr<PeelContext>) {
        let build_jump = move |from: Ptr<BasicBlock>, to: Ptr<BasicBlock>, predecessor_id: i32| -> Ptr<Jump> {
            let mut ref_ = self.zone().make(BasicBlockRef::new());
            let jmp = NodeBase::make_usize_with_arg_jump(self.zone(), 0, ref_.p());
            ref_.bind(to);
            jmp.set_owner(from);
            jmp.set_predecessor_id(predecessor_id);
            from.set_control_node(jmp.base.base.base.base.base.p());
            register_if_labelled(self.graph, jmp.base.base.base.base.base.base.p());
            jmp
        };
        // Wire the per-exit edge-splits into the PEM. Predecessor slots alternate:
        // the peeled side at 2*i, the original side at 2*i + 1. kNone (Jump source)
        // has no edge split here; its original Jump is retargeted to the PEM in
        // retarget_original_loop_exits.
        let mut i: usize = 0;
        while i < ctx.loop_.exits.size() {
            'next: {
                let exit_edge = ctx.loop_.exits.index(i);
                let exit_splits = ctx.exit_edge_splits.index_mut(i);
                rt::dcheck!(!ctx.pem.is_null());
                if matches!(exit_splits.kind, OriginalSplitKind::None) {
                    break 'next;
                }
                let peeled_slot: i32 = 2i32.wrapping_mul(i as i32);
                let cloned_src = *ctx.block_map.index_flat_hash_map_policy::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock>(exit_edge.src.p());
                rt::dcheck!(!exit_splits.cloned_es.is_null());
                rt::dcheck!(!exit_splits.original_es.is_null());
                // Peeled side: cloned_es -> PEM at peeled_slot.
                build_jump(exit_splits.cloned_es, ctx.pem, peeled_slot);
                exit_splits.cloned_es.set_edge_split_block(cloned_src);
                // Original side: original_es -> PEM at peeled_slot + 1. For a freshly
                // allocated split (New) emit the Jump now; for an absorbed existing
                // EDGE_SPLIT (Existing) retarget its Jump. (Mutations of the ORIGINAL
                // Branch's exit-side are deferred to retarget_original_loop_exits.)
                if matches!(exit_splits.kind, OriginalSplitKind::New) {
                    build_jump(exit_splits.original_es, ctx.pem, peeled_slot.wrapping_add(1));
                    exit_splits.original_es.set_edge_split_block(exit_edge.src);
                } else {
                    rt::dcheck!(matches!(exit_splits.kind, OriginalSplitKind::Existing));
                    // DCHECK(exit_splits.original_es->control_node()->Is<Jump>());
                    let existing_jmp = (*exit_splits.original_es.control_node()).cast_mut::<Jump>();
                    existing_jmp.set_target(ctx.pem);
                    existing_jmp.set_predecessor_id(peeled_slot.wrapping_add(1));
                }
            }
            i += 1;
        }
        // PEM → target Jump. predecessor_id is 0 for kEdgeSplit/kOther targets,
        // and the group's pem_pred_id for kMerge no-phi targets (after
        // compaction the PEM occupies that slot).
        build_jump(ctx.pem, ctx.exit_target, if ctx.exit_target.has_state() { ctx.pem_pred_id } else { 0 });
    }

    /// Clone the control nodes of all body blocks in the cloned body, and
    /// apply the deferred original-source retargets so that the original
    /// exits now point to original_es / PEM.
    pub unsafe fn clone_loop_body_control(&self, ctx: Ptr<PeelContext>) {
        let clone_control_and_remap_inputs = move |control: Ptr<ControlNode>| -> Ptr<ControlNode> {
            let clone: Ptr<ControlNode> = match control.opcode() {
                Opcode::Switch => NodeBase::clone_raw_switch((*control).cast_mut::<Switch>(), self.zone()).cast(),
                Opcode::BranchIfSmi => {
                    NodeBase::clone_raw_branch_if_smi((*control).cast_mut::<BranchIfSmi>(), self.zone()).cast()
                }
                Opcode::BranchIfRootConstant => NodeBase::clone_raw_branch_if_root_constant(
                    (*control).cast_mut::<BranchIfRootConstant>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfToBooleanTrue => NodeBase::clone_raw_branch_if_to_boolean_true(
                    (*control).cast_mut::<BranchIfToBooleanTrue>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfInt32ToBooleanTrue => NodeBase::clone_raw_branch_if_int32_to_boolean_true(
                    (*control).cast_mut::<BranchIfInt32ToBooleanTrue>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfInt32BitwiseAndNonZero => NodeBase::clone_raw_branch_if_int32_bitwise_and_non_zero(
                    (*control).cast_mut::<BranchIfInt32BitwiseAndNonZero>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfIntPtrToBooleanTrue => NodeBase::clone_raw_branch_if_int_ptr_to_boolean_true(
                    (*control).cast_mut::<BranchIfIntPtrToBooleanTrue>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfFloat64ToBooleanTrue => NodeBase::clone_raw_branch_if_float64_to_boolean_true(
                    (*control).cast_mut::<BranchIfFloat64ToBooleanTrue>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfHoleyFloat64ToBooleanTrue => {
                    NodeBase::clone_raw_branch_if_holey_float64_to_boolean_true(
                        (*control).cast_mut::<BranchIfHoleyFloat64ToBooleanTrue>(),
                        self.zone(),
                    )
                    .cast()
                }
                Opcode::BranchIfFloat64IsHole => NodeBase::clone_raw_branch_if_float64_is_hole(
                    (*control).cast_mut::<BranchIfFloat64IsHole>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfFloat64IsUndefinedOrHole => NodeBase::clone_raw_branch_if_float64_is_undefined_or_hole(
                    (*control).cast_mut::<BranchIfFloat64IsUndefinedOrHole>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfReferenceEqual => NodeBase::clone_raw_branch_if_reference_equal(
                    (*control).cast_mut::<BranchIfReferenceEqual>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfInt32Compare => NodeBase::clone_raw_branch_if_int32_compare(
                    (*control).cast_mut::<BranchIfInt32Compare>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfUint32Compare => NodeBase::clone_raw_branch_if_uint32_compare(
                    (*control).cast_mut::<BranchIfUint32Compare>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfFloat64Compare => NodeBase::clone_raw_branch_if_float64_compare(
                    (*control).cast_mut::<BranchIfFloat64Compare>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfUndefinedOrNull => NodeBase::clone_raw_branch_if_undefined_or_null(
                    (*control).cast_mut::<BranchIfUndefinedOrNull>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfUndetectable => NodeBase::clone_raw_branch_if_undetectable(
                    (*control).cast_mut::<BranchIfUndetectable>(),
                    self.zone(),
                )
                .cast(),
                Opcode::BranchIfJSReceiver => {
                    NodeBase::clone_raw_branch_if_js_receiver((*control).cast_mut::<BranchIfJSReceiver>(), self.zone())
                        .cast()
                }
                Opcode::BranchIfTypedArrayBounds => NodeBase::clone_raw_branch_if_typed_array_bounds(
                    (*control).cast_mut::<BranchIfTypedArrayBounds>(),
                    self.zone(),
                )
                .cast(),
                Opcode::Jump => NodeBase::clone_raw_jump((*control).cast_mut::<Jump>(), self.zone()).cast(),
                Opcode::CheckpointedJump => {
                    NodeBase::clone_raw_checkpointed_jump((*control).cast_mut::<CheckpointedJump>(), self.zone()).cast()
                }
                Opcode::JumpLoop => {
                    NodeBase::clone_raw_jump_loop((*control).cast_mut::<JumpLoop>(), self.zone()).cast()
                }
                Opcode::Abort => NodeBase::clone_raw_abort((*control).cast_mut::<Abort>(), self.zone()).cast(),
                Opcode::Return => NodeBase::clone_raw_return((*control).cast_mut::<Return>(), self.zone()).cast(),
                Opcode::Deopt => NodeBase::clone_raw_deopt((*control).cast_mut::<Deopt>(), self.zone()).cast(),
                Opcode::Throw => NodeBase::clone_raw_throw((*control).cast_mut::<Throw>(), self.zone()).cast(),
                _ => unreachable!(),
            };
            check_not_null!(clone, c"(clone) != nullptr");
            let mut i: i32 = 0;
            while i < clone.input_count() {
                clone.set_input(i, remap(ctx.value_map.p(), control.input_mut(i).node()));
                i += 1;
            }
            remap_cloned_deopt_info(control.cast(), clone.cast(), ctx.value_map.p(), self.zone());
            remap_cloned_exception_handler_info(control.cast(), clone.cast());
            clone
        };
        let find_exit_target = move |block: Ptr<BasicBlock>, original_target: Ptr<BasicBlock>| -> ClonedExit {
            for i in 0..ctx.loop_.exits.size() {
                let exit_edge = ctx.loop_.exits.index(i);
                if exit_edge.src == block {
                    let immediate_orig_target: Ptr<BasicBlock> =
                        if !exit_edge.original_es.is_null() { exit_edge.original_es } else { exit_edge.target };
                    if immediate_orig_target == original_target {
                        let exit_splits = ctx.exit_edge_splits.index_mut(i);
                        if !matches!(exit_splits.kind, OriginalSplitKind::None) {
                            return ClonedExit { target: exit_splits.cloned_es, predecessor_id: 0 };
                        }
                        return ClonedExit { target: ctx.pem, predecessor_id: 2i32.wrapping_mul(i as i32) };
                    }
                }
            }
            unreachable!()
        };
        let retarget_successors = move |block: Ptr<BasicBlock>,
                                        control: Ptr<ControlNode>,
                                        cloned_control: Ptr<ControlNode>| {
            let target_for = move |original_target: Ptr<BasicBlock>| -> Ptr<BasicBlock> {
                let it =
                    ctx.block_map.find_mut::<Ptr<BasicBlock>, map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, ()>(
                        original_target.p(),
                    );
                if ne(it.p(), Ptr::to(&mut ctx.block_map.end_mut::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>()))
                {
                    return it.second;
                }
                find_exit_target(block, original_target).target
            };
            if control.is_branch_control_node() {
                let original_br = (*control).cast_mut::<BranchControlNode>();
                let cloned_br = (*cloned_control).cast_mut::<BranchControlNode>();
                cloned_br.set_if_true(target_for(original_br.if_true()));
                cloned_br.set_if_false(target_for(original_br.if_false()));
            } else if control.is_unconditional_control_node() {
                let uc = (*control).cast_mut::<UnconditionalControlNode>();
                let clone_uc = (*cloned_control).cast_mut::<UnconditionalControlNode>();
                let it =
                    ctx.block_map.find_mut::<Ptr<BasicBlock>, map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, ()>(
                        Ptr::to(&mut uc.target()),
                    );
                if ne(it.p(), Ptr::to(&mut ctx.block_map.end_mut::<map_slot_type<Ptr<BasicBlock>, Ptr<BasicBlock>>>()))
                {
                    clone_uc.set_target(it.second);
                } else {
                    // Exit edge: target the PEM/edge-split at this exit's slot, not slot 0.
                    let cloned_exit: ClonedExit = find_exit_target(block, uc.target());
                    clone_uc.set_target(cloned_exit.target);
                    clone_uc.set_predecessor_id(cloned_exit.predecessor_id);
                }
            } else if control.is_terminal_control_node() {
                // Terminal control nodes have no successors, nothing to retarget.
            } else {
                unreachable!();
            }
        };
        // Emit control for each cloned body block. We do this after node-cloning
        // because the cloned body's control may reference the tail merge.
        for mut block in rt::values(ctx.loop_.body.begin(), ctx.loop_.body.end()) {
            let cloned_block = *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(block.p());
            let control = block.control_node();
            let cloned_control: Ptr<ControlNode>;
            if block == ctx.loop_.backedge() {
                // Back-edge: original is JumpLoop. Replace with a CheckpointedJump (not a
                // plain Jump) targeting the original loop header directly at predecessor
                // slot 0 (the forward pre-header slot). The header's pre-header phi
                // inputs get rewired below to consume the cloned-backedge values. It must
                // stay checkpointed: JumpLoop carries a deopt checkpoint that phi
                // untagging depends on -- MaglevPhiRepresentationSelector hoists loop-phi
                // untagging onto the forward predecessor and unconditionally casts its
                // control node to CheckpointedJump. Clone the JumpLoop's checkpoint frame
                // (remapped to the peeled values) into the new node.
                let orig = (*control).cast_mut::<JumpLoop>();
                let mut ref_ = self.zone().make(BasicBlockRef::new());
                let jump = NodeBase::make_usize_with_arg_checkpointed_jump(self.zone(), 0, ref_.p());
                ref_.bind(ctx.loop_.header());
                jump.set_predecessor_id(0);
                let top =
                    clone_deopt_frame(orig.eager_deopt_info_mut().top_frame_mut(), ctx.value_map.p(), self.zone());
                jump.set_eager_deopt_info(self.zone(), top, *orig.eager_deopt_info_mut().feedback_to_update());
                cloned_control = jump.base.base.base.base.base.p();
            } else {
                cloned_control = clone_control_and_remap_inputs(control);
                retarget_successors(block, control, cloned_control);
            }
            rt::dcheck!(!cloned_control.is_null());
            cloned_control.set_owner(cloned_block);
            cloned_block.set_control_node(cloned_control);
            // The clone was allocated as a plain kOther block; restore edge-split-ness
            // now that its Jump control is set.
            if block.is_edge_split_block() {
                cloned_block.set_edge_split_block(cloned_block.predecessor());
            }
            register_cloned_node(self.graph, cloned_control.cast(), control.cast());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClonedExit {
    pub target: Ptr<BasicBlock>,
    pub predecessor_id: i32,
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
    pub unsafe fn retarget_original_loop_exits(&self, ctx: Ptr<PeelContext>) {
        let mut i: usize = 0;
        while i < ctx.loop_.exits.size() {
            let exit_edge = ctx.loop_.exits.index(i);
            let edge_splits = ctx.exit_edge_splits.index_mut(i);
            match edge_splits.kind {
                OriginalSplitKind::New => {
                    // Freshly allocated original_es: retarget the Branch's exit-side to it.
                    rt::dcheck!(!edge_splits.original_es.is_null());
                    retarget_control_successors(
                        exit_edge.src.control_node(),
                        exit_edge.target,
                        edge_splits.original_es,
                    );
                }
                OriginalSplitKind::None => {
                    // Jump source: retarget the original Jump from exit_edge.target (or
                    // exit_edge.original_es) to the PEM at its original-side slot
                    // (2*i + 1).
                    let uc = (*exit_edge.src.control_node()).cast_mut::<UnconditionalControlNode>();
                    uc.set_target(ctx.pem);
                    uc.set_predecessor_id(2i32.wrapping_mul(i as i32).wrapping_add(1));
                    if !exit_edge.original_es.is_null() {
                        // A pre-existing EDGE_SPLIT left over from a folded Branch is now
                        // bypassed on both the peeled and original paths.
                        rt::dcheck!(exit_edge.original_es.predecessor() == exit_edge.src);
                        // DCHECK(exit_edge.original_es->nodes().empty());
                        exit_edge.original_es.set_predecessor(Ptr::null());
                        self.graph.set_may_have_unreachable_blocks(true);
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
    pub unsafe fn rewire_loop_connections(&self, ctx: Ptr<PeelContext>) {
        let clone_back = *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<BasicBlock>>(Ptr::to(&mut ctx.loop_.backedge()));
        ctx.loop_.header().state().set_predecessor_at(0, clone_back);
        // Update the no-phi target (at most one target block):
        //   - kEdgeSplit/kOther (no merge state): set_predecessor(PEM).
        //   - kMerge: We replace the multiple original loop-exit predecessors
        //     with the single funneling PEM block. To avoid index shifting issues
        //     when calling `remove_predecessor_at`, we sort the slots in descending
        //     order and anchor the PEM at the lowest predecessor ID (pem_pred_id).
        if !ctx.exit_target.has_state() {
            ctx.exit_target.set_predecessor(ctx.pem);
        } else {
            let mut exit_slots = IntVector::new(self.zone());
            exit_slots.reserve(ctx.loop_.exits.size());
            TRANSFORM.call(
                ctx.loop_.exits.p(),
                back_inserter(exit_slots.p()),
                RewireLoopConnectionsClosure { _empty: 0 },
                identity { _empty: 0 },
            );
            SORT.call_int_vector(exit_slots.p(), rt::zeroed!(greater<i32>), identity { _empty: 0 });
            ctx.exit_target.state().set_predecessor_at(ctx.pem_pred_id, ctx.pem);
            for pred_id in rt::values(exit_slots.begin_mut(), exit_slots.end_mut()) {
                if pred_id != ctx.pem_pred_id {
                    ctx.exit_target.state().remove_predecessor_at(pred_id);
                }
            }
        }
        // Retarget the pre-header's control flow to the cloned loop header block.
        retarget_control_successors(ctx.loop_.preheader.control_node(), ctx.loop_.header(), *ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<BasicBlock>>(Ptr::to(&mut ctx.loop_.header())));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireLoopConnectionsClosure {
    pub _empty: u8,
}

impl RewireLoopConnectionsClosure {
    #[inline]
    // DCHECK_GE(e.predecessor_id, 0);
    pub unsafe fn call(&self, e: Ptr<ExitEdge>) -> i32 { e.predecessor_id }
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
    pub unsafe fn rewire_downstream_phi_refs(&self, ctx: Ptr<PeelContext>) {
        if RawHashSetPhiFlatHashMapPolicy::empty(&ctx.header_phi_to_pem_phi) {
            return;
        }
        let rewires = ZoneVector::<PhiRewire>::new(self.zone());
        rewires.reserve(RawHashSetPhiFlatHashMapPolicy::size(&ctx.header_phi_to_pem_phi));
        rt::object!(replacements = ZoneAbslFlatHashMapPhi::construct(self.zone(), 0));
        // After peeling, the loop header's only predecessors are the peeled back-edge
        // (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
        // two inputs after peeling.
        // Create a new loop phi for each header phi and collect the rewires.
        let begin =
            RawHashSetPhiFlatHashMapPolicy::begin_mut::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(&ctx.header_phi_to_pem_phi);
        let end =
            RawHashSetPhiFlatHashMapPolicy::end_mut::<map_slot_type<Ptr<Phi>, Ptr<Phi>>>(&ctx.header_phi_to_pem_phi);
        while ne(begin.p(), end.p()) {
            let parts = begin.deref();
            let old_phi = parts.first.p();
            let pem_phi = parts.second.p();
            let loop_phi = NodeBase::make_usize_with_3_args::<
                Phi,
                Ptr<MergePointInterpreterFrameState>,
                Register,
                NodeType,
                _,
                _,
                _,
            >(
                self.zone(),
                PHI_INPUT_COUNT as usize,
                Ptr::to(&mut (*old_phi).merge_state_mut()),
                Ptr::to(&mut (*old_phi).owner()),
                Ptr::to(&mut (*old_phi).type_()),
            );
            // Slot 0 takes the peeled clone of the back-edge value (via value_map);
            // slot 1 the original back-edge value. If the back-edge value is itself a
            // header phi (a recursive loop phi), slot 1 still points at the old phi
            // here; it is rewired to the matching loop phi in the cross-reference pass
            // below, once every old->loop phi mapping has been recorded.
            loop_phi.set_input(0, remap(ctx.value_map.p(), (*old_phi).backedge()));
            loop_phi.set_input(loop_phi.backedge_index(), (*old_phi).backedge());
            register_if_labelled(self.graph, loop_phi.base.base.p());
            *raw_hash_map::<RawHashSetPhiFlatHashMapPolicy>::index_flat_hash_map_policy::<
                Ptr<Phi>,
                Ptr<Phi>,
                Ptr<Phi>,
                RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqPhi,
            >(&*replacements, old_phi)
            .m() = loop_phi;
            rewires.push_back(Ptr::to(&mut PhiRewire { old_phi: *old_phi, pem_phi: *pem_phi, loop_phi }));
            begin.inc();
        }
        // Fix loop-phi cross-references (including self-references) now that the
        // combined map is complete.
        for r in rt::each(rewires.begin_mut(), rewires.end_mut()) {
            rewire_node_inputs(r.loop_phi.base.base.p(), replacements);
        }
        // Rewrite references to the old header phis in the loop's saved backedge KNA
        // before the old phis are overwritten with identities to the PEM phis.
        ctx.loop_.header().state().as_loop_header().backedge_known_node_aspects().remap_loop_header_phis(replacements);
        // Rewrite all references inside the loop body blocks from the old header
        // phis to their loop phis in a single walk. Body blocks are never dead:
        // clone_body_subgraph and clone_loop_body_control already clone every body block
        // unconditionally, so a dead one would have broken earlier.
        for block in rt::values(ctx.loop_.body.begin(), ctx.loop_.body.end()) {
            rt::dcheck!(!block.is_dead());
            block.for_each_node_and_control(move |n: Ptr<NodeBase>| {
                rewire_node_inputs(n, replacements);
                if n.properties().has_eager_deopt_info() {
                    rewire_deopt_frame_phi_refs_eager_deopt_info(n.eager_deopt_info_mut(), replacements);
                }
                if n.properties().can_lazy_deopt() {
                    rewire_deopt_frame_phi_refs_lazy_deopt_info(n.lazy_deopt_info_mut(), replacements);
                }
            });
        }
        // Downstream deopt frames reference the old header phi (soon an Identity to
        // the PEM phi). Later passes can't move deopt-frame uses off an Identity, so
        // point them straight at the PEM phi to keep it live.
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead()
                || RawHashSetBasicBlockBasicBlockFlatHashSetPolicy::contains::<Ptr<BasicBlock>, Ptr<BasicBlock>>(
                    &ctx.loop_.body_set,
                    block.p(),
                )
            {
                continue;
            }
            block.for_each_node_and_control(move |n: Ptr<NodeBase>| {
                if n.properties().has_eager_deopt_info() {
                    rewire_deopt_frame_phi_refs_eager_deopt_info(
                        n.eager_deopt_info_mut(),
                        ctx.header_phi_to_pem_phi.p(),
                    );
                }
                if n.properties().can_lazy_deopt() {
                    rewire_deopt_frame_phi_refs_lazy_deopt_info(n.lazy_deopt_info_mut(), ctx.header_phi_to_pem_phi.p());
                }
            });
        }
        // Every header phi is being replaced, so drop them all at once rather than
        // removing each one individually (which would be O(n^2)).
        ctx.loop_.header().state().phis().clear();
        // Finalize each rewire: redirect the PEM phi, turn the old header phi into
        // an Identity to the PEM phi, move it into the PEM block, and install the new
        // loop phi on the header.
        for r in rt::each(rewires.begin_mut(), rewires.end_mut()) {
            // Rewrite the PEM phi's inputs to point to loop_phi instead of old_phi.
            let mut i: i32 = 0;
            while i < r.pem_phi.input_count() {
                if r.pem_phi.input_mut(i).node() == r.old_phi.cast() {
                    r.pem_phi.change_input(i, r.loop_phi.cast());
                }
                i += 1;
            }
            // Overwrite old_phi with an Identity node pointing to pem_phi. The PEM has
            // no nodes yet, so append at the back (cheaper than inserting at the
            // front).
            r.old_phi.overwrite_with_identity_to(r.pem_phi.cast());
            r.old_phi.set_owner(ctx.pem);
            ctx.pem.nodes().push_back(Ptr::to(&mut r.old_phi.cast()));
            // Add loop_phi to the loop header phis list.
            ctx.loop_.header().add_phi(r.loop_phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiRewire {
    pub old_phi: Ptr<Phi>,
    pub pem_phi: Ptr<Phi>,
    pub loop_phi: Ptr<Phi>,
}

/// After peeling, the loop header's only predecessors are the peeled back-edge
/// (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
/// two inputs after peeling.
pub const PHI_INPUT_COUNT: i32 = 2;

impl MaglevLoopPeeler {
    /// Before peeling, any path exiting an inner loop had to enter its body first.
    /// After peeling, the cloned first iteration can exit straight to the PEM
    /// without entering the remaining loop body, so non-header values defined in
    /// that body no longer dominate code after the loop. Remove them from other
    /// loops' saved backedge KNAs.
    pub unsafe fn remove_peeled_body_values_from_backedge_knas(&self) {
        if RawHashSetBasicBlockValueNode::empty(&self.peeled_body_values) || self.loop_headers.size() <= 1 {
            return;
        }
        // TODO(victorgomes): Only loops whose backedge is dominated by a peeled
        // loop's header can reference that loop's body values in their backedge KNA.
        for block in rt::values(self.loop_headers.begin_mut(), self.loop_headers.end_mut()) {
            if block.is_dead() || !block.is_loop() {
                continue;
            }
            block.state().as_loop_header().backedge_known_node_aspects().remove_backedge_nodes_if(rt::function_ref!(
                move |node: Ptr<ValueNode>| -> bool {
                    let it = RawHashSetBasicBlockValueNode::find_mut::<
                        Ptr<ValueNode>,
                        map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>,
                        (),
                    >(&self.peeled_body_values, node.p());
                    ne(
                        it.p(),
                        Ptr::to(&mut RawHashSetBasicBlockValueNode::end_mut::<
                            map_slot_type<Ptr<ValueNode>, Ptr<BasicBlock>>,
                        >(&self.peeled_body_values)),
                    ) && it.arrow().second != block
                }
            ));
        }
    }

    /// Splice cloned body / edge-splits / PEM into graph->blocks().
    /// Cloned body and cloned_es blocks go immediately before the original
    /// loop header. Freshly-allocated original_es and the PEM go before the
    /// exit's target.
    pub unsafe fn splice_peeled_blocks(&self, ctx: Ptr<PeelContext>) {
        let mut new_blocks_before_header = ZoneVector::<Ptr<BasicBlock>>::new(self.zone());
        new_blocks_before_header.reserve(ctx.loop_.body.size().wrapping_add(ctx.loop_.exits.size()));
        // Cloned body for peeled iteration.
        for mut b in rt::values(ctx.loop_.body.begin(), ctx.loop_.body.end()) {
            new_blocks_before_header.push_back_copy(ctx.block_map.index::<Ptr<BasicBlock>, Ptr<BasicBlock>, Ptr<BasicBlock>, RawHashSetIteratorBasicBlockFlatHashMapPolicyBasicBlock, Ptr<Ptr<BasicBlock>>>(b.p()));
        }
        // Cloned exit edge split blocks.
        for w in rt::each(ctx.exit_edge_splits.begin_mut(), ctx.exit_edge_splits.end_mut()) {
            if !w.cloned_es.is_null() {
                new_blocks_before_header.push_back_copy(w.cloned_es.p());
            }
        }
        // Freshly-allocated original_es blocks (New) aren't in the graph yet; splice
        // them before ctx.exit_target. (Existing absorbed splits are already in the
        // graph; kNone has no original_es.)
        let mut new_blocks_before_exit_target = ZoneVector::<Ptr<BasicBlock>>::new(self.zone());
        for w in rt::each(ctx.exit_edge_splits.begin_mut(), ctx.exit_edge_splits.end_mut()) {
            if matches!(w.kind, OriginalSplitKind::New) {
                rt::dcheck!(!w.original_es.is_null());
                new_blocks_before_exit_target.push_back_copy(w.original_es.p());
            }
        }
        // ... and PEM.
        new_blocks_before_exit_target.push_back_copy(ctx.pem.p());
        let blocks = self.graph.blocks();
        let header_it = find::<_, Ptr<Ptr<BasicBlock>>, *mut BasicBlock>(
            blocks.begin_mut(),
            blocks.end_mut(),
            Ptr::to(&mut ctx.loop_.header()),
        );
        check_ne!(header_it, blocks.end_mut(), c"header_it != blocks.end()");
        let header_idx = distance(blocks.begin_mut(), header_it) as usize;
        let preheader_it = find::<_, _, *mut BasicBlock>(blocks.begin_mut(), blocks.end_mut(), ctx.loop_.preheader.p());
        check_ne!(preheader_it, blocks.end_mut(), c"preheader_it != blocks.end()");
        let preheader_idx = distance(blocks.begin_mut(), preheader_it) as usize;
        rt::dcheck!(preheader_idx < header_idx);
        self.graph.add_blocks_at(new_blocks_before_header.p(), preheader_idx);
        rt::dcheck!(!ctx.exit_target.is_null());
        // Find the exit target in the updated blocks vector. The search can start
        // after the newly inserted blocks.
        let exit_target_it = find::<_, _, *mut BasicBlock>(
            blocks.begin_mut().add(header_idx).add(new_blocks_before_header.size()),
            blocks.end_mut(),
            ctx.exit_target.p(),
        );
        check_ne!(exit_target_it, blocks.end_mut(), c"exit_target_it != blocks.end()");
        let exit_target_idx = distance(blocks.begin_mut(), exit_target_it) as usize;
        self.graph.add_blocks_at(new_blocks_before_exit_target.p(), exit_target_idx.wrapping_sub(1));
    }

    pub unsafe fn run(&self) -> bool {
        let mut mutated = false;
        self.resolve_loop_header();
        while !self.graph.peelable_loops().empty() {
            let info = *self.graph.peelable_loops().back_mut();
            self.graph.peelable_loops().pop_back();
            if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                    .shl_i8::<18>(Ptr::new(rt::literal(b"candidate offset=\0")))
                    .shl(info.loop_header_offset)
                    .shl_i8::<7>(Ptr::new(rt::literal(b" size=\0")))
                    .shl(info.bytecode_size);
            }
            if info.header.is_null() || info.header.is_dead() {
                if self.tracer.info().flags().trace_loop_peeling && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<16>(Ptr::new(rt::literal(b"[loop-peeling] \0")))
                        .shl_2(TraceColor::DarkRed)
                        .shl_i8::<2>(Ptr::new(rt::literal(b"@\0")))
                        .shl(info.loop_header_offset)
                        .shl_i8::<56>(Ptr::new(rt::literal(
                            b": skip (no matching loop header in post-inlining graph)\0",
                        )));
                }
                continue;
            }
            rt::object!(OptionalLoopInfo, loop_ = self.build_loop_info(info.header));
            if !loop_.to_bool_2() {
                continue;
            }
            if !self.is_cloneable((*loop_).deref_mut_2()) {
                continue;
            }
            self.peel_loop((*loop_).deref_mut_2());
            mutated = true;
        }
        if mutated {
            self.remove_peeled_body_values_from_backedge_knas();
        }
        mutated
    }
}
