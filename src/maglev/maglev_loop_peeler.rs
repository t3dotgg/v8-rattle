// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-loop-peeler.cc, src/maglev/maglev-loop-peeler.h

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__algorithm::find_if::find_if_MaglevLoopPeelInfo_ptr_Lambda;
use crate::lib::__algorithm::ranges_sort::sort;
use crate::lib::__algorithm::ranges_transform::transform;
use crate::lib::__functional::identity::identity;
use crate::lib::__functional::operations::greater;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_LoopInfo_0};
use crate::lib::__utility::pair::{__Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff, pair};
use crate::src::base::functional::function_ref::base_FunctionRef_fn_a95f1;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_a9825};
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::base::vector::base_Vector_02473;
use crate::src::compiler::heap_refs::{JSFunctionRef, OptionalRef};
use crate::src::copies::lib::tuple::{
    get_0_DeoptFrame_ptr_Register_i32, get_1_DeoptFrame_ptr_Register_i32, get_2_DeoptFrame_ptr_Register_i32,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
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
    ConstructForwardVarargs, ConstructInvokeStubDeoptFrame, ConstructWithSpread, ControlNode, ConvertHoleToUndefined,
    ConvertReceiver, CreateArrayLiteral, CreateClosure, CreateFastArrayElements, CreateFunctionContext,
    CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue,
    DebugBreak, DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo,
    EagerDeoptInfo, EnsureWritableFastElements, ExceptionHandlerInfo, ExtendPropertiesBackingStore, FastCreateClosure,
    Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide,
    Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus,
    Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd,
    Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged,
    Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    InlinedArgumentsDeoptFrame, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot,
    Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement,
    Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, IntPtrConstant,
    IntPtrToBoolean, IntPtrToNumber, InterpretedDeoptFrame, Jump, JumpLoop, LazyDeoptInfo, LoadContextSlot,
    LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NumberToString, ObjectIsArray, OpcodeToString, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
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
    deopt_frame_frame_type, opcode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer, trace_color};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_BasicBlock_ptr_1757, ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
    ZoneAbslFlatHashMap_ValueNode_ptr_d2f7, ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq, ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_9039, raw_hash_map_9858, raw_hash_map_d3fc,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5,
    container_internal_op_ne_iterator_ref_iterator_ref_258f9, raw_hash_set_1ec0, raw_hash_set_1ec0_iterator,
    raw_hash_set_20a8, raw_hash_set_20a8_const_iterator, raw_hash_set_20a8_iterator, raw_hash_set_4215,
    raw_hash_set_80a2, raw_hash_set_80a2_const_iterator, raw_hash_set_8b9b, raw_hash_set_8b9b_const_iterator,
    raw_hash_set_b329, raw_hash_set_b329_iterator,
};

pub unsafe fn Remap(vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6, v: *mut ValueNode) -> *mut ValueNode {
    if v.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    let it =
        raw_hash_set_8b9b::container_internal_find_T_const_3522_104d1(&raw const (*vmap).base.base.base, &raw const v);
    if container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
        FlatHashMapPolicy<*mut ValueNode, *mut ValueNode>,
        HashEq_Hash<*mut ValueNode>,
        HashEq_Eq<*mut ValueNode>,
        pair<*mut ValueNode, *mut ValueNode>,
        map_slot_type<*mut ValueNode, *mut ValueNode>,
    >(
        &raw const it,
        &raw_hash_set_8b9b::end_const::<map_slot_type<*mut ValueNode, *mut ValueNode>>(
            &raw const (*vmap).base.base.base,
        ),
    ) {
        (*raw_hash_set_8b9b_const_iterator::op_arrow(&raw const it)).second
    } else {
        v
    }
}

pub unsafe fn RegisterIfLabelled(graph: *mut Graph, node: *mut NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), node);
    }
}

pub unsafe fn RegisterClonedNode(graph: *mut Graph, clone: *mut NodeBase, src: *const NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode_Provenance_ptr(
            Graph::graph_labeller(graph),
            clone,
            MaglevGraphLabeller::GetNodeProvenance(Graph::graph_labeller(graph), src),
        );
    }
    // Register the cloned deopt top frame(s) so passes walking the graph's frame
    // sets (e.g. RecomputePhiUseHintsProcessor) see the peeled iteration.
    if NodeBase::properties(clone).has_eager_deopt_info() {
        Graph::AddEagerTopFrame(graph, DeoptInfo::top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo));
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let mut parts = LazyDeoptInfo::GetFrameForCloning(NodeBase::lazy_deopt_info(clone));
        let top_frame = get_0_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_location = get_1_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_size = get_2_DeoptFrame_ptr_Register_i32(&raw mut parts);
        Graph::AddLazyTopFrame(graph, *top_frame, *result_location, *result_size);
    }
}

pub unsafe fn LoopHeaderBytecodeOffset(block: *mut BasicBlock) -> i32 {
    if !BasicBlock::has_state(block) {
        return -1;
    }
    MergePointInterpreterFrameState::merge_offset(BasicBlock::state(block))
}

/// Bumps `node`'s deopt-use counter the same way the graph builder does when
/// it stores a ValueNode into a deopt frame.
pub unsafe fn RemapAndAddDeoptUse(
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    v: *mut ValueNode,
    virtual_objects: *const VirtualObjectList,
) -> *mut ValueNode {
    let mapped = Remap(vmap, v);
    if mapped.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    if NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(&raw const (*mapped).base.base) {
        return mapped;
    }
    ValueNode::AddDeoptUse(mapped, virtual_objects);
    mapped
}

/// Recursively clone a DeoptFrame, remapping ValueNode references through
/// `vmap`. Frame-state values not in `vmap` are kept as-is (they're loop-
/// invariant relative to the body we're peeling). Bumps the use-count of
/// every ValueNode referenced by the cloned frame so subsequent dead-node
/// sweeping doesn't drop them.
pub unsafe fn CloneDeoptFrame(
    src: *mut DeoptFrame,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) -> *mut DeoptFrame {
    if src.is_null() {
        return std::ptr::null_mut::<DeoptFrame>();
    }
    let parent_clone = CloneDeoptFrame(DeoptFrame::parent(src), vmap, zone);
    let remapped_vos: VirtualObjectList =
        if !parent_clone.is_null() { DeoptFrame::GetVirtualObjects(parent_clone) } else { VirtualObjectList::new() };
    match DeoptFrame::type_(src) {
        deopt_frame_frame_type::kInterpretedFrame => {
            let f = DeoptFrame::as_interpreted(src);
            let info = InterpretedDeoptFrame::unit(f);
            let mut lvo = InterpretedDeoptFrame::last_virtual_object(f);
            if !lvo.is_null() {
                lvo = NodeBase::Cast::<VirtualObject>(&raw mut (*Remap(vmap, lvo as *mut ValueNode)).base.base);
            }
            let mut frame_vos = VirtualObjectList::new_VirtualObject_ptr(lvo);
            let new_fs = Zone::internal_New_T_102_41a51::<CompactInterpreterFrameState>(
                zone,
                CompactInterpreterFrameState::new(
                    info,
                    CompactInterpreterFrameState::liveness(InterpretedDeoptFrame::frame_state(f)),
                ),
            );
            CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_6f62c(
                new_fs,
                info,
                &mut CloneDeoptFrame_Lambda { f, info, vmap, frame_vos: &raw mut frame_vos },
            );
            let closure = RemapAndAddDeoptUse(vmap, *InterpretedDeoptFrame::closure(f), &raw const frame_vos);
            return Zone::New_InterpretedDeoptFrame(
                zone,
                info,
                new_fs,
                closure,
                lvo,
                InterpretedDeoptFrame::bytecode_position(f),
                InterpretedDeoptFrame::source_position(f),
                parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kInlinedArgumentsFrame => {
            let f = DeoptFrame::as_inlined_arguments(src);
            let closure = RemapAndAddDeoptUse(vmap, *InlinedArgumentsDeoptFrame::closure(f), &raw const remapped_vos);
            let args = Zone::AllocateArray::<*mut ValueNode>(zone, InlinedArgumentsDeoptFrame::arguments(f).size());
            let mut i: usize = 0;
            while i < InlinedArgumentsDeoptFrame::arguments(f).size() {
                *args.add(i) = RemapAndAddDeoptUse(
                    vmap,
                    *InlinedArgumentsDeoptFrame::arguments(f).op_index(i),
                    &raw const remapped_vos,
                );
                i = i.wrapping_add(1);
            }
            return Zone::New_InlinedArgumentsDeoptFrame(
                zone,
                InlinedArgumentsDeoptFrame::unit(f),
                InlinedArgumentsDeoptFrame::bytecode_position(f),
                closure,
                base_Vector_02473::<*mut ValueNode>::new_T_usize(args, InlinedArgumentsDeoptFrame::arguments(f).size()),
                parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kConstructInvokeStubFrame => {
            let f = DeoptFrame::as_construct_stub(src);
            return Zone::New_ConstructInvokeStubDeoptFrame(
                zone,
                ConstructInvokeStubDeoptFrame::unit(f),
                ConstructInvokeStubDeoptFrame::source_position(f),
                RemapAndAddDeoptUse(vmap, *ConstructInvokeStubDeoptFrame::receiver(f), &raw const remapped_vos),
                RemapAndAddDeoptUse(vmap, *ConstructInvokeStubDeoptFrame::context(f), &raw const remapped_vos),
                parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kBuiltinContinuationFrame => {
            let f = DeoptFrame::as_builtin_continuation(src);
            let params =
                Zone::AllocateArray::<*mut ValueNode>(zone, BuiltinContinuationDeoptFrame::parameters(f).size());
            let mut i: usize = 0;
            while i < BuiltinContinuationDeoptFrame::parameters(f).size() {
                *params.add(i) = RemapAndAddDeoptUse(
                    vmap,
                    *BuiltinContinuationDeoptFrame::parameters(f).op_index(i),
                    &raw const remapped_vos,
                );
                i = i.wrapping_add(1);
            }
            let mut js_target = OptionalRef::<JSFunctionRef>::new();
            if BuiltinContinuationDeoptFrame::is_javascript(f) {
                js_target = OptionalRef::<JSFunctionRef>::new_JSFunctionRef(
                    BuiltinContinuationDeoptFrame::javascript_target(f),
                );
            }
            let p_5 = BuiltinContinuationDeoptFrame::builtin_id(f);
            let a_6 = base_Vector_02473::<*mut ValueNode>::new_T_usize(
                params,
                BuiltinContinuationDeoptFrame::parameters(f).size(),
            );
            let a_7 = RemapAndAddDeoptUse(vmap, *BuiltinContinuationDeoptFrame::context(f), &raw const remapped_vos);
            return Zone::New_BuiltinContinuationDeoptFrame(zone, *p_5, a_6, a_7, js_target, parent_clone)
                as *mut DeoptFrame;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneDeoptFrame_Lambda {
    pub f: *mut InterpretedDeoptFrame,
    pub info: *const MaglevCompilationUnit,
    pub vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    pub frame_vos: *mut VirtualObjectList,
}

impl CloneDeoptFrame_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, reg: Register) {
        let src_val =
            CompactInterpreterFrameState::GetValueOf(InterpretedDeoptFrame::frame_state((*this).f), reg, (*this).info);
        *dst = RemapAndAddDeoptUse((*this).vmap, src_val, (*this).frame_vos);
    }
}

pub unsafe fn RemapClonedDeoptInfo(
    src: *mut NodeBase,
    clone: *mut NodeBase,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) {
    if NodeBase::properties(clone).has_eager_deopt_info() {
        let cloned_top =
            CloneDeoptFrame(DeoptInfo::top_frame(NodeBase::eager_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let cloned_top =
            CloneDeoptFrame(DeoptInfo::top_frame(NodeBase::lazy_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::lazy_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
}

pub unsafe fn RemapClonedExceptionHandlerInfo(src: *mut NodeBase, clone: *mut NodeBase) {
    if !NodeBase::properties(clone).can_throw() {
        return;
    }
    let src_info = NodeBase::exception_handler_info(src);
    if ExceptionHandlerInfo::ShouldLazyDeopt(src_info) {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::kLazyDeopt),
        );
    } else {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::kNoExceptionHandler),
        );
    }
}

/// Clone a single non-phi, non-control Node by raw byte copy; rewires its
/// inputs via vmap; for nodes carrying eager/lazy deopt info, also clones the
/// deopt frame chain in-place.
pub unsafe fn CloneNodeWithRemap(
    src: *mut Node,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) -> *mut Node {
    let mut clone: *mut Node = std::ptr::null_mut::<Node>();
    match NodeBase::opcode(src as *const NodeBase) {
        opcode::kAssertInt32 => {
            clone =
                NodeBase::CloneRaw_AssertInt32(NodeBase::Cast::<AssertInt32>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kAssertRangeInt32 => {
            clone = NodeBase::CloneRaw_AssertRangeInt32(NodeBase::Cast::<AssertRangeInt32>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kAssertRangeFloat64 => {
            clone =
                NodeBase::CloneRaw_AssertRangeFloat64(NodeBase::Cast::<AssertRangeFloat64>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCheckDynamicValue => {
            clone =
                NodeBase::CloneRaw_CheckDynamicValue(NodeBase::Cast::<CheckDynamicValue>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCheckInt32IsSmi => {
            clone = NodeBase::CloneRaw_CheckInt32IsSmi(NodeBase::Cast::<CheckInt32IsSmi>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckUint32IsSmi => {
            clone = NodeBase::CloneRaw_CheckUint32IsSmi(NodeBase::Cast::<CheckUint32IsSmi>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckIntPtrIsSmi => {
            clone = NodeBase::CloneRaw_CheckIntPtrIsSmi(NodeBase::Cast::<CheckIntPtrIsSmi>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckFloat64IsSmi => {
            clone =
                NodeBase::CloneRaw_CheckFloat64IsSmi(NodeBase::Cast::<CheckFloat64IsSmi>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCheckHoleyFloat64IsSmi => {
            clone = NodeBase::CloneRaw_CheckHoleyFloat64IsSmi(
                NodeBase::Cast::<CheckHoleyFloat64IsSmi>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckHeapObject => {
            clone = NodeBase::CloneRaw_CheckHeapObject(NodeBase::Cast::<CheckHeapObject>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckInt32Condition => {
            clone = NodeBase::CloneRaw_CheckInt32Condition(
                NodeBase::Cast::<CheckInt32Condition>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckCacheIndicesNotCleared => {
            clone = NodeBase::CloneRaw_CheckCacheIndicesNotCleared(
                NodeBase::Cast::<CheckCacheIndicesNotCleared>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckJSDataViewBounds => {
            clone = NodeBase::CloneRaw_CheckJSDataViewBounds(
                NodeBase::Cast::<CheckJSDataViewBounds>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckTypedArrayBounds => {
            clone = NodeBase::CloneRaw_CheckTypedArrayBounds(
                NodeBase::Cast::<CheckTypedArrayBounds>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckTypedArrayValid => {
            clone = NodeBase::CloneRaw_CheckTypedArrayValid(
                NodeBase::Cast::<CheckTypedArrayValid>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckMaps => {
            clone = NodeBase::CloneRaw_CheckMaps(NodeBase::Cast::<CheckMaps>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckHomomorphicMap => {
            clone = NodeBase::CloneRaw_CheckHomomorphicMap(
                NodeBase::Cast::<CheckHomomorphicMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckMapsWithMigrationAndDeopt => {
            clone = NodeBase::CloneRaw_CheckMapsWithMigrationAndDeopt(
                NodeBase::Cast::<CheckMapsWithMigrationAndDeopt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckMapsWithMigration => {
            clone = NodeBase::CloneRaw_CheckMapsWithMigration(
                NodeBase::Cast::<CheckMapsWithMigration>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckMapsWithAlreadyLoadedMap => {
            clone = NodeBase::CloneRaw_CheckMapsWithAlreadyLoadedMap(
                NodeBase::Cast::<CheckMapsWithAlreadyLoadedMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckDetectableCallable => {
            clone = NodeBase::CloneRaw_CheckDetectableCallable(
                NodeBase::Cast::<CheckDetectableCallable>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckJSReceiverOrNullOrUndefined => {
            clone = NodeBase::CloneRaw_CheckJSReceiverOrNullOrUndefined(
                NodeBase::Cast::<CheckJSReceiverOrNullOrUndefined>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckNotHole => {
            clone = NodeBase::CloneRaw_CheckNotHole(NodeBase::Cast::<CheckNotHole>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckNotUndefined => {
            clone =
                NodeBase::CloneRaw_CheckNotUndefined(NodeBase::Cast::<CheckNotUndefined>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCheckHoleyFloat64NotHoleOrUndefined => {
            clone = NodeBase::CloneRaw_c26e(
                NodeBase::Cast::<CheckHoleyFloat64NotHoleOrUndefined>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckNumber => {
            clone =
                NodeBase::CloneRaw_CheckNumber(NodeBase::Cast::<CheckNumber>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckSmi => {
            clone = NodeBase::CloneRaw_CheckSmi(NodeBase::Cast::<CheckSmi>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckString => {
            clone =
                NodeBase::CloneRaw_CheckString(NodeBase::Cast::<CheckString>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckStringOrStringWrapper => {
            clone = NodeBase::CloneRaw_CheckStringOrStringWrapper(
                NodeBase::Cast::<CheckStringOrStringWrapper>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckStringOrOddball => {
            clone = NodeBase::CloneRaw_CheckStringOrOddball(
                NodeBase::Cast::<CheckStringOrOddball>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckSymbol => {
            clone =
                NodeBase::CloneRaw_CheckSymbol(NodeBase::Cast::<CheckSymbol>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckValue => {
            clone =
                NodeBase::CloneRaw_CheckValue(NodeBase::Cast::<CheckValue>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckValueEqualsInt32 => {
            clone = NodeBase::CloneRaw_CheckValueEqualsInt32(
                NodeBase::Cast::<CheckValueEqualsInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckFloat64SameValue => {
            clone = NodeBase::CloneRaw_CheckFloat64SameValue(
                NodeBase::Cast::<CheckFloat64SameValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckValueEqualsString => {
            clone = NodeBase::CloneRaw_CheckValueEqualsString(
                NodeBase::Cast::<CheckValueEqualsString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckInstanceType => {
            clone =
                NodeBase::CloneRaw_CheckInstanceType(NodeBase::Cast::<CheckInstanceType>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kDead => {
            clone = NodeBase::CloneRaw_Dead(NodeBase::Cast::<Dead>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kDebugBreak => {
            clone =
                NodeBase::CloneRaw_DebugBreak(NodeBase::Cast::<DebugBreak>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kRetain => {
            clone = NodeBase::CloneRaw_Retain(NodeBase::Cast::<Retain>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kMajorGCForCompilerTesting => {
            clone = NodeBase::CloneRaw_MajorGCForCompilerTesting(
                NodeBase::Cast::<MajorGCForCompilerTesting>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFunctionEntryStackCheck => {
            clone = NodeBase::CloneRaw_FunctionEntryStackCheck(
                NodeBase::Cast::<FunctionEntryStackCheck>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGeneratorStore => {
            clone = NodeBase::CloneRaw_GeneratorStore(NodeBase::Cast::<GeneratorStore>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStoreMap => {
            clone = NodeBase::CloneRaw_StoreMap(NodeBase::Cast::<StoreMap>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStoreFixedArrayElementWithWriteBarrier => {
            clone = NodeBase::CloneRaw_53ef(
                NodeBase::Cast::<StoreFixedArrayElementWithWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreFixedArrayElementNoWriteBarrier => {
            clone = NodeBase::CloneRaw_e624(
                NodeBase::Cast::<StoreFixedArrayElementNoWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreFixedDoubleArrayElement => {
            clone = NodeBase::CloneRaw_StoreFixedDoubleArrayElement(
                NodeBase::Cast::<StoreFixedDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreFixedDoubleArrayHole => {
            clone = NodeBase::CloneRaw_StoreFixedDoubleArrayHole(
                NodeBase::Cast::<StoreFixedDoubleArrayHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreFixedHoleyDoubleArrayElement => {
            clone = NodeBase::CloneRaw_d2ef(
                NodeBase::Cast::<StoreFixedHoleyDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreInt32 => {
            clone =
                NodeBase::CloneRaw_StoreInt32(NodeBase::Cast::<StoreInt32>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStoreFloat64 => {
            clone = NodeBase::CloneRaw_StoreFloat64(NodeBase::Cast::<StoreFloat64>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStoreIntTypedArrayElement => {
            clone = NodeBase::CloneRaw_StoreIntTypedArrayElement(
                NodeBase::Cast::<StoreIntTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreDoubleTypedArrayElement => {
            clone = NodeBase::CloneRaw_StoreDoubleTypedArrayElement(
                NodeBase::Cast::<StoreDoubleTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreIntConstantTypedArrayElement => {
            clone = NodeBase::CloneRaw_880f(
                NodeBase::Cast::<StoreIntConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreDoubleConstantTypedArrayElement => {
            clone = NodeBase::CloneRaw_b0fd(
                NodeBase::Cast::<StoreDoubleConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreInt32DataViewElement => {
            clone = NodeBase::CloneRaw_StoreInt32DataViewElement(
                NodeBase::Cast::<StoreInt32DataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreDoubleDataViewElement => {
            clone = NodeBase::CloneRaw_StoreDoubleDataViewElement(
                NodeBase::Cast::<StoreDoubleDataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreTaggedFieldNoWriteBarrier => {
            clone = NodeBase::CloneRaw_StoreTaggedFieldNoWriteBarrier(
                NodeBase::Cast::<StoreTaggedFieldNoWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreTaggedFieldWithWriteBarrier => {
            clone = NodeBase::CloneRaw_StoreTaggedFieldWithWriteBarrier(
                NodeBase::Cast::<StoreTaggedFieldWithWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreSmiContextCell => {
            clone = NodeBase::CloneRaw_StoreSmiContextCell(
                NodeBase::Cast::<StoreSmiContextCell>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreInt32ContextCell => {
            clone = NodeBase::CloneRaw_StoreInt32ContextCell(
                NodeBase::Cast::<StoreInt32ContextCell>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreFloat64ContextCell => {
            clone = NodeBase::CloneRaw_StoreFloat64ContextCell(
                NodeBase::Cast::<StoreFloat64ContextCell>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreContextSlotWithWriteBarrier => {
            clone = NodeBase::CloneRaw_StoreContextSlotWithWriteBarrier(
                NodeBase::Cast::<StoreContextSlotWithWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreTrustedPointerFieldWithWriteBarrier => {
            clone = NodeBase::CloneRaw_bcf0(
                NodeBase::Cast::<StoreTrustedPointerFieldWithWriteBarrier>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kHandleNoHeapWritesInterrupt => {
            clone = NodeBase::CloneRaw_HandleNoHeapWritesInterrupt(
                NodeBase::Cast::<HandleNoHeapWritesInterrupt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kReduceInterruptBudgetForLoop => {
            clone = NodeBase::CloneRaw_ReduceInterruptBudgetForLoop(
                NodeBase::Cast::<ReduceInterruptBudgetForLoop>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kReduceInterruptBudgetForReturn => {
            clone = NodeBase::CloneRaw_ReduceInterruptBudgetForReturn(
                NodeBase::Cast::<ReduceInterruptBudgetForReturn>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kThrowReferenceErrorIfTdzHole => {
            clone = NodeBase::CloneRaw_ThrowReferenceErrorIfTdzHole(
                NodeBase::Cast::<ThrowReferenceErrorIfTdzHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kThrowSuperNotCalledIfTdzHole => {
            clone = NodeBase::CloneRaw_ThrowSuperNotCalledIfTdzHole(
                NodeBase::Cast::<ThrowSuperNotCalledIfTdzHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            clone = NodeBase::CloneRaw_e7c4(
                NodeBase::Cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kThrowIfNotCallable => {
            clone =
                NodeBase::CloneRaw_ThrowIfNotCallable(NodeBase::Cast::<ThrowIfNotCallable>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kThrowIfNotSuperConstructor => {
            clone = NodeBase::CloneRaw_ThrowIfNotSuperConstructor(
                NodeBase::Cast::<ThrowIfNotSuperConstructor>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTransitionElementsKindOrCheckMap => {
            clone = NodeBase::CloneRaw_TransitionElementsKindOrCheckMap(
                NodeBase::Cast::<TransitionElementsKindOrCheckMap>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kSetContinuationPreservedEmbedderData => {
            clone = NodeBase::CloneRaw_78aa(
                NodeBase::Cast::<SetContinuationPreservedEmbedderData>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFulfillPromise => {
            clone = NodeBase::CloneRaw_FulfillPromise(NodeBase::Cast::<FulfillPromise>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckMaglevType => {
            clone = NodeBase::CloneRaw_CheckMaglevType(NodeBase::Cast::<CheckMaglevType>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kTrap => {
            clone = NodeBase::CloneRaw_Trap(NodeBase::Cast::<Trap>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kConstantGapMove => {
            clone = NodeBase::CloneRaw_ConstantGapMove(NodeBase::Cast::<ConstantGapMove>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGapMove => {
            clone = NodeBase::CloneRaw_GapMove(NodeBase::Cast::<GapMove>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTransitionAndStoreArrayElement => {
            clone = NodeBase::CloneRaw_TransitionAndStoreArrayElement(
                NodeBase::Cast::<TransitionAndStoreArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTurbofanStaticAssert => {
            clone = NodeBase::CloneRaw_TurbofanStaticAssert(
                NodeBase::Cast::<TurbofanStaticAssert>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kAssertPeeled => {
            clone = NodeBase::CloneRaw_AssertPeeled(NodeBase::Cast::<AssertPeeled>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kAssertEscapeAnalysisElided => {
            clone = NodeBase::CloneRaw_AssertEscapeAnalysisElided(
                NodeBase::Cast::<AssertEscapeAnalysisElided>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kAssumeMap => {
            clone = NodeBase::CloneRaw_AssumeMap(NodeBase::Cast::<AssumeMap>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kAssumeType => {
            clone =
                NodeBase::CloneRaw_AssumeType(NodeBase::Cast::<AssumeType>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kIdentity => {
            clone = NodeBase::CloneRaw_Identity(NodeBase::Cast::<Identity>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kDeadValue => {
            clone = NodeBase::CloneRaw_DeadValue(NodeBase::Cast::<DeadValue>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kAllocationBlock => {
            clone = NodeBase::CloneRaw_AllocationBlock(NodeBase::Cast::<AllocationBlock>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kArgumentsElements => {
            clone =
                NodeBase::CloneRaw_ArgumentsElements(NodeBase::Cast::<ArgumentsElements>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kArgumentsLength => {
            clone = NodeBase::CloneRaw_ArgumentsLength(NodeBase::Cast::<ArgumentsLength>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kRestLength => {
            clone =
                NodeBase::CloneRaw_RestLength(NodeBase::Cast::<RestLength>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCall => {
            clone = NodeBase::CloneRaw_Call(NodeBase::Cast::<Call>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallBuiltin => {
            clone =
                NodeBase::CloneRaw_CallBuiltin(NodeBase::Cast::<CallBuiltin>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallForwardVarargs => {
            clone =
                NodeBase::CloneRaw_CallForwardVarargs(NodeBase::Cast::<CallForwardVarargs>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCallRuntime => {
            clone =
                NodeBase::CloneRaw_CallRuntime(NodeBase::Cast::<CallRuntime>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallWithArrayLike => {
            clone =
                NodeBase::CloneRaw_CallWithArrayLike(NodeBase::Cast::<CallWithArrayLike>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCallWithSpread => {
            clone = NodeBase::CloneRaw_CallWithSpread(NodeBase::Cast::<CallWithSpread>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCallKnownApiFunction => {
            clone = NodeBase::CloneRaw_CallKnownApiFunction(
                NodeBase::Cast::<CallKnownApiFunction>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCallKnownBuiltin => {
            clone = NodeBase::CloneRaw_CallKnownBuiltin(NodeBase::Cast::<CallKnownBuiltin>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCallKnownJSFunction => {
            clone = NodeBase::CloneRaw_CallKnownJSFunction(
                NodeBase::Cast::<CallKnownJSFunction>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCallSelf => {
            clone = NodeBase::CloneRaw_CallSelf(NodeBase::Cast::<CallSelf>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kConstruct => {
            clone = NodeBase::CloneRaw_Construct(NodeBase::Cast::<Construct>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kConstructForwardVarargs => {
            clone = NodeBase::CloneRaw_ConstructForwardVarargs(
                NodeBase::Cast::<ConstructForwardVarargs>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckConstructResult => {
            clone = NodeBase::CloneRaw_CheckConstructResult(
                NodeBase::Cast::<CheckConstructResult>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckDerivedConstructResult => {
            clone = NodeBase::CloneRaw_CheckDerivedConstructResult(
                NodeBase::Cast::<CheckDerivedConstructResult>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kConstructWithSpread => {
            clone = NodeBase::CloneRaw_ConstructWithSpread(
                NodeBase::Cast::<ConstructWithSpread>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kConvertReceiver => {
            clone = NodeBase::CloneRaw_ConvertReceiver(NodeBase::Cast::<ConvertReceiver>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kConvertHoleToUndefined => {
            clone = NodeBase::CloneRaw_ConvertHoleToUndefined(
                NodeBase::Cast::<ConvertHoleToUndefined>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateArrayLiteral => {
            clone =
                NodeBase::CloneRaw_CreateArrayLiteral(NodeBase::Cast::<CreateArrayLiteral>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCreateShallowArrayLiteral => {
            clone = NodeBase::CloneRaw_CreateShallowArrayLiteral(
                NodeBase::Cast::<CreateShallowArrayLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateObjectLiteral => {
            clone = NodeBase::CloneRaw_CreateObjectLiteral(
                NodeBase::Cast::<CreateObjectLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateShallowObjectLiteral => {
            clone = NodeBase::CloneRaw_CreateShallowObjectLiteral(
                NodeBase::Cast::<CreateShallowObjectLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateFunctionContext => {
            clone = NodeBase::CloneRaw_CreateFunctionContext(
                NodeBase::Cast::<CreateFunctionContext>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateClosure => {
            clone = NodeBase::CloneRaw_CreateClosure(NodeBase::Cast::<CreateClosure>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFastCreateClosure => {
            clone =
                NodeBase::CloneRaw_FastCreateClosure(NodeBase::Cast::<FastCreateClosure>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCreateRegExpLiteral => {
            clone = NodeBase::CloneRaw_CreateRegExpLiteral(
                NodeBase::Cast::<CreateRegExpLiteral>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kDeleteProperty => {
            clone = NodeBase::CloneRaw_DeleteProperty(NodeBase::Cast::<DeleteProperty>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kEnsureWritableFastElements => {
            clone = NodeBase::CloneRaw_EnsureWritableFastElements(
                NodeBase::Cast::<EnsureWritableFastElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kExtendPropertiesBackingStore => {
            clone = NodeBase::CloneRaw_ExtendPropertiesBackingStore(
                NodeBase::Cast::<ExtendPropertiesBackingStore>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInlinedAllocation => {
            clone =
                NodeBase::CloneRaw_InlinedAllocation(NodeBase::Cast::<InlinedAllocation>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kForInPrepare => {
            clone = NodeBase::CloneRaw_ForInPrepare(NodeBase::Cast::<ForInPrepare>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kForInNext => {
            clone = NodeBase::CloneRaw_ForInNext(NodeBase::Cast::<ForInNext>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGeneratorRestoreRegister => {
            clone = NodeBase::CloneRaw_GeneratorRestoreRegister(
                NodeBase::Cast::<GeneratorRestoreRegister>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGetIterator => {
            clone =
                NodeBase::CloneRaw_GetIterator(NodeBase::Cast::<GetIterator>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGetSecondReturnedValue => {
            clone = NodeBase::CloneRaw_GetSecondReturnedValue(
                NodeBase::Cast::<GetSecondReturnedValue>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGetTemplateObject => {
            clone =
                NodeBase::CloneRaw_GetTemplateObject(NodeBase::Cast::<GetTemplateObject>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kHasInPrototypeChain => {
            clone = NodeBase::CloneRaw_HasInPrototypeChain(
                NodeBase::Cast::<HasInPrototypeChain>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInitialValue => {
            clone = NodeBase::CloneRaw_InitialValue(NodeBase::Cast::<InitialValue>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadTaggedField => {
            clone = NodeBase::CloneRaw_LoadTaggedField(NodeBase::Cast::<LoadTaggedField>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadContextSlotNoCells => {
            clone = NodeBase::CloneRaw_LoadContextSlotNoCells(
                NodeBase::Cast::<LoadContextSlotNoCells>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadContextSlot => {
            clone = NodeBase::CloneRaw_LoadContextSlot(NodeBase::Cast::<LoadContextSlot>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadFloat64 => {
            clone =
                NodeBase::CloneRaw_LoadFloat64(NodeBase::Cast::<LoadFloat64>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadInt32 => {
            clone = NodeBase::CloneRaw_LoadInt32(NodeBase::Cast::<LoadInt32>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadTaggedFieldByFieldIndex => {
            clone = NodeBase::CloneRaw_LoadTaggedFieldByFieldIndex(
                NodeBase::Cast::<LoadTaggedFieldByFieldIndex>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadFixedArrayElement => {
            clone = NodeBase::CloneRaw_LoadFixedArrayElement(
                NodeBase::Cast::<LoadFixedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadFixedDoubleArrayElement => {
            clone = NodeBase::CloneRaw_LoadFixedDoubleArrayElement(
                NodeBase::Cast::<LoadFixedDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadHoleyFixedDoubleArrayElement => {
            clone = NodeBase::CloneRaw_LoadHoleyFixedDoubleArrayElement(
                NodeBase::Cast::<LoadHoleyFixedDoubleArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadInt32DataViewElement => {
            clone = NodeBase::CloneRaw_LoadInt32DataViewElement(
                NodeBase::Cast::<LoadInt32DataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadUint32DataViewElement => {
            clone = NodeBase::CloneRaw_LoadUint32DataViewElement(
                NodeBase::Cast::<LoadUint32DataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDoubleDataViewElement => {
            clone = NodeBase::CloneRaw_LoadDoubleDataViewElement(
                NodeBase::Cast::<LoadDoubleDataViewElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadTypedArrayLength => {
            clone = NodeBase::CloneRaw_LoadTypedArrayLength(
                NodeBase::Cast::<LoadTypedArrayLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDataViewByteLength => {
            clone = NodeBase::CloneRaw_LoadDataViewByteLength(
                NodeBase::Cast::<LoadDataViewByteLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDataViewDataPointer => {
            clone = NodeBase::CloneRaw_LoadDataViewDataPointer(
                NodeBase::Cast::<LoadDataViewDataPointer>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadSignedIntTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadSignedIntTypedArrayElement(
                NodeBase::Cast::<LoadSignedIntTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadUnsignedIntTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadUnsignedIntTypedArrayElement(
                NodeBase::Cast::<LoadUnsignedIntTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDoubleTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadDoubleTypedArrayElement(
                NodeBase::Cast::<LoadDoubleTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadSignedIntConstantTypedArrayElement => {
            clone = NodeBase::CloneRaw_1515(
                NodeBase::Cast::<LoadSignedIntConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadUnsignedIntConstantTypedArrayElement => {
            clone = NodeBase::CloneRaw_7181(
                NodeBase::Cast::<LoadUnsignedIntConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDoubleConstantTypedArrayElement => {
            clone = NodeBase::CloneRaw_47fd(
                NodeBase::Cast::<LoadDoubleConstantTypedArrayElement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadEnumCacheLength => {
            clone = NodeBase::CloneRaw_LoadEnumCacheLength(
                NodeBase::Cast::<LoadEnumCacheLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadGlobal => {
            clone =
                NodeBase::CloneRaw_LoadGlobal(NodeBase::Cast::<LoadGlobal>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadNamedGeneric => {
            clone = NodeBase::CloneRaw_LoadNamedGeneric(NodeBase::Cast::<LoadNamedGeneric>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadNamedFromSuperGeneric => {
            clone = NodeBase::CloneRaw_LoadNamedFromSuperGeneric(
                NodeBase::Cast::<LoadNamedFromSuperGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDictionaryField => {
            clone = NodeBase::CloneRaw_LoadDictionaryField(
                NodeBase::Cast::<LoadDictionaryField>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kMaybeGrowFastElements => {
            clone = NodeBase::CloneRaw_MaybeGrowFastElements(
                NodeBase::Cast::<MaybeGrowFastElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kMigrateMapIfNeeded => {
            clone =
                NodeBase::CloneRaw_MigrateMapIfNeeded(NodeBase::Cast::<MigrateMapIfNeeded>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kSetNamedGeneric => {
            clone = NodeBase::CloneRaw_SetNamedGeneric(NodeBase::Cast::<SetNamedGeneric>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kDefineNamedOwnGeneric => {
            clone = NodeBase::CloneRaw_DefineNamedOwnGeneric(
                NodeBase::Cast::<DefineNamedOwnGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreInArrayLiteralGeneric => {
            clone = NodeBase::CloneRaw_StoreInArrayLiteralGeneric(
                NodeBase::Cast::<StoreInArrayLiteralGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kStoreGlobal => {
            clone =
                NodeBase::CloneRaw_StoreGlobal(NodeBase::Cast::<StoreGlobal>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGetKeyedGeneric => {
            clone = NodeBase::CloneRaw_GetKeyedGeneric(NodeBase::Cast::<GetKeyedGeneric>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kSetKeyedGeneric => {
            clone = NodeBase::CloneRaw_SetKeyedGeneric(NodeBase::Cast::<SetKeyedGeneric>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kDefineKeyedOwnGeneric => {
            clone = NodeBase::CloneRaw_DefineKeyedOwnGeneric(
                NodeBase::Cast::<DefineKeyedOwnGeneric>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kPhi => {}
        opcode::kRegisterInput => {
            clone = NodeBase::CloneRaw_RegisterInput(NodeBase::Cast::<RegisterInput>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckedInternalizedString => {
            clone = NodeBase::CloneRaw_CheckedInternalizedString(
                NodeBase::Cast::<CheckedInternalizedString>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateCheckedNumberAsSafeIntToInt32 => {
            clone = NodeBase::CloneRaw_5a5a(
                NodeBase::Cast::<TruncateCheckedNumberAsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateUnsafeNumberAsSafeIntToInt32 => {
            clone = NodeBase::CloneRaw_ad4f(
                NodeBase::Cast::<TruncateUnsafeNumberAsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateFloat64AsSafeIntToInt32 => {
            clone = NodeBase::CloneRaw_TruncateFloat64AsSafeIntToInt32(
                NodeBase::Cast::<TruncateFloat64AsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateHoleyFloat64AsSafeIntToInt32 => {
            clone = NodeBase::CloneRaw_e0d2(
                NodeBase::Cast::<TruncateHoleyFloat64AsSafeIntToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateCheckedNumberOrOddballToInt32 => {
            clone = NodeBase::CloneRaw_b47e(
                NodeBase::Cast::<TruncateCheckedNumberOrOddballToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateUnsafeNumberOrOddballToInt32 => {
            clone = NodeBase::CloneRaw_8ba3(
                NodeBase::Cast::<TruncateUnsafeNumberOrOddballToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_TruncateFloat64ToInt32(
                NodeBase::Cast::<TruncateFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateHoleyFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_TruncateHoleyFloat64ToInt32(
                NodeBase::Cast::<TruncateHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTruncateUint32ToInt32 => {
            clone = NodeBase::CloneRaw_TruncateUint32ToInt32(
                NodeBase::Cast::<TruncateUint32ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32ToUint8Clamped => {
            clone = NodeBase::CloneRaw_Int32ToUint8Clamped(
                NodeBase::Cast::<Int32ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUint32ToUint8Clamped => {
            clone = NodeBase::CloneRaw_Uint32ToUint8Clamped(
                NodeBase::Cast::<Uint32ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64ToUint8Clamped => {
            clone = NodeBase::CloneRaw_Float64ToUint8Clamped(
                NodeBase::Cast::<Float64ToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedNumberOrOddballToUint8Clamped => {
            clone = NodeBase::CloneRaw_39f0(
                NodeBase::Cast::<CheckedNumberOrOddballToUint8Clamped>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32CountLeadingZeros => {
            clone = NodeBase::CloneRaw_Int32CountLeadingZeros(
                NodeBase::Cast::<Int32CountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTaggedCountLeadingZeros => {
            clone = NodeBase::CloneRaw_TaggedCountLeadingZeros(
                NodeBase::Cast::<TaggedCountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64CountLeadingZeros => {
            clone = NodeBase::CloneRaw_Float64CountLeadingZeros(
                NodeBase::Cast::<Float64CountLeadingZeros>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kIntPtrToBoolean => {
            clone = NodeBase::CloneRaw_IntPtrToBoolean(NodeBase::Cast::<IntPtrToBoolean>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckedNumberOrOddballToFloat64 => {
            clone = NodeBase::CloneRaw_CheckedNumberOrOddballToFloat64(
                NodeBase::Cast::<CheckedNumberOrOddballToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_9cec(
                NodeBase::Cast::<CheckedNumberOrOddballToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeNumberOrOddballToFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeNumberOrOddballToFloat64(
                NodeBase::Cast::<UnsafeNumberOrOddballToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_653f(
                NodeBase::Cast::<UnsafeNumberOrOddballToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeHoleyFloat64ToFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeHoleyFloat64ToFloat64(
                NodeBase::Cast::<UnsafeHoleyFloat64ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeFloat64ToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeFloat64ToHoleyFloat64(
                NodeBase::Cast::<UnsafeFloat64ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64ToSilencedFloat64 => {
            clone = NodeBase::CloneRaw_Float64ToSilencedFloat64(
                NodeBase::Cast::<Float64ToSilencedFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kHoleyFloat64IsUndefinedOrHole => {
            clone = NodeBase::CloneRaw_HoleyFloat64IsUndefinedOrHole(
                NodeBase::Cast::<HoleyFloat64IsUndefinedOrHole>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLogicalNot => {
            clone =
                NodeBase::CloneRaw_LogicalNot(NodeBase::Cast::<LogicalNot>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kSetPendingMessage => {
            clone =
                NodeBase::CloneRaw_SetPendingMessage(NodeBase::Cast::<SetPendingMessage>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kStringAt => {
            clone = NodeBase::CloneRaw_StringAt(NodeBase::Cast::<StringAt>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStringEqual => {
            clone =
                NodeBase::CloneRaw_StringEqual(NodeBase::Cast::<StringEqual>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStringLength => {
            clone = NodeBase::CloneRaw_StringLength(NodeBase::Cast::<StringLength>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStringConcat => {
            clone = NodeBase::CloneRaw_StringConcat(NodeBase::Cast::<StringConcat>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStringIndexOf => {
            clone = NodeBase::CloneRaw_StringIndexOf(NodeBase::Cast::<StringIndexOf>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStringLocaleCompareIntl => {
            clone = NodeBase::CloneRaw_StringLocaleCompareIntl(
                NodeBase::Cast::<StringLocaleCompareIntl>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kConsStringMap => {
            clone = NodeBase::CloneRaw_ConsStringMap(NodeBase::Cast::<ConsStringMap>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kUnwrapStringWrapper => {
            clone = NodeBase::CloneRaw_UnwrapStringWrapper(
                NodeBase::Cast::<UnwrapStringWrapper>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kToBoolean => {
            clone = NodeBase::CloneRaw_ToBoolean(NodeBase::Cast::<ToBoolean>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kToBooleanLogicalNot => {
            clone = NodeBase::CloneRaw_ToBooleanLogicalNot(
                NodeBase::Cast::<ToBooleanLogicalNot>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kAllocateElementsArray => {
            clone = NodeBase::CloneRaw_AllocateElementsArray(
                NodeBase::Cast::<AllocateElementsArray>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTaggedEqual => {
            clone =
                NodeBase::CloneRaw_TaggedEqual(NodeBase::Cast::<TaggedEqual>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTaggedNotEqual => {
            clone = NodeBase::CloneRaw_TaggedNotEqual(NodeBase::Cast::<TaggedNotEqual>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kTestInstanceOf => {
            clone = NodeBase::CloneRaw_TestInstanceOf(NodeBase::Cast::<TestInstanceOf>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kTestUndetectable => {
            clone = NodeBase::CloneRaw_TestUndetectable(NodeBase::Cast::<TestUndetectable>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kTestTypeOf => {
            clone =
                NodeBase::CloneRaw_TestTypeOf(NodeBase::Cast::<TestTypeOf>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kToName => {
            clone = NodeBase::CloneRaw_ToName(NodeBase::Cast::<ToName>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kToNumberOrNumeric => {
            clone =
                NodeBase::CloneRaw_ToNumberOrNumeric(NodeBase::Cast::<ToNumberOrNumeric>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kToObject => {
            clone = NodeBase::CloneRaw_ToObject(NodeBase::Cast::<ToObject>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kToString => {
            clone = NodeBase::CloneRaw_ToString(NodeBase::Cast::<ToString>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTransitionElementsKind => {
            clone = NodeBase::CloneRaw_TransitionElementsKind(
                NodeBase::Cast::<TransitionElementsKind>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32ToString => {
            clone = NodeBase::CloneRaw_Int32ToString(NodeBase::Cast::<Int32ToString>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64ToString => {
            clone = NodeBase::CloneRaw_Float64ToString(NodeBase::Cast::<Float64ToString>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kSmiToString => {
            clone =
                NodeBase::CloneRaw_SmiToString(NodeBase::Cast::<SmiToString>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kNumberToString => {
            clone = NodeBase::CloneRaw_NumberToString(NodeBase::Cast::<NumberToString>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kUpdateJSArrayLength => {
            clone = NodeBase::CloneRaw_UpdateJSArrayLength(
                NodeBase::Cast::<UpdateJSArrayLength>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kVirtualObject => {
            clone = NodeBase::CloneRaw_VirtualObject(NodeBase::Cast::<VirtualObject>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGetContinuationPreservedEmbedderData => {
            clone = NodeBase::CloneRaw_a3b1(
                NodeBase::Cast::<GetContinuationPreservedEmbedderData>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kReturnedValue => {
            clone = NodeBase::CloneRaw_ReturnedValue(NodeBase::Cast::<ReturnedValue>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kStringSlice => {
            clone =
                NodeBase::CloneRaw_StringSlice(NodeBase::Cast::<StringSlice>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStringSubstring => {
            clone = NodeBase::CloneRaw_StringSubstring(NodeBase::Cast::<StringSubstring>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kHeapConstant => {
            clone = NodeBase::CloneRaw_HeapConstant(NodeBase::Cast::<HeapConstant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Constant => {
            clone = NodeBase::CloneRaw_Float64Constant(NodeBase::Cast::<Float64Constant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kHoleyFloat64Constant => {
            clone = NodeBase::CloneRaw_HoleyFloat64Constant(
                NodeBase::Cast::<HoleyFloat64Constant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32Constant => {
            clone = NodeBase::CloneRaw_Int32Constant(NodeBase::Cast::<Int32Constant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kUint32Constant => {
            clone = NodeBase::CloneRaw_Uint32Constant(NodeBase::Cast::<Uint32Constant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kIntPtrConstant => {
            clone = NodeBase::CloneRaw_IntPtrConstant(NodeBase::Cast::<IntPtrConstant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kRootConstant => {
            clone = NodeBase::CloneRaw_RootConstant(NodeBase::Cast::<RootConstant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kSmiConstant => {
            clone =
                NodeBase::CloneRaw_SmiConstant(NodeBase::Cast::<SmiConstant>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTaggedIndexConstant => {
            clone = NodeBase::CloneRaw_TaggedIndexConstant(
                NodeBase::Cast::<TaggedIndexConstant>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTrustedConstant => {
            clone = NodeBase::CloneRaw_TrustedConstant(NodeBase::Cast::<TrustedConstant>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kChangeInt32ToFloat64 => {
            clone = NodeBase::CloneRaw_ChangeInt32ToFloat64(
                NodeBase::Cast::<ChangeInt32ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kChangeInt32ToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_ChangeInt32ToHoleyFloat64(
                NodeBase::Cast::<ChangeInt32ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kChangeIntPtrToFloat64 => {
            clone = NodeBase::CloneRaw_ChangeIntPtrToFloat64(
                NodeBase::Cast::<ChangeIntPtrToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kChangeUint32ToFloat64 => {
            clone = NodeBase::CloneRaw_ChangeUint32ToFloat64(
                NodeBase::Cast::<ChangeUint32ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kChangeUint32ToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_ChangeUint32ToHoleyFloat64(
                NodeBase::Cast::<ChangeUint32ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kChangeFloat64ToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_ChangeFloat64ToHoleyFloat64(
                NodeBase::Cast::<ChangeFloat64ToHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_CheckedFloat64ToInt32(
                NodeBase::Cast::<CheckedFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedFloat64ToUint32 => {
            clone = NodeBase::CloneRaw_CheckedFloat64ToUint32(
                NodeBase::Cast::<CheckedFloat64ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedFloat64ToSmiSizedInt32 => {
            clone = NodeBase::CloneRaw_CheckedFloat64ToSmiSizedInt32(
                NodeBase::Cast::<CheckedFloat64ToSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedHoleyFloat64ToSmiSizedInt32 => {
            clone = NodeBase::CloneRaw_d0cf(
                NodeBase::Cast::<CheckedHoleyFloat64ToSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedHoleyFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_CheckedHoleyFloat64ToInt32(
                NodeBase::Cast::<CheckedHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedHoleyFloat64ToUint32 => {
            clone = NodeBase::CloneRaw_CheckedHoleyFloat64ToUint32(
                NodeBase::Cast::<CheckedHoleyFloat64ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedHoleyFloat64ToFloat64 => {
            clone = NodeBase::CloneRaw_CheckedHoleyFloat64ToFloat64(
                NodeBase::Cast::<CheckedHoleyFloat64ToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedInt32ToUint32 => {
            clone = NodeBase::CloneRaw_CheckedInt32ToUint32(
                NodeBase::Cast::<CheckedInt32ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedIntPtrToInt32 => {
            clone = NodeBase::CloneRaw_CheckedIntPtrToInt32(
                NodeBase::Cast::<CheckedIntPtrToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedIntPtrToUint32 => {
            clone = NodeBase::CloneRaw_CheckedIntPtrToUint32(
                NodeBase::Cast::<CheckedIntPtrToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedObjectToIndex => {
            clone = NodeBase::CloneRaw_CheckedObjectToIndex(
                NodeBase::Cast::<CheckedObjectToIndex>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedNumberToInt32 => {
            clone = NodeBase::CloneRaw_CheckedNumberToInt32(
                NodeBase::Cast::<CheckedNumberToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedNumberToFloat64 => {
            clone = NodeBase::CloneRaw_CheckedNumberToFloat64(
                NodeBase::Cast::<CheckedNumberToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiSizedInt32 => {
            clone = NodeBase::CloneRaw_CheckedSmiSizedInt32(
                NodeBase::Cast::<CheckedSmiSizedInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiTagFloat64 => {
            clone = NodeBase::CloneRaw_CheckedSmiTagFloat64(
                NodeBase::Cast::<CheckedSmiTagFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiTagHoleyFloat64 => {
            clone = NodeBase::CloneRaw_CheckedSmiTagHoleyFloat64(
                NodeBase::Cast::<CheckedSmiTagHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiTagInt32 => {
            clone =
                NodeBase::CloneRaw_CheckedSmiTagInt32(NodeBase::Cast::<CheckedSmiTagInt32>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCheckedSmiTagIntPtr => {
            clone = NodeBase::CloneRaw_CheckedSmiTagIntPtr(
                NodeBase::Cast::<CheckedSmiTagIntPtr>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiTagUint32 => {
            clone = NodeBase::CloneRaw_CheckedSmiTagUint32(
                NodeBase::Cast::<CheckedSmiTagUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiUntag => {
            clone = NodeBase::CloneRaw_CheckedSmiUntag(NodeBase::Cast::<CheckedSmiUntag>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCheckedUint32ToInt32 => {
            clone = NodeBase::CloneRaw_CheckedUint32ToInt32(
                NodeBase::Cast::<CheckedUint32ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64ToTagged => {
            clone = NodeBase::CloneRaw_Float64ToTagged(NodeBase::Cast::<Float64ToTagged>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kHoleyFloat64ToTagged => {
            clone = NodeBase::CloneRaw_HoleyFloat64ToTagged(
                NodeBase::Cast::<HoleyFloat64ToTagged>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32ToNumber => {
            clone = NodeBase::CloneRaw_Int32ToNumber(NodeBase::Cast::<Int32ToNumber>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kIntPtrToNumber => {
            clone = NodeBase::CloneRaw_IntPtrToNumber(NodeBase::Cast::<IntPtrToNumber>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kUint32ToNumber => {
            clone = NodeBase::CloneRaw_Uint32ToNumber(NodeBase::Cast::<Uint32ToNumber>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kUnsafeFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_UnsafeFloat64ToInt32(
                NodeBase::Cast::<UnsafeFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeHoleyFloat64ToInt32 => {
            clone = NodeBase::CloneRaw_UnsafeHoleyFloat64ToInt32(
                NodeBase::Cast::<UnsafeHoleyFloat64ToInt32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeInt32ToUint32 => {
            clone = NodeBase::CloneRaw_UnsafeInt32ToUint32(
                NodeBase::Cast::<UnsafeInt32ToUint32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeNumberToFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeNumberToFloat64(
                NodeBase::Cast::<UnsafeNumberToFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeSmiTagInt32 => {
            clone =
                NodeBase::CloneRaw_UnsafeSmiTagInt32(NodeBase::Cast::<UnsafeSmiTagInt32>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kUnsafeSmiTagFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeSmiTagFloat64(
                NodeBase::Cast::<UnsafeSmiTagFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeSmiTagHoleyFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeSmiTagHoleyFloat64(
                NodeBase::Cast::<UnsafeSmiTagHoleyFloat64>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeSmiTagIntPtr => {
            clone =
                NodeBase::CloneRaw_UnsafeSmiTagIntPtr(NodeBase::Cast::<UnsafeSmiTagIntPtr>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kUnsafeSmiTagUint32 => {
            clone =
                NodeBase::CloneRaw_UnsafeSmiTagUint32(NodeBase::Cast::<UnsafeSmiTagUint32>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kUnsafeSmiUntag => {
            clone = NodeBase::CloneRaw_UnsafeSmiUntag(NodeBase::Cast::<UnsafeSmiUntag>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32BitwiseAnd => {
            clone = NodeBase::CloneRaw_Int32BitwiseAnd(NodeBase::Cast::<Int32BitwiseAnd>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32BitwiseOr => {
            clone = NodeBase::CloneRaw_Int32BitwiseOr(NodeBase::Cast::<Int32BitwiseOr>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32BitwiseXor => {
            clone = NodeBase::CloneRaw_Int32BitwiseXor(NodeBase::Cast::<Int32BitwiseXor>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32ShiftLeft => {
            clone = NodeBase::CloneRaw_Int32ShiftLeft(NodeBase::Cast::<Int32ShiftLeft>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32ShiftRight => {
            clone = NodeBase::CloneRaw_Int32ShiftRight(NodeBase::Cast::<Int32ShiftRight>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32ShiftRightLogical => {
            clone = NodeBase::CloneRaw_Int32ShiftRightLogical(
                NodeBase::Cast::<Int32ShiftRightLogical>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32AbsWithOverflow => {
            clone = NodeBase::CloneRaw_Int32AbsWithOverflow(
                NodeBase::Cast::<Int32AbsWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32Add => {
            clone = NodeBase::CloneRaw_Int32Add(NodeBase::Cast::<Int32Add>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kInt32Subtract => {
            clone = NodeBase::CloneRaw_Int32Subtract(NodeBase::Cast::<Int32Subtract>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32Multiply => {
            clone = NodeBase::CloneRaw_Int32Multiply(NodeBase::Cast::<Int32Multiply>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32MultiplyOverflownBits => {
            clone = NodeBase::CloneRaw_Int32MultiplyOverflownBits(
                NodeBase::Cast::<Int32MultiplyOverflownBits>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32Divide => {
            clone =
                NodeBase::CloneRaw_Int32Divide(NodeBase::Cast::<Int32Divide>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kInt32Increment => {
            clone = NodeBase::CloneRaw_Int32Increment(NodeBase::Cast::<Int32Increment>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32Decrement => {
            clone = NodeBase::CloneRaw_Int32Decrement(NodeBase::Cast::<Int32Decrement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32AddWithOverflow => {
            clone = NodeBase::CloneRaw_Int32AddWithOverflow(
                NodeBase::Cast::<Int32AddWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32SubtractWithOverflow => {
            clone = NodeBase::CloneRaw_Int32SubtractWithOverflow(
                NodeBase::Cast::<Int32SubtractWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32MultiplyWithOverflow => {
            clone = NodeBase::CloneRaw_Int32MultiplyWithOverflow(
                NodeBase::Cast::<Int32MultiplyWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32DivideWithOverflow => {
            clone = NodeBase::CloneRaw_Int32DivideWithOverflow(
                NodeBase::Cast::<Int32DivideWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32ModulusWithOverflow => {
            clone = NodeBase::CloneRaw_Int32ModulusWithOverflow(
                NodeBase::Cast::<Int32ModulusWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32BitwiseNot => {
            clone = NodeBase::CloneRaw_Int32BitwiseNot(NodeBase::Cast::<Int32BitwiseNot>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32NegateWithOverflow => {
            clone = NodeBase::CloneRaw_Int32NegateWithOverflow(
                NodeBase::Cast::<Int32NegateWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32IncrementWithOverflow => {
            clone = NodeBase::CloneRaw_Int32IncrementWithOverflow(
                NodeBase::Cast::<Int32IncrementWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32DecrementWithOverflow => {
            clone = NodeBase::CloneRaw_Int32DecrementWithOverflow(
                NodeBase::Cast::<Int32DecrementWithOverflow>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kInt32Compare => {
            clone = NodeBase::CloneRaw_Int32Compare(NodeBase::Cast::<Int32Compare>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kInt32ToBoolean => {
            clone = NodeBase::CloneRaw_Int32ToBoolean(NodeBase::Cast::<Int32ToBoolean>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Abs => {
            clone =
                NodeBase::CloneRaw_Float64Abs(NodeBase::Cast::<Float64Abs>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kFloat64Add => {
            clone =
                NodeBase::CloneRaw_Float64Add(NodeBase::Cast::<Float64Add>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kFloat64SpeculateSafeAdd => {
            clone = NodeBase::CloneRaw_Float64SpeculateSafeAdd(
                NodeBase::Cast::<Float64SpeculateSafeAdd>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Subtract => {
            clone = NodeBase::CloneRaw_Float64Subtract(NodeBase::Cast::<Float64Subtract>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Multiply => {
            clone = NodeBase::CloneRaw_Float64Multiply(NodeBase::Cast::<Float64Multiply>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Divide => {
            clone = NodeBase::CloneRaw_Float64Divide(NodeBase::Cast::<Float64Divide>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Exponentiate => {
            clone = NodeBase::CloneRaw_Float64Exponentiate(
                NodeBase::Cast::<Float64Exponentiate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Modulus => {
            clone = NodeBase::CloneRaw_Float64Modulus(NodeBase::Cast::<Float64Modulus>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Negate => {
            clone = NodeBase::CloneRaw_Float64Negate(NodeBase::Cast::<Float64Negate>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Max => {
            clone =
                NodeBase::CloneRaw_Float64Max(NodeBase::Cast::<Float64Max>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kFloat64Min => {
            clone =
                NodeBase::CloneRaw_Float64Min(NodeBase::Cast::<Float64Min>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kFloat64RoundToFloat32 => {
            clone = NodeBase::CloneRaw_Float64RoundToFloat32(
                NodeBase::Cast::<Float64RoundToFloat32>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Round => {
            clone = NodeBase::CloneRaw_Float64Round(NodeBase::Cast::<Float64Round>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Compare => {
            clone = NodeBase::CloneRaw_Float64Compare(NodeBase::Cast::<Float64Compare>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64SameValue => {
            clone = NodeBase::CloneRaw_Float64SameValue(NodeBase::Cast::<Float64SameValue>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64ToBoolean => {
            clone = NodeBase::CloneRaw_Float64ToBoolean(NodeBase::Cast::<Float64ToBoolean>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kFloat64Ieee754Unary => {
            clone = NodeBase::CloneRaw_Float64Ieee754Unary(
                NodeBase::Cast::<Float64Ieee754Unary>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Ieee754Binary => {
            clone = NodeBase::CloneRaw_Float64Ieee754Binary(
                NodeBase::Cast::<Float64Ieee754Binary>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Sqrt => {
            clone =
                NodeBase::CloneRaw_Float64Sqrt(NodeBase::Cast::<Float64Sqrt>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckedSmiIncrement => {
            clone = NodeBase::CloneRaw_CheckedSmiIncrement(
                NodeBase::Cast::<CheckedSmiIncrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedSmiDecrement => {
            clone = NodeBase::CloneRaw_CheckedSmiDecrement(
                NodeBase::Cast::<CheckedSmiDecrement>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGenericAdd => {
            clone =
                NodeBase::CloneRaw_GenericAdd(NodeBase::Cast::<GenericAdd>(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGenericSubtract => {
            clone = NodeBase::CloneRaw_GenericSubtract(NodeBase::Cast::<GenericSubtract>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericMultiply => {
            clone = NodeBase::CloneRaw_GenericMultiply(NodeBase::Cast::<GenericMultiply>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericDivide => {
            clone = NodeBase::CloneRaw_GenericDivide(NodeBase::Cast::<GenericDivide>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericModulus => {
            clone = NodeBase::CloneRaw_GenericModulus(NodeBase::Cast::<GenericModulus>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericExponentiate => {
            clone = NodeBase::CloneRaw_GenericExponentiate(
                NodeBase::Cast::<GenericExponentiate>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGenericBitwiseAnd => {
            clone =
                NodeBase::CloneRaw_GenericBitwiseAnd(NodeBase::Cast::<GenericBitwiseAnd>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericBitwiseOr => {
            clone = NodeBase::CloneRaw_GenericBitwiseOr(NodeBase::Cast::<GenericBitwiseOr>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericBitwiseXor => {
            clone =
                NodeBase::CloneRaw_GenericBitwiseXor(NodeBase::Cast::<GenericBitwiseXor>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericShiftLeft => {
            clone = NodeBase::CloneRaw_GenericShiftLeft(NodeBase::Cast::<GenericShiftLeft>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericShiftRight => {
            clone =
                NodeBase::CloneRaw_GenericShiftRight(NodeBase::Cast::<GenericShiftRight>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericShiftRightLogical => {
            clone = NodeBase::CloneRaw_GenericShiftRightLogical(
                NodeBase::Cast::<GenericShiftRightLogical>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGenericBitwiseNot => {
            clone =
                NodeBase::CloneRaw_GenericBitwiseNot(NodeBase::Cast::<GenericBitwiseNot>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericNegate => {
            clone = NodeBase::CloneRaw_GenericNegate(NodeBase::Cast::<GenericNegate>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericIncrement => {
            clone = NodeBase::CloneRaw_GenericIncrement(NodeBase::Cast::<GenericIncrement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericDecrement => {
            clone = NodeBase::CloneRaw_GenericDecrement(NodeBase::Cast::<GenericDecrement>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericEqual => {
            clone = NodeBase::CloneRaw_GenericEqual(NodeBase::Cast::<GenericEqual>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericStrictEqual => {
            clone =
                NodeBase::CloneRaw_GenericStrictEqual(NodeBase::Cast::<GenericStrictEqual>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericLessThan => {
            clone = NodeBase::CloneRaw_GenericLessThan(NodeBase::Cast::<GenericLessThan>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kGenericLessThanOrEqual => {
            clone = NodeBase::CloneRaw_GenericLessThanOrEqual(
                NodeBase::Cast::<GenericLessThanOrEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGenericGreaterThan => {
            clone =
                NodeBase::CloneRaw_GenericGreaterThan(NodeBase::Cast::<GenericGreaterThan>(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kGenericGreaterThanOrEqual => {
            clone = NodeBase::CloneRaw_GenericGreaterThanOrEqual(
                NodeBase::Cast::<GenericGreaterThanOrEqual>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kBigIntBinaryOperation => {
            clone = NodeBase::CloneRaw_BigIntBinaryOperation(
                NodeBase::Cast::<BigIntBinaryOperation>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kBigIntCompare => {
            clone = NodeBase::CloneRaw_BigIntCompare(NodeBase::Cast::<BigIntCompare>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kBigIntNegate => {
            clone = NodeBase::CloneRaw_BigIntNegate(NodeBase::Cast::<BigIntNegate>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kBuiltinStringFromCharCode => {
            clone = NodeBase::CloneRaw_BuiltinStringFromCharCode(
                NodeBase::Cast::<BuiltinStringFromCharCode>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kBuiltinStringPrototypeCharCodeOrCodePointAt => {
            clone = NodeBase::CloneRaw_c380(
                NodeBase::Cast::<BuiltinStringPrototypeCharCodeOrCodePointAt>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCreateFastArrayElements => {
            clone = NodeBase::CloneRaw_CreateFastArrayElements(
                NodeBase::Cast::<CreateFastArrayElements>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kNewConsString => {
            clone = NodeBase::CloneRaw_NewConsString(NodeBase::Cast::<NewConsString>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kMapPrototypeGet => {
            clone = NodeBase::CloneRaw_MapPrototypeGet(NodeBase::Cast::<MapPrototypeGet>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kMapPrototypeGetInt32Key => {
            clone = NodeBase::CloneRaw_MapPrototypeGetInt32Key(
                NodeBase::Cast::<MapPrototypeGetInt32Key>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kSetPrototypeHas => {
            clone = NodeBase::CloneRaw_SetPrototypeHas(NodeBase::Cast::<SetPrototypeHas>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kWeakMapPrototypeGet => {
            clone = NodeBase::CloneRaw_WeakMapPrototypeGet(
                NodeBase::Cast::<WeakMapPrototypeGet>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kObjectIsArray => {
            clone = NodeBase::CloneRaw_ObjectIsArray(NodeBase::Cast::<ObjectIsArray>(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kProcessWasmArgument => {
            clone = NodeBase::CloneRaw_ProcessWasmArgument(
                NodeBase::Cast::<ProcessWasmArgument>(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        _ => {}
    }
    rt::check!(!clone.is_null(), V8_Fatal, c"(clone) != nullptr");
    // Wire inputs: read each input from `src`, remap, set on clone. A src input
    // can be null (a dead node whose inputs were cleared without shrinking
    // input_count); CloneRaw already nulled the clone's input slots and set_input
    // DCHECKs non-null, so leave those slots null.
    let mut i: i32 = 0;
    while i < NodeBase::input_count(clone as *const NodeBase) {
        'next: {
            let in_ = NodeBase::input(src as *mut NodeBase, i).node();
            if in_.is_null() {
                break 'next;
            }
            NodeBase::set_input(clone as *mut NodeBase, i, Remap(vmap, in_));
        }
        i = i.wrapping_add(1);
    }
    // Patch eager/lazy deopt info: clone the deopt frame chain.
    RemapClonedDeoptInfo(src as *mut NodeBase, clone as *mut NodeBase, vmap, zone);
    clone
}

/// Returns true if the node is safe to omit from the peeled iteration.
/// These nodes (loop-interrupt + OSR triggers) are only meaningful at the
/// loop's back-edge and produce no value used elsewhere.
pub unsafe fn IsSkippableInPeel(node: *mut Node) -> bool {
    NodeBase::Is::<{ NodeBase::opcode_of_HandleNoHeapWritesInterrupt }>(node as *const NodeBase)
        || NodeBase::Is::<{ NodeBase::opcode_of_ReduceInterruptBudgetForLoop }>(node as *const NodeBase)
}

/// TODO(victorgomes): This might be too conservative. To investigate.
/// Returns true if cloning `node` would corrupt graph-level bookkeeping that
/// the peeler cannot replicate (escape/elide maps for allocations, context
/// allocation tracking, etc.). Conservative; opcodes get added here as their
/// side tables are understood.
pub unsafe fn NodeHasUntrackableSideState(node: *mut Node) -> bool {
    match NodeBase::opcode(node as *const NodeBase) {
        // TODO(victorgomes): Allocation folding is disabled on turbolev, check if
        // we need to bail for these nodes.
        // TODO(victorgomes): support AllocateElementsArray — peeling a loop that
        // contains it would let the array be allocated only once.
        opcode::kInlinedAllocation
        | opcode::kAllocationBlock
        | opcode::kAllocateElementsArray
        | opcode::kCreateFunctionContext => true,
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
pub unsafe fn RewireDeoptFramePhiRefs_EagerDeoptInfo(
    info: *mut EagerDeoptInfo,
    replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
) {
    EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ab856(
        info,
        &mut RewireDeoptFramePhiRefs_Lambda::<EagerDeoptInfo> { replacements, _of: std::marker::PhantomData },
    );
}

pub unsafe fn RewireDeoptFramePhiRefs_LazyDeoptInfo(
    info: *mut LazyDeoptInfo,
    replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
) {
    LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_e1000(
        info,
        &mut RewireDeoptFramePhiRefs_Lambda::<LazyDeoptInfo> { replacements, _of: std::marker::PhantomData },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireDeoptFramePhiRefs_Lambda<DeoptInfoT> {
    pub replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> RewireDeoptFramePhiRefs_Lambda<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut ValueNode) {
        let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (**slot).base.base);
        if phi.is_null() {
            return;
        }
        let it = raw_hash_set_20a8::container_internal_find_T_const_3522_104d1(
            &raw const (*(*this).replacements).base.base.base,
            &raw const phi,
        );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<
            FlatHashMapPolicy<*mut Phi, *mut Phi>,
            HashEq_Hash<*mut Phi>,
            HashEq_Eq<*mut Phi>,
            pair<*mut Phi, *mut Phi>,
            map_slot_type<*mut Phi, *mut Phi>,
        >(
            &raw const it,
            &raw_hash_set_20a8::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                &raw const (*(*this).replacements).base.base.base,
            ),
        ) {
            return;
        }
        *slot = (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode;
        ValueNode::remove_use(phi as *mut ValueNode);
        ValueNode::add_use(*slot);
    }
}

/// Rewrites a node's input references that match the replacements map.
pub unsafe fn RewireNodeInputs(node: *mut NodeBase, replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq) {
    let mut i: i32 = 0;
    while i < NodeBase::input_count(node) {
        'next: {
            let in_ = NodeBase::input(node, i).node();
            if in_.is_null() {
                break 'next;
            }
            let in_phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*in_).base.base);
            if !in_phi.is_null() {
                let it = raw_hash_set_20a8::container_internal_find_T_const_3522_104d1(
                    &raw const (*replacements).base.base.base,
                    &raw const in_phi,
                );
                if container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
                    FlatHashMapPolicy<*mut Phi, *mut Phi>,
                    HashEq_Hash<*mut Phi>,
                    HashEq_Eq<*mut Phi>,
                    pair<*mut Phi, *mut Phi>,
                    map_slot_type<*mut Phi, *mut Phi>,
                >(
                    &raw const it,
                    &raw_hash_set_20a8::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                        &raw const (*replacements).base.base.base,
                    ),
                ) {
                    NodeBase::change_input(
                        node,
                        i,
                        (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode,
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

/// Rewrites every successor target of `control` from `from` to `to` in place.
/// Returns the number of edges retargeted.
pub unsafe fn RetargetControlSuccessors(control: *mut ControlNode, from: *mut BasicBlock, to: *mut BasicBlock) {
    let uc = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
    if !uc.is_null() {
        if UnconditionalControlNode::target(uc) == from {
            UnconditionalControlNode::set_target(uc, to);
        }
    } else {
        let br = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
        if !br.is_null() {
            if BranchControlNode::if_true(br) == from {
                BranchControlNode::set_if_true(br, to);
            }
            if BranchControlNode::if_false(br) == from {
                BranchControlNode::set_if_false(br, to);
            }
        } else {
            let sw = NodeBase::TryCast::<Switch, { NodeBase::opcode_of_Switch }>(control as *mut NodeBase);
            if !sw.is_null() {
                let mut i: i32 = 0;
                while i < Switch::size(sw) {
                    if BasicBlockRef::block_ptr(Switch::targets(sw).offset(i as isize)) == from {
                        BasicBlockRef::set_block_ptr(Switch::targets(sw).offset(i as isize), to);
                    }
                    i = i.wrapping_add(1);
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
    pub unsafe fn ResolveLoopHeader(this: *mut Self) {
        let range_1 = Graph::blocks((*this).graph_);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            if !BasicBlock::is_loop(block) {
                continue;
            }
            if !BasicBlock::is_dead(block)
                && !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block))
            {
                ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
                    &raw mut (*this).loop_headers_,
                    &raw const block,
                );
            }
            let header_offset = LoopHeaderBytecodeOffset(block);
            let unit = MergePointInterpreterFrameState::unit(BasicBlock::state(block));
            let it = find_if_MaglevLoopPeelInfo_ptr_Lambda(
                ZoneVector::<MaglevLoopPeelInfo>::begin(Graph::peelable_loops((*this).graph_)),
                ZoneVector::<MaglevLoopPeelInfo>::end(Graph::peelable_loops((*this).graph_)),
                MaglevLoopPeeler_ResolveLoopHeader_Lambda { unit, header_offset },
            );
            if it != ZoneVector::<MaglevLoopPeelInfo>::end(Graph::peelable_loops((*this).graph_)) {
                (*it).header = block;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ResolveLoopHeader_Lambda {
    pub unit: *const MaglevCompilationUnit,
    pub header_offset: i32,
}

impl MaglevLoopPeeler_ResolveLoopHeader_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, info: *const MaglevLoopPeelInfo) -> bool {
        (*info).unit == (*this).unit && (*info).loop_header_offset == (*this).header_offset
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
    ///     past any existing kEdgeSplit pass-through to find the real downstream
    ///     block and recording the absorbed edge-split as `original_es`.
    /// TODO(victorgomes): finding the body by walking backward from the back-edge
    /// (à la Turboshaft's LoopFinder) is more precise than this forward RPO walk
    /// (e.g. it wouldn't count a block reached only via a `break` as in-loop);
    /// switch to it in a follow-up.
    /// Bails on:
    ///   - a nested loop in the body (a body block that is itself a loop header);
    ///     this is what restricts peeling to innermost loops,
    ///   - a body block with attached exception handlers.
    pub unsafe fn BuildLoopInfo(
        ret: *mut __Cr_optional_695cf<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>,
        this: *mut Self,
        header: *mut BasicBlock,
    ) {
        let header_offset = LoopHeaderBytecodeOffset(header);
        // ResolveLoopHeader only tags loop blocks, and Run() rejects dead headers.
        rt::local!(loop_, MaglevLoopPeeler_LoopInfo);
        MaglevLoopPeeler_LoopInfo::ctor(loop_, Self::zone(this));
        let _loop = rt::guard(loop_);
        (*loop_).preheader = BasicBlock::forward_predecessor(header);
        let backedge = BasicBlock::backedge_predecessor(header);
        // With predecessor_count == 2 and a fully-merged loop, both slots are set.
        // backedge_predecessor() is the last predecessor, the back-edge by
        // construction, so its control is a JumpLoop.
        // Walk RPO from header to backedge inclusive. For a reducible innermost
        // loop, body == RPO[header..backedge]. Build body and body_set in one
        // pass; bail on nested loops and irreducible entry blocks. After the
        // walk, body.front() == header and body.back() == backedge.
        let mut it = __Cr_find_T_T_T_232_68ed5::<BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(Graph::blocks((*this).graph_)),
            ZoneVector::<*mut BasicBlock>::end(Graph::blocks((*this).graph_)),
            &raw const header,
        );
        ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(&raw mut (*loop_).body, &raw const header);
        raw_hash_set_4215::insert_BasicBlock_ptr_0(&raw mut (*loop_).body_set.base.base, &raw const header);
        if header == backedge {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i8_array_ref::<23>(
                        TraceLogger::op_shl_i32(
                            TraceLogger::op_shl_i8_array_ref::<2>(
                                TraceLogger::op_shl_TraceColor(
                                    TraceLogger::op_shl_i8_array_ref::<16>(
                                        t_1.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    trace_color::kDarkRed,
                                ),
                                c"@".as_ptr() as *const [i8; 2],
                            ),
                            header_offset,
                        ),
                        c": skip (infinite loop)".as_ptr() as *const [i8; 23],
                    );
                }
            }
            *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        it = it.add(1); // Skip header.
        loop {
            let mut b = *it;
            if BasicBlock::is_loop(b) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_2, TraceLogger);
                        TraceLogger::ctor(t_2.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<23>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_2.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (not innermost)".as_ptr() as *const [i8; 23],
                        );
                    }
                }
                *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            // Reducible-entry: for a reducible loop, every predecessor of a
            // non-header body block is itself a body block at an earlier RPO
            // position — i.e., already in body_set. In Maglev an irreducible entry
            // only comes from resumable generators, which we already skip.
            ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(&raw mut (*loop_).body, &raw const b);
            raw_hash_set_4215::insert_BasicBlock_ptr_0(&raw mut (*loop_).body_set.base.base, &raw const b);
            let is_3 = *it != backedge;
            it = it.add(1);
            if !is_3 {
                break;
            }
        }
        // Classify out-of-body successor edges and collect exit edges.
        for mut b in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*loop_).body),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*loop_).body),
        ) {
            // TODO(victorgomes): support a catch block inside the loop body; its
            // exception merge state needs cloning support in CloneBodySubgraph.
            if BasicBlock::has_state(b) && MergePointInterpreterFrameState::is_exception_handler(BasicBlock::state(b)) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_4, TraceLogger);
                        TraceLogger::ctor(t_4.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<34>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_4.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (catch block in loop body)".as_ptr() as *const [i8; 34],
                        );
                    }
                }
                *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            // For each successor outside the body, record an ExitEdge.
            // If the exit edge is already an edge split, then the original iteration
            // has to funnel through the PEM after peeling. So instead of later
            // inserting a second edge-split, walk past the existing one to the real
            // downstream target and absorb it as `original_es` (its Jump gets
            // retargeted to the PEM in WireExitControl).
            BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_32d9b(
                b,
                &mut MaglevLoopPeeler_BuildLoopInfo_Lambda { loop_, b: &raw mut b },
            );
        }
        // A loop with no exit edges never leaves via a forward edge: either a truly
        // infinite loop (e.g. `while (true)` with no break/return), or a loop whose
        // only way out is terminal control (return/throw/deopt, which isn't a
        // successor edge leaving the body).
        if ZoneVector::<MaglevLoopPeeler_ExitEdge>::empty(&raw const (*loop_).exits) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_5, TraceLogger);
                    TraceLogger::ctor(t_5.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i8_array_ref::<23>(
                        TraceLogger::op_shl_i32(
                            TraceLogger::op_shl_i8_array_ref::<2>(
                                TraceLogger::op_shl_TraceColor(
                                    TraceLogger::op_shl_i8_array_ref::<16>(
                                        t_5.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    trace_color::kDarkRed,
                                ),
                                c"@".as_ptr() as *const [i8; 2],
                            ),
                            header_offset,
                        ),
                        c": skip (no exit edges)".as_ptr() as *const [i8; 23],
                    );
                }
            }
            *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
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
            ZoneVector::<MaglevLoopPeeler_ExitEdge>::begin(&raw mut (*loop_).exits),
            ZoneVector::<MaglevLoopPeeler_ExitEdge>::end(&raw mut (*loop_).exits),
        ) {
            if BasicBlock::has_phi((*e).target) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_6, TraceLogger);
                        TraceLogger::ctor(t_6.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<30>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_6.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (exit target has phis)".as_ptr() as *const [i8; 30],
                        );
                    }
                }
                *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            if (*ZoneVector::<MaglevLoopPeeler_ExitEdge>::front(&raw mut (*loop_).exits)).target != (*e).target {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_7, TraceLogger);
                        TraceLogger::ctor(t_7.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<47>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_7.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (multiple distinct no-phi exit targets)".as_ptr() as *const [i8; 47],
                        );
                    }
                }
                *ret = __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
        }
        __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::ctor_LoopInfo_0(ret, loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_BuildLoopInfo_Lambda {
    pub loop_: *mut MaglevLoopPeeler_LoopInfo,
    pub b: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_BuildLoopInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        if raw_hash_set_4215::container_internal_contains_T_const_3528_f9af7(
            &raw const (*(*this).loop_).body_set.base.base,
            &raw const succ,
        ) {
            return;
        }
        let mut edge = MaglevLoopPeeler_ExitEdge::new();
        edge.src = *(*this).b;
        if BasicBlock::is_edge_split_block(succ) {
            edge.original_es = succ;
            edge.target = UnconditionalControlNode::target(NodeBase::Cast::<Jump>(
                BasicBlock::control_node(succ) as *mut NodeBase
            ) as *const UnconditionalControlNode);
        } else {
            edge.original_es = std::ptr::null_mut::<BasicBlock>();
            edge.target = succ;
        }
        if BasicBlock::has_state(edge.target) && BasicBlock::is_merge_block(edge.target) {
            // Record the exit's slot in the merge target's predecessor array:
            // RewireLoopConnections anchors the PEM at the lowest such slot and
            // removes the others; BuildPeelExitMerge folds it into pem_pred_id.
            let immediate_pred: *mut BasicBlock =
                if !edge.original_es.is_null() { edge.original_es } else { *(*this).b };
            let predecessor_id = BasicBlock::get_predecessor_index(edge.target, immediate_pred);
            edge.predecessor_id = predecessor_id;
        } else {
            edge.predecessor_id = -1;
        }
        ZoneVector::<MaglevLoopPeeler_ExitEdge>::internal_push_back_T_8c5cf(
            &raw mut (*(*this).loop_).exits,
            &raw const edge,
        );
    }
}

impl MaglevLoopPeeler {
    pub unsafe fn IsCloneable(this: *const Self, loop_: *mut MaglevLoopPeeler_LoopInfo) -> bool {
        let header_offset = LoopHeaderBytecodeOffset(MaglevLoopPeeler_LoopInfo::header(loop_));
        // Collect every value defined in the loop body so the walk further below can
        // reject any body value that is used outside the body (peeling would break
        // its dominance on the body-skipped path), and so PeelLoop can prune them
        // from other loops' saved backedge KNAs.
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*loop_).body),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*loop_).body),
        ) {
            if !BasicBlock::is_loop(block) && BasicBlock::has_phi(block) {
                let range_2 = BasicBlock::phis(block);
                let mut begin_2 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_2);
                let end_2 = ThreadedListBase_Phi_EmptyBase::end(range_2);
                while !begin_2.op_eq(end_2) {
                    let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                    raw_hash_set_80a2::container_internal_insert_Phi_ptr_0_Phi_ptr_ref_3121_ed8a0(
                        &raw mut (*loop_).body_values.base.base,
                        &raw const phi,
                    );
                    ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_2);
                }
            }
            let range_3 = BasicBlock::nodes(block);
            for node in rt::values(ZoneVector::<*mut Node>::begin(range_3), ZoneVector::<*mut Node>::end(range_3)) {
                if node.is_null() {
                    continue;
                }
                if IsSkippableInPeel(node) {
                    continue;
                }
                // TODO(victorgomes): support throwable nodes with a live catch block;
                // cloning one means cloning/sharing the catch block and its exception
                // merge state. Nodes with no live catch edge (no handler / lazy-deopt)
                // are cloned; see RemapClonedExceptionHandlerInfo.
                if NodeBase::properties(node as *const NodeBase).can_throw() {
                    let info = NodeBase::exception_handler_info(node as *mut NodeBase);
                    if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
                        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                            && Tracer::IsEnabled(&raw const (*this).tracer_)
                        {
                            {
                                rt::temp!(t_1, TraceLogger);
                                TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_const_i8_ptr(
                                        TraceLogger::op_shl_i8_array_ref::<46>(
                                            TraceLogger::op_shl_i32(
                                                TraceLogger::op_shl_i8_array_ref::<2>(
                                                    TraceLogger::op_shl_TraceColor(
                                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                                            t_1.live(),
                                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                                        ),
                                                        trace_color::kDarkRed,
                                                    ),
                                                    c"@".as_ptr() as *const [i8; 2],
                                                ),
                                                header_offset,
                                            ),
                                            c": skip (throwable node with live catch block ".as_ptr()
                                                as *const [i8; 46],
                                        ),
                                        OpcodeToString(NodeBase::opcode(node as *const NodeBase)),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                );
                            }
                        }
                        return false;
                    }
                }
                if NodeHasUntrackableSideState(node) {
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::temp!(t_3, TraceLogger);
                            TraceLogger::ctor(t_3.p(), &raw const (*this).tracer_);
                            TraceLogger::op_shl_i8_array_ref::<24>(
                                TraceLogger::op_shl_const_i8_ptr(
                                    TraceLogger::op_shl_i8_array_ref::<26>(
                                        TraceLogger::op_shl_i32(
                                            TraceLogger::op_shl_i8_array_ref::<2>(
                                                TraceLogger::op_shl_TraceColor(
                                                    TraceLogger::op_shl_i8_array_ref::<16>(
                                                        t_3.live(),
                                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                                    ),
                                                    trace_color::kDarkRed,
                                                ),
                                                c"@".as_ptr() as *const [i8; 2],
                                            ),
                                            header_offset,
                                        ),
                                        c": skip (uncloneable node ".as_ptr() as *const [i8; 26],
                                    ),
                                    OpcodeToString(NodeBase::opcode(node as *const NodeBase)),
                                ),
                                c"untrackable side state)".as_ptr() as *const [i8; 24],
                            );
                        }
                    }
                    return false;
                }
                let v = NodeBase::TryCast_ValueNode(node as *mut NodeBase);
                if !v.is_null() {
                    raw_hash_set_80a2::insert_ValueNode_ptr_0(&raw mut (*loop_).body_values.base.base, &raw const v);
                }
            }
            let control = BasicBlock::control_node(block);
            if block != MaglevLoopPeeler_LoopInfo::backedge(loop_) {
                if NodeBase::Is::<{ NodeBase::opcode_of_Switch }>(control as *const NodeBase) {
                    // TODO(victorgomes): Support Switch control nodes in loop peeling.
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::temp!(t_5, TraceLogger);
                            TraceLogger::ctor(t_5.p(), &raw const (*this).tracer_);
                            TraceLogger::op_shl_i8_array_ref::<41>(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::op_shl_i8_array_ref::<2>(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::op_shl_i8_array_ref::<16>(
                                                t_5.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkRed,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    header_offset,
                                ),
                                c": skip (unsupported switch control node)".as_ptr() as *const [i8; 41],
                            );
                        }
                    }
                    return false;
                }
                if NodeBase::Is::<{ NodeBase::opcode_of_Throw }>(control as *const NodeBase)
                    && ExceptionHandlerInfo::HasExceptionHandler(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                    && !ExceptionHandlerInfo::ShouldLazyDeopt(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                {
                    // TODO(victorgomes): Support live catch blocks.
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::temp!(t_6, TraceLogger);
                            TraceLogger::ctor(t_6.p(), &raw const (*this).tracer_);
                            TraceLogger::op_shl_i8_array_ref::<49>(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::op_shl_i8_array_ref::<2>(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::op_shl_i8_array_ref::<16>(
                                                t_6.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkRed,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    header_offset,
                                ),
                                c": skip (unsupported throw with live catch block)".as_ptr() as *const [i8; 49],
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
        if raw_hash_set_80a2::empty(&raw const (*loop_).body_values.base.base) {
            return true;
        }
        let mut is_body_value = MaglevLoopPeeler_IsCloneable_Lambda_527 { loop_ };
        let range_4 = Graph::blocks((*this).graph_);
        for b in rt::values(ZoneVector::<*mut BasicBlock>::begin(range_4), ZoneVector::<*mut BasicBlock>::end(range_4))
        {
            if raw_hash_set_4215::container_internal_contains_T_const_3528_f9af7(
                &raw const (*loop_).body_set.base.base,
                &raw const b,
            ) {
                continue;
            }
            if BasicBlock::is_dead(b) {
                continue;
            }
            let mut uses_body_value = false;
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9eb96(
                b,
                &mut MaglevLoopPeeler_IsCloneable_Lambda_537 {
                    is_body_value: &raw mut is_body_value,
                    uses_body_value: &raw mut uses_body_value,
                },
            );
            if uses_body_value {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_7, TraceLogger);
                        TraceLogger::ctor(t_7.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<36>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_7.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (body value used downstream)".as_ptr() as *const [i8; 36],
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
pub struct MaglevLoopPeeler_IsCloneable_Lambda_527 {
    pub loop_: *mut MaglevLoopPeeler_LoopInfo,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_527 {
    #[inline]
    pub unsafe fn call(this: *const Self, in_: *mut ValueNode) -> bool {
        if in_.is_null() {
            return false;
        }
        raw_hash_set_80a2::container_internal_contains_T_const_3528_f9af7(
            &raw const (*(*this).loop_).body_values.base.base,
            &raw const in_,
        ) || raw_hash_set_80a2::container_internal_contains_T_const_3528_f9af7(
            &raw const (*(*this).loop_).body_values.base.base,
            &ValueNode::UnwrapIdentitiesAndPhis(in_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_537 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(n) {
            if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, NodeBase::input(n, i).node()) {
                *(*this).uses_body_value = true;
            }
            i = i.wrapping_add(1);
        }
        // Deopt frames also reference body values; a downstream frame-state
        // reference to a body value breaks dominance on the body-skipped path
        // just like a regular input would.
        if NodeBase::properties(n).has_eager_deopt_info() {
            EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_b3201(
                NodeBase::eager_deopt_info(n),
                &mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f4042(
                NodeBase::lazy_deopt_info(n),
                &mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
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
    ///                │ Body │  │ LoopExit│  │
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
    ///                        │ LoopExit │
    ///                        └──────────┘
    ///
    /// Multi-exit note: exits that share the same downstream target SHARE
    /// a PEM. For K exits all going to the same merge target T, the peeler
    /// builds ONE PEM with 2K predecessors and 2K-input phis.
    pub unsafe fn PeelLoop(this: *mut Self, loop_: *const MaglevLoopPeeler_LoopInfo) {
        rt::local!(ctx, MaglevLoopPeeler_PeelContext);
        MaglevLoopPeeler_PeelContext::ctor(ctx, loop_, Self::zone(this));
        let _ctx = rt::guard(ctx);
        Self::CloneBodySubgraph(this, ctx);
        Self::BuildPeelExitMerge(this, ctx);
        Self::WireExitControl(this, ctx);
        Self::CloneLoopBodyControl(this, ctx);
        Self::RewireDownstreamPhiRefs(this, ctx);
        Self::RetargetOriginalLoopExits(this, ctx);
        Self::RewireLoopConnections(this, ctx);
        Self::SplicePeeledBlocks(this, ctx);
        if Graph::may_have_unreachable_blocks((*this).graph_) {
            Graph::RemoveUnreachableBlocks((*this).graph_);
        }
        let mut begin_1 = raw_hash_set_80a2::begin_const::<*mut ValueNode>(&raw const (*loop_).body_values.base.base);
        let end_1 = raw_hash_set_80a2::end_const::<*mut ValueNode>(&raw const (*loop_).body_values.base.base);
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
            FlatHashSetPolicy<*mut ValueNode>,
            HashEq_Hash<*mut ValueNode>,
            HashEq_Eq<*mut ValueNode>,
            *mut ValueNode,
            *mut ValueNode,
        >(&raw const begin_1, &raw const end_1)
        {
            let mut v = *raw_hash_set_80a2_const_iterator::container_internal_op_deref_const_c9eb9(&raw const begin_1);
            raw_hash_set_b329::emplace_2fc8(
                &raw mut (*this).peeled_body_values_.base.base.base,
                &raw mut v,
                &mut MaglevLoopPeeler_LoopInfo::header(loop_),
            );
            raw_hash_set_80a2_const_iterator::op_inc(&raw mut begin_1);
        }
        MergePointInterpreterFrameState::set_is_loop_with_peeled_iteration(BasicBlock::state(
            MaglevLoopPeeler_LoopInfo::header(loop_),
        ));
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
            && Tracer::IsEnabled(&raw const (*this).tracer_)
        {
            {
                rt::temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                TraceLogger::op_shl_usize(
                    TraceLogger::op_shl_i8_array_ref::<18>(
                        TraceLogger::op_shl_usize(
                            TraceLogger::op_shl_i8_array_ref::<16>(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::op_shl_i8_array_ref::<2>(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::op_shl_i8_array_ref::<16>(
                                                t_1.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkGreen,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    LoopHeaderBytecodeOffset(MaglevLoopPeeler_LoopInfo::header(loop_)),
                                ),
                                c": peeled (body=".as_ptr() as *const [i8; 16],
                            ),
                            ZoneVector::<*mut BasicBlock>::size(&raw const (*loop_).body),
                        ),
                        c" block(s), exits=".as_ptr() as *const [i8; 18],
                    ),
                    ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*loop_).exits),
                );
            }
        }
    }

    /// Allocate one cloned BB per body block, then clone internal merge-block phis
    /// and non-control nodes. Populates ctx.block_map and ctx.value_map (with header
    /// phis pre-seeded to their pre-header inputs).
    pub unsafe fn CloneBodySubgraph(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        // Header phis resolve to their pre-header input.
        if BasicBlock::has_phi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)) {
            let range_1 = BasicBlock::phis(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                *raw_hash_map_d3fc::op_index_Phi_ptr_ref_8bae(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                    Phi::forward_edge(phi);
                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
            }
        }
        // Allocate one cloned block per body block, in RPO order.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            if block == MaglevLoopPeeler_LoopInfo::header((*ctx).loop_) {
                let preds = Zone::AllocateArray::<*mut BasicBlock>(Self::zone(this), 1);
                *preds.add(0) = (*(*ctx).loop_).preheader;
                let state = MergePointInterpreterFrameState::NewForPeel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    1,
                );
                let cloned_block = Zone::internal_New_T_102_41a51::<BasicBlock>(
                    Self::zone(this),
                    BasicBlock::new(state, Self::zone(this)),
                );
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) = cloned_block;
            } else if BasicBlock::is_merge_block(block) {
                let predecessor_count = BasicBlock::predecessor_count(block);
                let preds = Zone::AllocateArray::<*mut BasicBlock>(Self::zone(this), predecessor_count as usize);
                for i in 0..predecessor_count {
                    *preds.offset(i as isize) = *raw_hash_map_9858::at(
                        &raw mut (*ctx).block_map.base.base,
                        &BasicBlock::predecessor_at(block, i),
                    );
                }
                let state = MergePointInterpreterFrameState::NewForPeel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    predecessor_count,
                );
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) =
                    Zone::internal_New_T_102_41a51::<BasicBlock>(
                        Self::zone(this),
                        BasicBlock::new(state, Self::zone(this)),
                    );
            } else {
                // kOther or kEdgeSplit: single predecessor.
                let cloned_block = Zone::internal_New_T_102_41a51::<BasicBlock>(
                    Self::zone(this),
                    BasicBlock::new(
                        /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                        Self::zone(this),
                    ),
                );
                let pred = BasicBlock::predecessor(block);
                BasicBlock::set_predecessor(
                    cloned_block,
                    *raw_hash_map_9858::at(&raw mut (*ctx).block_map.base.base, &raw const pred),
                );
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) = cloned_block;
            }
        }
        // Clone nodes per block.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            let dst_block = *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block);
            // Clone phis at internal merge blocks.
            if block != MaglevLoopPeeler_LoopInfo::header((*ctx).loop_) && BasicBlock::has_phi(block) {
                let range_4 = BasicBlock::phis(block);
                let mut begin_4 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_4);
                let end_4 = ThreadedListBase_Phi_EmptyBase::end(range_4);
                while !begin_4.op_eq(end_4) {
                    let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_4);
                    let input_count = NodeBase::input_count(&raw const (*phi).base.base);
                    let clone_phi = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__57a71(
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
                            Remap(&raw const (*ctx).value_map, NodeBase::input(&raw mut (*phi).base.base, i).node()),
                        );
                    }
                    ThreadedListBase_Phi_EmptyBase::Add(
                        MergePointInterpreterFrameState::phis(BasicBlock::state(dst_block)),
                        clone_phi,
                    );
                    *raw_hash_map_d3fc::op_index_Phi_ptr_ref_8bae(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                        clone_phi as *mut ValueNode;
                    RegisterClonedNode((*this).graph_, &raw mut (*clone_phi).base.base, &raw const (*phi).base.base);
                    ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_4);
                }
            }
            ZoneVector::<*mut Node>::internal_reserve_usize_5e1d3(
                BasicBlock::nodes(dst_block),
                ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)),
            );
            let range_5 = BasicBlock::nodes(block);
            for node in rt::each(ZoneVector::<*mut Node>::begin(range_5), ZoneVector::<*mut Node>::end(range_5)) {
                if (*node).is_null() {
                    continue;
                }
                // This loop is being peeled now. A %AssertPeeled marker asserts exactly
                // that, so drop it from the original body (so it never reaches the
                // Turbolev backend) and don't clone it into the peeled iteration. A
                // %AssertNotPeeled marker asserts the opposite, so peeling violates it.
                let assert_peeled =
                    NodeBase::TryCast::<AssertPeeled, { NodeBase::opcode_of_AssertPeeled }>(*node as *mut NodeBase);
                if !assert_peeled.is_null() {
                    if !AssertPeeled::expect_peeled(assert_peeled) {
                        rt::fatal!(V8_Fatal, c"%%AssertNotPeeled: loop was peeled");
                    }
                    *node = std::ptr::null_mut::<Node>();
                    continue;
                }
                if IsSkippableInPeel(*node) {
                    continue;
                }
                // Don't clone Identity nodes; fold each one away by mapping it to its
                // underlying value. That value may itself be defined earlier in the body
                // and thus already cloned, so Remap it to the clone (Remap leaves
                // loop-invariant values unchanged).
                if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(*node as *const NodeBase) {
                    let mut identity = NodeBase::Cast::<ValueNode>(*node as *mut NodeBase);
                    *raw_hash_map_d3fc::op_index_3149(&raw mut (*ctx).value_map.base.base, &raw mut identity) =
                        Remap(&raw const (*ctx).value_map, ValueNode::UnwrapIdentities(identity));
                    continue;
                }
                let cloned = CloneNodeWithRemap(*node, &raw const (*ctx).value_map, Self::zone(this));
                NodeBase::set_owner(cloned as *mut NodeBase, dst_block);
                RemapClonedExceptionHandlerInfo(*node as *mut NodeBase, cloned as *mut NodeBase);
                ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(BasicBlock::nodes(dst_block), &raw const cloned);
                let vn = NodeBase::TryCast_ValueNode(cloned as *mut NodeBase);
                if !vn.is_null() {
                    *raw_hash_map_d3fc::op_index_ValueNode_ptr_2e69(
                        &raw mut (*ctx).value_map.base.base,
                        &mut NodeBase::Cast::<ValueNode>(*node as *mut NodeBase),
                    ) = vn;
                }
                RegisterClonedNode((*this).graph_, cloned as *mut NodeBase, *node as *const NodeBase);
            }
            // Control nodes are cloned later, in CloneLoopBodyControl, because a
            // cloned control node may target blocks/merges not created yet.
        }
    }

    /// For each exit edge, allocate edge-split blocks (Branch sources only) and a
    /// single shared PEM. The PEM gets one phi per loop-header phi, with the same
    /// owner: for every exit it merges the loop-entry value (the header phi's
    /// pre-header input, on the peeled path) with the header phi itself (on the
    /// original path). Mirroring the header phis this way lets the downstream rewire
    /// redirect each header-phi use to its PEM phi. All exits target the same no-phi
    /// block (BuildLoopInfo guarantees this). Populates ctx.exit_edge_splits,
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
    pub unsafe fn BuildPeelExitMerge(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        // Allocate cloned_es / original_es per exit and classify the original side.
        let mut i: usize = 0;
        while i < ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge =
                    ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*ctx).loop_).exits, i);
                let cloned_src = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                let src_is_branch =
                    NodeBase::Is_BranchControlNode(BasicBlock::control_node((*exit_edge).src) as *const NodeBase);
                let splits =
                    ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::op_index(&raw mut (*ctx).exit_edge_splits, i);
                if !src_is_branch {
                    // Jump source: no edge split; the original Jump retargets to the PEM.
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kNone;
                    break 'next;
                }
                (*splits).cloned_es = Zone::internal_New_T_102_41a51::<BasicBlock>(
                    Self::zone(this),
                    BasicBlock::new(
                        /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                        Self::zone(this),
                    ),
                );
                BasicBlock::set_predecessor((*splits).cloned_es, cloned_src);
                if !(*exit_edge).original_es.is_null() {
                    // Absorb the pre-existing kEdgeSplit on the original side.
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kExisting;
                    (*splits).original_es = (*exit_edge).original_es;
                } else {
                    // The Branch's exit-side targets a single-predecessor block (split-edge
                    // form inserts no kEdgeSplit there). Allocate one, because the post-peel
                    // PEM is a merge that the original Branch now feeds. (A non-merge target
                    // has a single predecessor inherently; a merge target must have exactly
                    // one, else split-edge form would have inserted a kEdgeSplit.)
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kNew;
                    (*splits).original_es = Zone::internal_New_T_102_41a51::<BasicBlock>(
                        Self::zone(this),
                        BasicBlock::new(
                            /* state */ std::ptr::null_mut::<MergePointInterpreterFrameState>(),
                            Self::zone(this),
                        ),
                    );
                    BasicBlock::set_predecessor((*splits).original_es, (*exit_edge).src);
                }
            }
            i = i.wrapping_add(1);
        }
        // Initialize the single exit target. BuildLoopInfo guarantees
        // at least one exit, every exit's target is no-phi, and all share the
        // same target.
        (*ctx).exit_target =
            (*ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*ctx).loop_).exits, 0)).target;
        // Build the PEM with header-phi-mirror phis.
        let exit_edge_count = ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*ctx).loop_).exits) as i32;
        let pem_preds =
            Zone::AllocateArray::<*mut BasicBlock>(Self::zone(this), 2i32.wrapping_mul(exit_edge_count) as usize);
        // The PEM's predecessors alternate per exit: slot 2*idx is the peeled side,
        // 2*idx+1 the original side. pem_pred_id tracks the lowest slot the exits
        // occupy in a (merge) exit target; that becomes the PEM's anchor slot.
        let mut pem_pred_id: i32 = i32::MAX;
        for idx in 0..exit_edge_count {
            let exit_edge =
                ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*ctx).loop_).exits, idx as usize);
            let exit_splits =
                ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::op_index(&raw mut (*ctx).exit_edge_splits, idx as usize)
                    as *const MaglevLoopPeeler_ExitEdgeSplits;
            if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNone {
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize) = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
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
        let mut pem_state = MergePointInterpreterFrameState::NewForPeel(
            MergePointInterpreterFrameState::unit(BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_))),
            BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)),
            pem_preds,
            2i32.wrapping_mul(exit_edge_count),
        );
        (*ctx).pem = Zone::internal_New_T_102_41a51::<BasicBlock>(
            Self::zone(this),
            BasicBlock::new(pem_state, Self::zone(this)),
        );
        (*ctx).pem_pred_id = if BasicBlock::has_state((*ctx).exit_target) { pem_pred_id } else { 0 };
        if BasicBlock::has_phi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)) {
            let range_1 = BasicBlock::phis(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                // The peeled-path value of a header phi is its pre-header input — exactly
                // what CloneBodySubgraph seeds into value_map for the header phis.
                let pem_phi = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__57a71(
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
                ThreadedListBase_Phi_EmptyBase::Add(MergePointInterpreterFrameState::phis(pem_state), pem_phi);
                RegisterIfLabelled((*this).graph_, &raw mut (*pem_phi).base.base);
                *raw_hash_map_9039::op_index_Phi_ptr_ref_0490(
                    &raw mut (*ctx).header_phi_to_pem_phi.base.base,
                    &raw mut phi,
                ) = pem_phi;
                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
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
    pub unsafe fn WireExitControl(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let build_jump = MaglevLoopPeeler_WireExitControl_Lambda { this_: this };
        // Wire the per-exit edge-splits into the PEM. Predecessor slots alternate:
        // the peeled side at 2*i, the original side at 2*i + 1. kNone (Jump source)
        // has no edge split here; its original Jump is retargeted to the PEM in
        // RetargetOriginalLoopExits.
        let mut i: usize = 0;
        while i < ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge =
                    ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*ctx).loop_).exits, i);
                let exit_splits =
                    ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::op_index(&raw mut (*ctx).exit_edge_splits, i)
                        as *const MaglevLoopPeeler_ExitEdgeSplits;
                if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNone {
                    break 'next;
                }
                let peeled_slot: i32 = 2i32.wrapping_mul(i as i32);
                let cloned_src = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                // Peeled side: cloned_es -> PEM at peeled_slot.
                MaglevLoopPeeler_WireExitControl_Lambda::call(
                    &raw const build_jump,
                    (*exit_splits).cloned_es,
                    (*ctx).pem,
                    peeled_slot,
                );
                BasicBlock::set_edge_split_block((*exit_splits).cloned_es, cloned_src);
                // Original side: original_es -> PEM at peeled_slot + 1. For a freshly
                // allocated split (kNew) emit the Jump now; for an absorbed existing
                // kEdgeSplit (kExisting) retarget its Jump. (Mutations of the ORIGINAL
                // Branch's exit-side are deferred to RetargetOriginalLoopExits.)
                if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNew {
                    MaglevLoopPeeler_WireExitControl_Lambda::call(
                        &raw const build_jump,
                        (*exit_splits).original_es,
                        (*ctx).pem,
                        peeled_slot.wrapping_add(1),
                    );
                    BasicBlock::set_edge_split_block((*exit_splits).original_es, (*exit_edge).src);
                } else {
                    let existing_jmp =
                        NodeBase::Cast::<Jump>(BasicBlock::control_node((*exit_splits).original_es) as *mut NodeBase);
                    UnconditionalControlNode::set_target(&raw mut (*existing_jmp).base.base.base.base, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(
                        &raw mut (*existing_jmp).base.base.base.base,
                        peeled_slot.wrapping_add(1),
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        // PEM → target Jump. predecessor_id is 0 for kEdgeSplit/kOther targets,
        // and the group's pem_pred_id for kMerge no-phi targets (after
        // compaction the PEM occupies that slot).
        MaglevLoopPeeler_WireExitControl_Lambda::call(
            &raw const build_jump,
            (*ctx).pem,
            (*ctx).exit_target,
            if BasicBlock::has_state((*ctx).exit_target) { (*ctx).pem_pred_id } else { 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_WireExitControl_Lambda {
    pub this_: *mut MaglevLoopPeeler,
}

impl MaglevLoopPeeler_WireExitControl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        from: *mut BasicBlock,
        to: *mut BasicBlock,
        predecessor_id: i32,
    ) -> *mut Jump {
        let mut ref_ = Zone::internal_New_T_102_41a51::<BasicBlockRef>(
            MaglevLoopPeeler::zone((*this).this_),
            BasicBlockRef::new(),
        );
        let jmp = NodeBase::maglev_New_Zone_ptr_usize_BasicBlockRef_ptr_ref_2083_a7f35(
            MaglevLoopPeeler::zone((*this).this_),
            0,
            &raw mut ref_,
        );
        BasicBlockRef::Bind(ref_, to);
        NodeBase::set_owner(&raw mut (*jmp).base.base.base.base.base.base, from);
        UnconditionalControlNode::set_predecessor_id(&raw mut (*jmp).base.base.base.base, predecessor_id);
        BasicBlock::set_control_node(from, &raw mut (*jmp).base.base.base.base.base);
        RegisterIfLabelled((*(*this).this_).graph_, &raw mut (*jmp).base.base.base.base.base.base);
        jmp
    }
}

impl MaglevLoopPeeler {
    /// Clone the control nodes of all body blocks in the cloned body, and
    /// apply the deferred original-source retargets so that the original
    /// exits now point to original_es / PEM.
    pub unsafe fn CloneLoopBodyControl(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let clone_control_and_remap_inputs = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 { this_: this, ctx };
        let mut find_exit_target = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 { ctx };
        let retarget_successors =
            MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 { ctx, find_exit_target: &raw mut find_exit_target };
        // Emit control for each cloned body block. We do this after node-cloning
        // because the cloned body's control may reference the tail merge.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            let cloned_block = *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block);
            let control = BasicBlock::control_node(block);
            let cloned_control: *mut ControlNode;
            if block == MaglevLoopPeeler_LoopInfo::backedge((*ctx).loop_) {
                // Back-edge: original is JumpLoop. Replace with a CheckpointedJump (not a
                // plain Jump) targeting the original loop header directly at predecessor
                // slot 0 (the forward pre-header slot). The header's pre-header phi
                // inputs get rewired below to consume the cloned-backedge values. It must
                // stay checkpointed: JumpLoop carries a deopt checkpoint that phi
                // untagging depends on -- MaglevPhiRepresentationSelector hoists loop-phi
                // untagging onto the forward predecessor and unconditionally casts its
                // control node to CheckpointedJump. Clone the JumpLoop's checkpoint frame
                // (remapped to the peeled values) into the new node.
                let orig = NodeBase::Cast::<JumpLoop>(control as *mut NodeBase);
                let mut ref_ = Zone::internal_New_T_102_41a51::<BasicBlockRef>(Self::zone(this), BasicBlockRef::new());
                let jump = NodeBase::maglev_New_Zone_ptr_usize_BasicBlockRef_ptr_ref_2083_b1cd9(
                    Self::zone(this),
                    0,
                    &raw mut ref_,
                );
                BasicBlockRef::Bind(ref_, MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
                UnconditionalControlNode::set_predecessor_id(&raw mut (*jump).base.base.base.base, 0);
                let top = CloneDeoptFrame(
                    DeoptInfo::top_frame(
                        NodeBase::eager_deopt_info(&raw mut (*orig).base.base.base.base.base.base) as *mut DeoptInfo
                    ),
                    &raw const (*ctx).value_map,
                    Self::zone(this),
                );
                NodeBase::SetEagerDeoptInfo(
                    &raw mut (*jump).base.base.base.base.base.base,
                    Self::zone(this),
                    top,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info(
                        &raw mut (*orig).base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                );
                cloned_control = &raw mut (*jump).base.base.base.base.base;
            } else {
                cloned_control = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985::call(
                    &raw const clone_control_and_remap_inputs,
                    control,
                );
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032::call(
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
            RegisterClonedNode((*this).graph_, cloned_control as *mut NodeBase, control as *const NodeBase);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 {
    pub this_: *mut MaglevLoopPeeler,
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 {
    #[inline]
    pub unsafe fn call(this: *const Self, control: *mut ControlNode) -> *mut ControlNode {
        let clone: *mut ControlNode = match NodeBase::opcode(control as *const NodeBase) {
            opcode::kSwitch => NodeBase::CloneRaw_Switch(
                NodeBase::Cast::<Switch>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfSmi => NodeBase::CloneRaw_BranchIfSmi(
                NodeBase::Cast::<BranchIfSmi>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfRootConstant => NodeBase::CloneRaw_BranchIfRootConstant(
                NodeBase::Cast::<BranchIfRootConstant>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfToBooleanTrue => NodeBase::CloneRaw_BranchIfToBooleanTrue(
                NodeBase::Cast::<BranchIfToBooleanTrue>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfInt32ToBooleanTrue => NodeBase::CloneRaw_BranchIfInt32ToBooleanTrue(
                NodeBase::Cast::<BranchIfInt32ToBooleanTrue>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfInt32BitwiseAndNonZero => NodeBase::CloneRaw_BranchIfInt32BitwiseAndNonZero(
                NodeBase::Cast::<BranchIfInt32BitwiseAndNonZero>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfIntPtrToBooleanTrue => NodeBase::CloneRaw_BranchIfIntPtrToBooleanTrue(
                NodeBase::Cast::<BranchIfIntPtrToBooleanTrue>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfFloat64ToBooleanTrue => NodeBase::CloneRaw_BranchIfFloat64ToBooleanTrue(
                NodeBase::Cast::<BranchIfFloat64ToBooleanTrue>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => NodeBase::CloneRaw_8d6c(
                NodeBase::Cast::<BranchIfHoleyFloat64ToBooleanTrue>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfFloat64IsHole => NodeBase::CloneRaw_BranchIfFloat64IsHole(
                NodeBase::Cast::<BranchIfFloat64IsHole>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfFloat64IsUndefinedOrHole => NodeBase::CloneRaw_BranchIfFloat64IsUndefinedOrHole(
                NodeBase::Cast::<BranchIfFloat64IsUndefinedOrHole>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfReferenceEqual => NodeBase::CloneRaw_BranchIfReferenceEqual(
                NodeBase::Cast::<BranchIfReferenceEqual>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfInt32Compare => NodeBase::CloneRaw_BranchIfInt32Compare(
                NodeBase::Cast::<BranchIfInt32Compare>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfUint32Compare => NodeBase::CloneRaw_BranchIfUint32Compare(
                NodeBase::Cast::<BranchIfUint32Compare>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfFloat64Compare => NodeBase::CloneRaw_BranchIfFloat64Compare(
                NodeBase::Cast::<BranchIfFloat64Compare>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfUndefinedOrNull => NodeBase::CloneRaw_BranchIfUndefinedOrNull(
                NodeBase::Cast::<BranchIfUndefinedOrNull>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfUndetectable => NodeBase::CloneRaw_BranchIfUndetectable(
                NodeBase::Cast::<BranchIfUndetectable>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfJSReceiver => NodeBase::CloneRaw_BranchIfJSReceiver(
                NodeBase::Cast::<BranchIfJSReceiver>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kBranchIfTypedArrayBounds => NodeBase::CloneRaw_BranchIfTypedArrayBounds(
                NodeBase::Cast::<BranchIfTypedArrayBounds>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kJump => NodeBase::CloneRaw_Jump(
                NodeBase::Cast::<Jump>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kCheckpointedJump => NodeBase::CloneRaw_CheckpointedJump(
                NodeBase::Cast::<CheckpointedJump>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kJumpLoop => NodeBase::CloneRaw_JumpLoop(
                NodeBase::Cast::<JumpLoop>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kAbort => NodeBase::CloneRaw_Abort(
                NodeBase::Cast::<Abort>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kReturn => NodeBase::CloneRaw_Return(
                NodeBase::Cast::<Return>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kDeopt => NodeBase::CloneRaw_Deopt(
                NodeBase::Cast::<Deopt>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            opcode::kThrow => NodeBase::CloneRaw_Throw(
                NodeBase::Cast::<Throw>(control as *mut NodeBase),
                MaglevLoopPeeler::zone((*this).this_),
            ) as *mut ControlNode,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        rt::check!(!clone.is_null(), V8_Fatal, c"(clone) != nullptr");
        let mut i: i32 = 0;
        while i < NodeBase::input_count(clone as *const NodeBase) {
            NodeBase::set_input(
                clone as *mut NodeBase,
                i,
                Remap(&raw const (*(*this).ctx).value_map, NodeBase::input(control as *mut NodeBase, i).node()),
            );
            i = i.wrapping_add(1);
        }
        RemapClonedDeoptInfo(
            control as *mut NodeBase,
            clone as *mut NodeBase,
            &raw const (*(*this).ctx).value_map,
            MaglevLoopPeeler::zone((*this).this_),
        );
        RemapClonedExceptionHandlerInfo(control as *mut NodeBase, clone as *mut NodeBase);
        clone
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
    pub target: *mut BasicBlock,
    pub predecessor_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        block: *mut BasicBlock,
        original_target: *mut BasicBlock,
    ) -> MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
        for i in 0..ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*(*this).ctx).loop_).exits) {
            let exit_edge =
                ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*(*this).ctx).loop_).exits, i);
            if (*exit_edge).src == block {
                let immediate_orig_target: *mut BasicBlock =
                    if !(*exit_edge).original_es.is_null() { (*exit_edge).original_es } else { (*exit_edge).target };
                if immediate_orig_target == original_target {
                    let exit_splits = ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::op_index(
                        &raw mut (*(*this).ctx).exit_edge_splits,
                        i,
                    ) as *const MaglevLoopPeeler_ExitEdgeSplits;
                    if (*exit_splits).kind != maglev_loop_peeler_original_split_kind::kNone {
                        return MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
                            target: (*exit_splits).cloned_es,
                            predecessor_id: 0,
                        };
                    }
                    return MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
                        target: (*(*this).ctx).pem,
                        predecessor_id: 2i32.wrapping_mul(i as i32),
                    };
                }
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
    pub find_exit_target: *mut MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut block: *mut BasicBlock,
        control: *mut ControlNode,
        cloned_control: *mut ControlNode,
    ) {
        let target_for = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
            ctx: (*this).ctx,
            find_exit_target: (*this).find_exit_target,
            block: &raw mut block,
        };
        if NodeBase::Is_BranchControlNode(control as *const NodeBase) {
            let original_br = NodeBase::Cast::<BranchControlNode>(control as *mut NodeBase);
            let cloned_br = NodeBase::Cast::<BranchControlNode>(cloned_control as *mut NodeBase);
            BranchControlNode::set_if_true(
                cloned_br,
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda::call(
                    &raw const target_for,
                    BranchControlNode::if_true(original_br),
                ),
            );
            BranchControlNode::set_if_false(
                cloned_br,
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda::call(
                    &raw const target_for,
                    BranchControlNode::if_false(original_br),
                ),
            );
        } else if NodeBase::Is_UnconditionalControlNode(control as *const NodeBase) {
            let uc = NodeBase::Cast::<UnconditionalControlNode>(control as *mut NodeBase);
            let clone_uc = NodeBase::Cast::<UnconditionalControlNode>(cloned_control as *mut NodeBase);
            let it = raw_hash_set_1ec0::container_internal_find_T_3509_929b7(
                &raw mut (*(*this).ctx).block_map.base.base.base,
                &UnconditionalControlNode::target(uc),
            );
            if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
                FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
                HashEq_Hash<*mut BasicBlock>,
                HashEq_Eq<*mut BasicBlock>,
                pair<*mut BasicBlock, *mut BasicBlock>,
                map_slot_type<*mut BasicBlock, *mut BasicBlock>,
            >(
                &raw const it,
                &raw_hash_set_1ec0::end::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                    &raw mut (*(*this).ctx).block_map.base.base.base,
                ),
            ) {
                UnconditionalControlNode::set_target(
                    clone_uc,
                    (*raw_hash_set_1ec0_iterator::op_arrow(&raw const it)).second,
                );
            } else {
                // Exit edge: target the PEM/edge-split at this exit's slot, not slot 0.
                let cloned_exit = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012::call(
                    (*this).find_exit_target,
                    block,
                    UnconditionalControlNode::target(uc),
                );
                UnconditionalControlNode::set_target(clone_uc, cloned_exit.target);
                UnconditionalControlNode::set_predecessor_id(clone_uc, cloned_exit.predecessor_id);
            }
        } else if NodeBase::Is_TerminalControlNode(control as *const NodeBase) {
            // Terminal control nodes have no successors, nothing to retarget.
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
    pub find_exit_target: *mut MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012,
    pub block: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, original_target: *mut BasicBlock) -> *mut BasicBlock {
        let it = raw_hash_set_1ec0::container_internal_find_T_3509_929b7(
            &raw mut (*(*this).ctx).block_map.base.base.base,
            &raw const original_target,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<*mut BasicBlock, *mut BasicBlock>,
            HashEq_Hash<*mut BasicBlock>,
            HashEq_Eq<*mut BasicBlock>,
            pair<*mut BasicBlock, *mut BasicBlock>,
            map_slot_type<*mut BasicBlock, *mut BasicBlock>,
        >(
            &raw const it,
            &raw_hash_set_1ec0::end::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                &raw mut (*(*this).ctx).block_map.base.base.base,
            ),
        ) {
            return (*raw_hash_set_1ec0_iterator::op_arrow(&raw const it)).second;
        }
        MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012::call(
            (*this).find_exit_target,
            *(*this).block,
            original_target,
        )
        .target
    }
}

impl MaglevLoopPeeler {
    /// Apply deferred mutations to the original loop's exit control nodes (original
    /// Jumps and Branches) now that all cloned body blocks and their control nodes
    /// have been fully emitted. We must defer these mutations until this point so
    /// that CloneLoopBodyControl reads the original control flow topology instead
    /// of the mutated exit topology.
    ///
    /// Before retargeting:
    ///   Branch case:                 Jump case:
    ///     [Src] ──► [Target]           [Src] ──► [Target] (Jump)
    ///
    /// After retargeting:
    ///   Branch case (with fresh ES):  Jump case (retarget to PEM):
    ///     [Src] ──► [Original ES]      [Src] ──► [PEM] (Jump)
    pub unsafe fn RetargetOriginalLoopExits(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let mut i: usize = 0;
        while i < ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*ctx).loop_).exits) {
            let exit_edge =
                ZoneVector::<MaglevLoopPeeler_ExitEdge>::op_index_const(&raw const (*(*ctx).loop_).exits, i);
            let edge_splits =
                ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::op_index(&raw mut (*ctx).exit_edge_splits, i)
                    as *const MaglevLoopPeeler_ExitEdgeSplits;
            match (*edge_splits).kind {
                maglev_loop_peeler_original_split_kind::kNew => {
                    // Freshly allocated original_es: retarget the Branch's exit-side to it.
                    RetargetControlSuccessors(
                        BasicBlock::control_node((*exit_edge).src),
                        (*exit_edge).target,
                        (*edge_splits).original_es,
                    );
                }
                maglev_loop_peeler_original_split_kind::kNone => {
                    // Jump source: retarget the original Jump from exit_edge.target (or
                    // exit_edge.original_es) to the PEM at its original-side slot
                    // (2*i + 1).
                    let uc = NodeBase::Cast::<UnconditionalControlNode>(
                        BasicBlock::control_node((*exit_edge).src) as *mut NodeBase
                    );
                    UnconditionalControlNode::set_target(uc, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(uc, 2i32.wrapping_mul(i as i32).wrapping_add(1));
                    if !(*exit_edge).original_es.is_null() {
                        // A pre-existing kEdgeSplit left over from a folded Branch is now
                        // bypassed on both the peeled and original paths.
                        BasicBlock::set_predecessor((*exit_edge).original_es, std::ptr::null_mut::<BasicBlock>());
                        Graph::set_may_have_unreachable_blocks((*this).graph_, true);
                    }
                }
                maglev_loop_peeler_original_split_kind::kExisting => {
                    // The absorbed kEdgeSplit's Jump was already retargeted to the PEM in
                    // WireExitControl; the original Branch's exit-side still points at the
                    // kEdgeSplit, which is correct. Nothing to do.
                }
                _ => {}
            }
            i = i.wrapping_add(1);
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
    pub unsafe fn RewireLoopConnections(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let clone_back = *raw_hash_map_9858::op_index_BasicBlock_ptr_6d9a(
            &raw mut (*ctx).block_map.base.base,
            &mut MaglevLoopPeeler_LoopInfo::backedge((*ctx).loop_),
        );
        MergePointInterpreterFrameState::set_predecessor_at(
            BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)),
            0,
            clone_back,
        );
        // Update the no-phi target (at most one target block):
        //   - kEdgeSplit/kOther (no merge state): set_predecessor(PEM).
        //   - kMerge: We replace the multiple original loop-exit predecessors
        //     with the single funneling PEM block. To avoid index shifting issues
        //     when calling `RemovePredecessorAt`, we sort the slots in descending
        //     order and anchor the PEM at the lowest predecessor ID (pem_pred_id).
        if !BasicBlock::has_state((*ctx).exit_target) {
            BasicBlock::set_predecessor((*ctx).exit_target, (*ctx).pem);
        } else {
            let mut exit_slots = ZoneVector::<i32>::new(Self::zone(this));
            ZoneVector::<i32>::internal_reserve_usize_5e1d3(
                &raw mut exit_slots,
                ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*(*ctx).loop_).exits),
            );
            transform.call_bf38(
                &raw const (*(*ctx).loop_).exits,
                back_inserter::<ZoneVector<i32>>(&raw mut exit_slots),
                MaglevLoopPeeler_RewireLoopConnections_Lambda { _empty: 0 },
                identity { _empty: 0 },
            );
            sort.call_IntVector_ref_a983(&raw mut exit_slots, rt::zeroed!(greater<i32>), identity { _empty: 0 });
            MergePointInterpreterFrameState::set_predecessor_at(
                BasicBlock::state((*ctx).exit_target),
                (*ctx).pem_pred_id,
                (*ctx).pem,
            );
            for pred_id in
                rt::values(ZoneVector::<i32>::begin(&raw mut exit_slots), ZoneVector::<i32>::end(&raw mut exit_slots))
            {
                if pred_id != (*ctx).pem_pred_id {
                    MergePointInterpreterFrameState::RemovePredecessorAt(
                        BasicBlock::state((*ctx).exit_target),
                        pred_id,
                    );
                }
            }
        }
        // Retarget the pre-header's control flow to the cloned loop header block.
        RetargetControlSuccessors(
            BasicBlock::control_node((*(*ctx).loop_).preheader),
            MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
            *raw_hash_map_9858::op_index_BasicBlock_ptr_6d9a(
                &raw mut (*ctx).block_map.base.base,
                &mut MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireLoopConnections_Lambda {
    pub _empty: u8,
}

impl MaglevLoopPeeler_RewireLoopConnections_Lambda {
    #[inline]
    pub unsafe fn call_ExitEdge(this: *const Self, e: *const MaglevLoopPeeler_ExitEdge) -> i32 { (*e).predecessor_id }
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
    pub unsafe fn RewireDownstreamPhiRefs(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        if raw_hash_set_20a8::empty(&raw const (*ctx).header_phi_to_pem_phi.base.base.base) {
            return;
        }
        let mut rewires = ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::new(Self::zone(this));
        ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::internal_reserve_usize_5e1d3(
            &raw mut rewires,
            raw_hash_set_20a8::size(&raw const (*ctx).header_phi_to_pem_phi.base.base.base),
        );
        rt::local!(replacements, ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq);
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_14e42(
            replacements,
            Self::zone(this),
            0,
        );
        let _replacements = rt::guard(replacements);
        // After peeling, the loop header's only predecessors are the peeled back-edge
        // (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
        // two inputs after peeling.
        // Create a new loop phi for each header phi and collect the rewires.
        let mut begin_1 = raw_hash_set_20a8::begin::<map_slot_type<*mut Phi, *mut Phi>>(
            &raw mut (*ctx).header_phi_to_pem_phi.base.base.base,
        );
        let end_1 = raw_hash_set_20a8::end::<map_slot_type<*mut Phi, *mut Phi>>(
            &raw mut (*ctx).header_phi_to_pem_phi.base.base.base,
        );
        while container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<*mut Phi, *mut Phi>,
            HashEq_Hash<*mut Phi>,
            HashEq_Eq<*mut Phi>,
            pair<*mut Phi, *mut Phi>,
            map_slot_type<*mut Phi, *mut Phi>,
        >(&raw const begin_1, &raw const end_1)
        {
            let parts = raw_hash_set_20a8_iterator::container_internal_op_deref_const_30d7d(&raw const begin_1);
            let old_phi = __Cr_get_T_598_adfe9::<*mut Phi, *mut Phi>(parts);
            let pem_phi = __Cr_get_T_598_ee0ff::<*mut Phi, *mut Phi>(parts);
            let loop_phi = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__57a71(
                Self::zone(this),
                MaglevLoopPeeler_RewireDownstreamPhiRefs_kPhiInputCount as usize,
                &mut Phi::merge_state(*old_phi),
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
                Remap(&raw const (*ctx).value_map, Phi::backedge(*old_phi)),
            );
            NodeBase::set_input(&raw mut (*loop_phi).base.base, Phi::backedge_index(loop_phi), Phi::backedge(*old_phi));
            RegisterIfLabelled((*this).graph_, &raw mut (*loop_phi).base.base);
            *raw_hash_map_9039::op_index_Phi_ptr_6e0c(&raw mut (*replacements).base.base, old_phi) = loop_phi;
            ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::internal_push_back_T_ed28d(
                &raw mut rewires,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire {
                    old_phi: *old_phi,
                    pem_phi: *pem_phi,
                    loop_phi,
                },
            );
            raw_hash_set_20a8_iterator::op_inc(&raw mut begin_1);
        }
        // Fix loop-phi cross-references (including self-references) now that the
        // combined map is complete.
        for r in rt::each(
            ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::begin(&raw mut rewires),
            ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::end(&raw mut rewires),
        ) {
            RewireNodeInputs(&raw mut (*(*r).loop_phi).base.base, replacements);
        }
        // Rewrite references to the old header phis in the loop's saved backedge KNA
        // before the old phis are overwritten with identities to the PEM phis.
        KnownNodeAspects::RemapLoopHeaderPhis(
            LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(MaglevLoopPeeler_LoopInfo::header(
                    (*ctx).loop_,
                ))),
            ),
            replacements,
        );
        // Rewrite all references inside the loop body blocks from the old header
        // phis to their loop phis in a single walk. Body blocks are never dead:
        // CloneBodySubgraph and CloneLoopBodyControl already clone every body block
        // unconditionally, so a dead one would have broken earlier.
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9b5e1(
                block,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 { replacements },
            );
        }
        // Downstream deopt frames reference the old header phi (soon an Identity to
        // the PEM phi). Later passes can't move deopt-frame uses off an Identity, so
        // point them straight at the PEM phi to keep it live.
        let range_4 = Graph::blocks((*this).graph_);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_4), ZoneVector::<*mut BasicBlock>::end(range_4))
        {
            if BasicBlock::is_dead(block)
                || raw_hash_set_4215::container_internal_contains_T_const_3528_f9af7(
                    &raw const (*(*ctx).loop_).body_set.base.base,
                    &raw const block,
                )
            {
                continue;
            }
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_ae20d(
                block,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 { ctx },
            );
        }
        // Every header phi is being replaced, so drop them all at once rather than
        // removing each one individually (which would be O(n^2)).
        ThreadedListBase_Phi_EmptyBase::Clear(MergePointInterpreterFrameState::phis(BasicBlock::state(
            MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
        )));
        // Finalize each rewire: redirect the PEM phi, turn the old header phi into
        // an Identity to the PEM phi, move it into the PEM block, and install the new
        // loop phi on the header.
        for r in rt::each(
            ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::begin(&raw mut rewires),
            ZoneVector::<MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire>::end(&raw mut rewires),
        ) {
            // Rewrite the PEM phi's inputs to point to loop_phi instead of old_phi.
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*(*r).pem_phi).base.base) {
                if NodeBase::input(&raw mut (*(*r).pem_phi).base.base, i).node() == (*r).old_phi as *mut ValueNode {
                    NodeBase::change_input(&raw mut (*(*r).pem_phi).base.base, i, (*r).loop_phi as *mut ValueNode);
                }
                i = i.wrapping_add(1);
            }
            // Overwrite old_phi with an Identity node pointing to pem_phi. The PEM has
            // no nodes yet, so append at the back (cheaper than inserting at the
            // front).
            NodeBase::OverwriteWithIdentityTo(&raw mut (*(*r).old_phi).base.base, (*r).pem_phi as *mut ValueNode);
            NodeBase::set_owner(&raw mut (*(*r).old_phi).base.base, (*ctx).pem);
            ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                BasicBlock::nodes((*ctx).pem),
                &mut ((*r).old_phi as *mut Node),
            );
            // Add loop_phi to the loop header phis list.
            BasicBlock::AddPhi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_), (*r).loop_phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire {
    pub old_phi: *mut Phi,
    pub pem_phi: *mut Phi,
    pub loop_phi: *mut Phi,
}

/// After peeling, the loop header's only predecessors are the peeled back-edge
/// (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
/// two inputs after peeling.
pub const MaglevLoopPeeler_RewireDownstreamPhiRefs_kPhiInputCount: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 {
    pub replacements: *mut ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
}

impl MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        RewireNodeInputs(n, (*this).replacements);
        if NodeBase::properties(n).has_eager_deopt_info() {
            RewireDeoptFramePhiRefs_EagerDeoptInfo(NodeBase::eager_deopt_info(n), (*this).replacements);
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            RewireDeoptFramePhiRefs_LazyDeoptInfo(NodeBase::lazy_deopt_info(n), (*this).replacements);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        if NodeBase::properties(n).has_eager_deopt_info() {
            RewireDeoptFramePhiRefs_EagerDeoptInfo(
                NodeBase::eager_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            RewireDeoptFramePhiRefs_LazyDeoptInfo(
                NodeBase::lazy_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
    }
}

impl MaglevLoopPeeler {
    /// Before peeling, any path exiting an inner loop had to enter its body first.
    /// After peeling, the cloned first iteration can exit straight to the PEM
    /// without entering the remaining loop body, so non-header values defined in
    /// that body no longer dominate code after the loop. Remove them from other
    /// loops' saved backedge KNAs.
    pub unsafe fn RemovePeeledBodyValuesFromBackedgeKNAs(this: *mut Self) {
        if raw_hash_set_b329::empty(&raw const (*this).peeled_body_values_.base.base.base)
            || ZoneVector::<*mut BasicBlock>::size(&raw const (*this).loop_headers_) <= 1
        {
            return;
        }
        // TODO(victorgomes): Only loops whose backedge is dominated by a peeled
        // loop's header can reference that loop's body values in their backedge KNA.
        for mut block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin(&raw mut (*this).loop_headers_),
            ZoneVector::<*mut BasicBlock>::end(&raw mut (*this).loop_headers_),
        ) {
            if BasicBlock::is_dead(block) || !BasicBlock::is_loop(block) {
                continue;
            }
            KnownNodeAspects::RemoveBackedgeNodesIf(
                LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                    MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
                ),
                base_FunctionRef_fn_a95f1::base_new_Lambda_Lambda_ref_102_9a5d5(
                    &MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
                        this_: this,
                        block: &raw mut block,
                    },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
    pub this_: *mut MaglevLoopPeeler,
    pub block: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        let it = raw_hash_set_b329::container_internal_find_T_3509_929b7(
            &raw mut (*(*this).this_).peeled_body_values_.base.base.base,
            &raw const node,
        );
        container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<*mut ValueNode, *mut BasicBlock>,
            HashEq_Hash<*mut ValueNode>,
            HashEq_Eq<*mut ValueNode>,
            pair<*mut ValueNode, *mut BasicBlock>,
            map_slot_type<*mut ValueNode, *mut BasicBlock>,
        >(
            &raw const it,
            &raw_hash_set_b329::end::<map_slot_type<*mut ValueNode, *mut BasicBlock>>(
                &raw mut (*(*this).this_).peeled_body_values_.base.base.base,
            ),
        ) && (*raw_hash_set_b329_iterator::op_arrow(&raw const it)).second != *(*this).block
    }
}

impl MaglevLoopPeeler {
    /// Splice cloned body / edge-splits / PEM into graph_->blocks().
    /// Cloned body and cloned_es blocks go immediately before the original
    /// loop header. Freshly-allocated original_es and the PEM go before the
    /// exit's target.
    pub unsafe fn SplicePeeledBlocks(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let mut new_blocks_before_header = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        ZoneVector::<*mut BasicBlock>::internal_reserve_usize_5e1d3(
            &raw mut new_blocks_before_header,
            ZoneVector::<*mut BasicBlock>::size(&raw const (*(*ctx).loop_).body).wrapping_add(ZoneVector::<
                MaglevLoopPeeler_ExitEdge,
            >::size(
                &raw const (*(*ctx).loop_).exits,
            )),
        );
        // Cloned body for peeled iteration.
        for mut b in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(&raw const (*(*ctx).loop_).body),
            ZoneVector::<*mut BasicBlock>::end_const(&raw const (*(*ctx).loop_).body),
        ) {
            ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
                &raw mut new_blocks_before_header,
                raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut b),
            );
        }
        // Cloned exit edge split blocks.
        for w in rt::each(
            ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if !(*w).cloned_es.is_null() {
                ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
                    &raw mut new_blocks_before_header,
                    &raw const (*w).cloned_es,
                );
            }
        }
        // Freshly-allocated original_es blocks (kNew) aren't in the graph yet; splice
        // them before ctx.exit_target. (kExisting absorbed splits are already in the
        // graph; kNone has no original_es.)
        let mut new_blocks_before_exit_target = ZoneVector::<*mut BasicBlock>::new(Self::zone(this));
        for w in rt::each(
            ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if (*w).kind == maglev_loop_peeler_original_split_kind::kNew {
                ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
                    &raw mut new_blocks_before_exit_target,
                    &raw const (*w).original_es,
                );
            }
        }
        // ... and PEM.
        ZoneVector::<*mut BasicBlock>::internal_push_back_T_8c5cf(
            &raw mut new_blocks_before_exit_target,
            &raw const (*ctx).pem,
        );
        let blocks = Graph::blocks((*this).graph_);
        let header_it = __Cr_find_T_T_T_232_68ed5::<BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
        );
        let _cmp =
            base_CmpNEImpl_T_T_425_a9825::<*mut BasicBlock>(header_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"header_it != blocks.end()");
        let header_idx =
            __Cr_distance_T_T_73_f178b::<*mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), header_it)
                as usize;
        let preheader_it = __Cr_find_T_T_T_232_68ed5::<BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &raw const (*(*ctx).loop_).preheader,
        );
        let _cmp =
            base_CmpNEImpl_T_T_425_a9825::<*mut BasicBlock>(preheader_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"preheader_it != blocks.end()");
        let preheader_idx =
            __Cr_distance_T_T_73_f178b::<*mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), preheader_it)
                as usize;
        Graph::AddBlocksAt((*this).graph_, &raw mut new_blocks_before_header, preheader_idx);
        // Find the exit target in the updated blocks vector. The search can start
        // after the newly inserted blocks.
        let exit_target_it = __Cr_find_T_T_T_232_68ed5::<BasicBlock>(
            ZoneVector::<*mut BasicBlock>::begin(blocks)
                .add(header_idx)
                .add(ZoneVector::<*mut BasicBlock>::size(&raw const new_blocks_before_header)),
            ZoneVector::<*mut BasicBlock>::end(blocks),
            &raw const (*ctx).exit_target,
        );
        let _cmp =
            base_CmpNEImpl_T_T_425_a9825::<*mut BasicBlock>(exit_target_it, ZoneVector::<*mut BasicBlock>::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"exit_target_it != blocks.end()");
        let exit_target_idx =
            __Cr_distance_T_T_73_f178b::<*mut BasicBlock>(ZoneVector::<*mut BasicBlock>::begin(blocks), exit_target_it)
                as usize;
        Graph::AddBlocksAt((*this).graph_, &raw mut new_blocks_before_exit_target, exit_target_idx.wrapping_sub(1));
    }

    pub unsafe fn Run(this: *mut Self) -> bool {
        let mut mutated = false;
        Self::ResolveLoopHeader(this);
        while !ZoneVector::<MaglevLoopPeelInfo>::empty(Graph::peelable_loops((*this).graph_)) {
            let info = *ZoneVector::<MaglevLoopPeelInfo>::back(Graph::peelable_loops((*this).graph_));
            ZoneVector::<MaglevLoopPeelInfo>::internal_pop_back_25ff7(Graph::peelable_loops((*this).graph_));
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::op_shl_i8_array_ref::<7>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<18>(
                                    TraceLogger::op_shl_i8_array_ref::<16>(
                                        t_1.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    c"candidate offset=".as_ptr() as *const [i8; 18],
                                ),
                                info.loop_header_offset,
                            ),
                            c" size=".as_ptr() as *const [i8; 7],
                        ),
                        info.bytecode_size,
                    );
                }
            }
            if info.header.is_null() || BasicBlock::is_dead(info.header) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::temp!(t_2, TraceLogger);
                        TraceLogger::ctor(t_2.p(), &raw const (*this).tracer_);
                        TraceLogger::op_shl_i8_array_ref::<56>(
                            TraceLogger::op_shl_i32(
                                TraceLogger::op_shl_i8_array_ref::<2>(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::op_shl_i8_array_ref::<16>(
                                            t_2.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                info.loop_header_offset,
                            ),
                            c": skip (no matching loop header in post-inlining graph)".as_ptr() as *const [i8; 56],
                        );
                    }
                }
                continue;
            }
            rt::local!(loop_, __Cr_optional_695cf<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>);
            Self::BuildLoopInfo(loop_, this, info.header);
            let _loop = rt::guard(loop_);
            if !__Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_to_bool_const_a816d(loop_) {
                continue;
            }
            if !Self::IsCloneable(
                this,
                __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_op_deref_3969b(
                    loop_,
                ),
            ) {
                continue;
            }
            Self::PeelLoop(
                this,
                __Cr_optional_695cf::<MaglevLoopPeeler_LoopInfo, __optional_move_base_LoopInfo_0>::__Cr_op_deref_3969b(
                    loop_,
                ),
            );
            mutated = true;
        }
        if mutated {
            Self::RemovePeeledBodyValuesFromBackedgeKNAs(this);
        }
        mutated
    }
}

/// Performs non-eager loop peeling on a fully built Maglev graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler {
    pub graph_: *mut Graph,
    pub tracer_: Tracer,
    pub loop_headers_: ZoneVector<*mut BasicBlock>,
    pub peeled_body_values_: ZoneAbslFlatHashMap_ValueNode_ptr_d2f7,
}

impl rt::Destroy for MaglevLoopPeeler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler) { MaglevLoopPeeler::dtor(this) }
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_ValueNode_ptr_d2f7::internal_dtor_3d536(&raw mut (*this).peeled_body_values_);
        Tracer::dtor(&raw mut (*this).tracer_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        Tracer::ctor_MaglevCompilationInfo_ptr(&raw mut (*this).tracer_, Graph::compilation_info(graph));
        (*this).loop_headers_ = ZoneVector::<*mut BasicBlock>::new(Graph::zone(graph));
        ZoneAbslFlatHashMap_ValueNode_ptr_d2f7::internal_ctor_Zone_ptr_usize_63d0a(
            &raw mut (*this).peeled_body_values_,
            Graph::zone(graph),
            0,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ExitEdge {
    /// Exiting block inside the loop.
    pub src: *mut BasicBlock,
    /// Downstream block outside the loop.
    pub target: *mut BasicBlock,
    /// -1 if single predecessor.
    pub predecessor_id: i32,
    /// Original edge split if any.
    pub original_es: *mut BasicBlock,
}

impl MaglevLoopPeeler_ExitEdge {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_LoopInfo {
    /// Header's forward predecessor.
    pub preheader: *mut BasicBlock,
    pub body: ZoneVector<*mut BasicBlock>,
    /// For O(1) lookup.
    pub body_set: ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq,
    /// Non-header-phi values defined in body.
    pub body_values: ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq,
    /// One entry per exit edge from a body
    /// block to a block outside the body
    pub exits: ZoneVector<MaglevLoopPeeler_ExitEdge>,
}

impl rt::Destroy for MaglevLoopPeeler_LoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler_LoopInfo) { MaglevLoopPeeler_LoopInfo::dtor(this) }
}

impl MaglevLoopPeeler_LoopInfo {
    #[inline]
    pub unsafe fn ctor_LoopInfo_ref(this: *mut Self, p1: *mut Self) {
        (*this).preheader = (*p1).preheader;
        ZoneVector::<*mut BasicBlock>::internal_ctor_T_526a1(&raw mut (*this).body, &raw mut (*p1).body);
        (*this).body_set = ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::new(&raw mut (*p1).body_set);
        (*this).body_values = ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::new(&raw mut (*p1).body_values);
        ZoneVector::<MaglevLoopPeeler_ExitEdge>::internal_ctor_T_526a1(&raw mut (*this).exits, &raw mut (*p1).exits);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::internal_dtor_5f7ec(&raw mut (*this).body_values);
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::internal_dtor_62a40(&raw mut (*this).body_set);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).preheader = std::ptr::null_mut::<BasicBlock>();
        (*this).body = ZoneVector::<*mut BasicBlock>::new(zone);
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_24cb3(
            &raw mut (*this).body_set,
            zone,
            0,
        );
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_b09a3(
            &raw mut (*this).body_values,
            zone,
            0,
        );
        (*this).exits = ZoneVector::<MaglevLoopPeeler_ExitEdge>::new(zone);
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

/// How the original (non-peeled) side of an exit edge reaches the PEM.
pub type MaglevLoopPeeler_OriginalSplitKind = i32;
pub mod maglev_loop_peeler_original_split_kind {
    /// Jump source: no edge split. The original Jump is retargeted straight to
    /// the PEM; cloned_es and original_es stay null.
    pub const kNone: i32 = 0;
    /// Branch source with a pre-existing kEdgeSplit on the exit edge, absorbed
    /// as original_es. Its Jump is retargeted to the PEM.
    pub const kExisting: i32 = 1;
    /// Branch source whose exit-side targets a single-predecessor block (no
    /// kEdgeSplit in split-edge form). A fresh original_es is allocated, because
    /// the post-peel PEM is a merge that the original Branch now feeds.
    pub const kNew: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ExitEdgeSplits {
    /// Cloned Edge Split Block.
    pub cloned_es: *mut BasicBlock,
    /// Original Edge Split Block (if any).
    pub original_es: *mut BasicBlock,
    pub kind: MaglevLoopPeeler_OriginalSplitKind,
}

impl MaglevLoopPeeler_ExitEdgeSplits {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cloned_es: std::ptr::null_mut::<BasicBlock>(),
            original_es: std::ptr::null_mut::<BasicBlock>(),
            kind: maglev_loop_peeler_original_split_kind::kNone,
        }
    }
}

/// Shared state threaded through the per-phase helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_PeelContext {
    pub loop_: *const MaglevLoopPeeler_LoopInfo,
    pub block_map: ZoneAbslFlatHashMap_BasicBlock_ptr_1757,
    pub value_map: ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    pub exit_edge_splits: ZoneVector<MaglevLoopPeeler_ExitEdgeSplits>,
    /// Flattened Peel-Exit-Merge (PEM) state.
    pub pem: *mut BasicBlock,
    pub exit_target: *mut BasicBlock,
    pub header_phi_to_pem_phi: ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
    /// Predecessor slot the PEM occupies in the (merge) exit target's state:
    /// the lowest of the original exit edges' predecessor ids. After
    /// RewireLoopConnections anchors the PEM there and removes the other exit
    /// slots, this is the slot the PEM->target Jump uses. 0 for non-merge
    /// targets.
    pub pem_pred_id: i32,
}

impl rt::Destroy for MaglevLoopPeeler_PeelContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler_PeelContext) { MaglevLoopPeeler_PeelContext::dtor(this) }
}

impl MaglevLoopPeeler_PeelContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::internal_dtor_7d296(&raw mut (*this).header_phi_to_pem_phi);
        ZoneAbslFlatHashMap_ValueNode_ptr_dbe6::internal_dtor_90498(&raw mut (*this).value_map);
        ZoneAbslFlatHashMap_BasicBlock_ptr_1757::internal_dtor_bc5f6(&raw mut (*this).block_map);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, loop_: *const MaglevLoopPeeler_LoopInfo, zone: *mut Zone) {
        (*this).loop_ = loop_;
        ZoneAbslFlatHashMap_BasicBlock_ptr_1757::internal_ctor_Zone_ptr_usize_cab1f(
            &raw mut (*this).block_map,
            zone,
            0,
        );
        ZoneAbslFlatHashMap_ValueNode_ptr_dbe6::internal_ctor_Zone_ptr_usize_8e41a(&raw mut (*this).value_map, zone, 0);
        (*this).exit_edge_splits = ZoneVector::<MaglevLoopPeeler_ExitEdgeSplits>::internal_new_usize_Zone_ptr_f1b4c(
            ZoneVector::<MaglevLoopPeeler_ExitEdge>::size(&raw const (*loop_).exits),
            zone,
        );
        (*this).pem = std::ptr::null_mut::<BasicBlock>();
        (*this).exit_target = std::ptr::null_mut::<BasicBlock>();
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::internal_ctor_Zone_ptr_usize_14e42(
            &raw mut (*this).header_phi_to_pem_phi,
            zone,
            0,
        );
        (*this).pem_pred_id = 0;
    }
}
