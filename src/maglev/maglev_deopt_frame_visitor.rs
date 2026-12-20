// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-deopt-frame-visitor.h

use crate::src::compiler::turboshaft::turbolev_graph_builder;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{maglev_code_generator, maglev_ir};
use crate::src::maglev::maglev_interpreter_frame_state::CompactInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    AllocateElementsArray, BigIntBinaryOperation, BuiltinContinuationDeoptFrame, CallBuiltin, CallForwardVarargs,
    CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike,
    CallWithSpread, Call_2, CheckCacheIndicesNotCleared, CheckDerivedConstructResult, CheckDetectableCallable,
    CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi,
    CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi,
    CheckIntPtrIsSmi, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaps,
    CheckMapsWithAlreadyLoadedMap, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole,
    CheckNotUndefined, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball, CheckStringOrStringWrapper,
    CheckSymbol, CheckTypedArrayBounds, CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32,
    CheckValueEqualsString, CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32,
    CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32,
    CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32, CheckedIntPtrToInt32, CheckedIntPtrToUint32,
    CheckedInternalizedString, CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64,
    CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64, CheckedNumberToInt32, CheckedObjectToIndex,
    CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32, CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64,
    CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32, CheckedSmiUntag, CheckedUint32ToInt32,
    CheckpointedJump, Construct, ConstructForwardVarargs, ConstructInvokeStubDeoptFrame, ConstructWithSpread,
    CreateArrayLiteral, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral,
    CreateShallowObjectLiteral, DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame,
    DeoptInfo, EagerDeoptInfo, ExtendPropertiesBackingStore, FastCreateClosure, Float64SpeculateSafeAdd,
    Float64ToString, ForEachSlotIterationMode, ForInNext, FrameType, FunctionEntryStackCheck, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract, GetIterator, GetKeyedGeneric,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, InlinedAllocation, InlinedArgumentsDeoptFrame,
    Int32AbsWithOverflow, Int32AddWithOverflow, Int32DecrementWithOverflow, Int32DivideWithOverflow,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32MultiplyWithOverflow, Int32NegateWithOverflow,
    Int32SubtractWithOverflow, Int32ToString, InterpretedDeoptFrame, JumpLoop, LazyDeoptInfo, LoadDictionaryField,
    LoadGlobal, LoadNamedFromSuperGeneric, LoadNamedGeneric, MaybeGrowFastElements, MigrateMapIfNeeded, NodeBase,
    NumberToString, ObjectIsArray, ProcessWasmArgument, ReduceInterruptBudgetForLoop, SetKeyedGeneric, SetNamedGeneric,
    SmiToString, StoreContextSlotWithWriteBarrier, StoreGlobal, StoreInArrayLiteralGeneric, StringConcat, StringEqual,
    StringLocaleCompareIntl, TestInstanceOf, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionElementsKindOrCheckMap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateHoleyFloat64AsSafeIntToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, ValueNode, VirtualObject, VirtualObjectAncestors,
    VirtualObjectForEachNestedRuntimeInputClosure, VirtualObjectList,
};
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeelerIsCloneableClosure, MaglevLoopPeelerIsCloneableClosure_2, RewireDeoptFramePhiRefsClosure,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::PostProcessGraphClosure;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{
    LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure, LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2,
};
use crate::src::maglev::maglev_regalloc::{
    AllocateEagerDeoptClosure, AllocateLazyDeoptClosure, StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure,
};
use crate::src::maglev::maglev_truncation::{
    PropagateTruncationProcessorProcessClosure, PropagateTruncationProcessorProcessClosure_2,
    PropagateTruncationProcessorProcessClosure_3, PropagateTruncationProcessorProcessClosure_4,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor<DeoptInfoT> {
    pub deopt_info: *const DeoptInfoT,
    pub virtual_objects: VirtualObjectList,
}

impl DeoptInfoVisitor<EagerDeoptInfo> {
    #[inline]
    pub unsafe fn for_eager_allocate_eager_deopt_closure(
        deopt_info: *const EagerDeoptInfo,
        f: *mut AllocateEagerDeoptClosure,
    ) {
        let mut visitor = Self::new(deopt_info);
        Self::visit_deopt_frame::<AllocateEagerDeoptClosure>(
            &raw mut visitor,
            DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn for_eager<T: Copy>(deopt_info: *mut EagerDeoptInfo, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut T>: Call<*mut ValueNode>,
    {
        let mut visitor = Self::new_2(deopt_info);
        Self::visit::<T>(&raw mut visitor, DeoptInfo::top_frame(deopt_info as *mut DeoptInfo), f);
    }
}

impl DeoptInfoVisitor<LazyDeoptInfo> {
    #[inline]
    pub unsafe fn for_lazy_allocate_lazy_deopt_closure(
        deopt_info: *const LazyDeoptInfo,
        f: *mut AllocateLazyDeoptClosure,
    ) {
        let mut visitor = Self::new(deopt_info);
        if !DeoptFrame::parent_const(DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo)).is_null() {
            Self::visit_deopt_frame::<AllocateLazyDeoptClosure>(
                &raw mut visitor,
                DeoptFrame::parent_const(DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo)),
                f,
            );
        }
        Self::visit_single_frame_deopt_frame::<AllocateLazyDeoptClosure>(
            &raw mut visitor,
            DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn for_lazy<T: Copy>(deopt_info: *mut LazyDeoptInfo, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut T>: Call<*mut ValueNode>,
    {
        let mut visitor = Self::new_2(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::visit::<T>(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::visit_single_frame::<T>(&raw mut visitor, DeoptInfo::top_frame(deopt_info as *mut DeoptInfo), f);
    }
}

impl<DeoptInfoT: Copy> DeoptInfoVisitor<DeoptInfoT> {
    #[inline]
    pub unsafe fn new(deopt_info: *const DeoptInfoT) -> Self {
        Self {
            deopt_info,
            virtual_objects: DeoptFrame::get_virtual_objects(DeoptInfo::top_frame_const(
                deopt_info as *const DeoptInfo,
            )),
        }
    }

    #[inline]
    pub unsafe fn new_2(deopt_info: *mut DeoptInfoT) -> Self {
        Self {
            deopt_info: deopt_info,
            virtual_objects: DeoptFrame::get_virtual_objects(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
        }
    }

    #[inline]
    pub unsafe fn visit_deopt_frame<T: Copy>(this: *mut Self, frame: *const DeoptFrame, f: *mut T)
    where
        VirtualObjectForEachNestedRuntimeInputClosure<*mut T>: Call_2,
        T: maglev_code_generator::Call,
        DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<ValueNode>,
    {
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::visit_deopt_frame::<T>(this, DeoptFrame::parent_const(frame), f);
        }
        Self::visit_single_frame_deopt_frame::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn visit<T: Copy>(this: *mut Self, frame: *mut DeoptFrame, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<*mut ValueNode>,
    {
        if !DeoptFrame::parent(frame).is_null() {
            Self::visit::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::visit_single_frame::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn visit_single_frame_deopt_frame<T: Copy>(this: *mut Self, frame: *const DeoptFrame, f: *mut T)
    where
        VirtualObjectForEachNestedRuntimeInputClosure<*mut T>: Call_2,
        T: maglev_code_generator::Call,
        DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<ValueNode>,
    {
        let mut updated_f = DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T> { this_: this, f };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::for_each_value_const_visit_single_frame_closure::<DeoptInfoT, T>(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitorVisitSingleFrameClosureRef::<DeoptInfoT, *mut T> {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure_const(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range.begin(), range.end()) {
                    DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                        &raw const updated_f,
                        *node,
                    );
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub(frame)),
                );
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range.begin(), range.end()) {
                    DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                        &raw const updated_f,
                        *node,
                    );
                }
                DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T>::call_value_node_ptr(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_single_frame<T: Copy>(this: *mut Self, frame: *mut DeoptFrame, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<*mut ValueNode>,
    {
        let mut updated_f = DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut T> { this_: this, f };
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted_mut(frame)),
                );
                CompactInterpreterFrameState::for_each_value_const_2::<
                    DeoptInfoVisitorVisitSingleFrameClosureRef<DeoptInfoT, *mut T>,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_mut(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_mut(frame)),
                    &mut DeoptInfoVisitorVisitSingleFrameClosureRef::<DeoptInfoT, *mut T> {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments_mut(frame)),
                );
                let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                        &raw const updated_f,
                        node,
                    );
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub_mut(frame)),
                );
                <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub_mut(frame)),
                );
            }
            FrameType::BuiltinContinuationFrame => {
                let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_mut(frame));
                for node in rt::each(range.begin(), range.end()) {
                    <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                        &raw const updated_f,
                        node,
                    );
                }
                <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<*mut ValueNode>>::call(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation_mut(frame)),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, Function> {
    pub this_: *mut DeoptInfoVisitor<DeoptInfoT>,
    pub f: Function,
}

impl<DeoptInfoT: Copy, T: Copy> DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> {
    #[inline]
    pub unsafe fn call_value_node_ptr(this: *const Self, mut node: *mut ValueNode)
    where
        VirtualObjectForEachNestedRuntimeInputClosure<*mut T>: Call_2,
        T: maglev_code_generator::Call,
    {
        node = ValueNode::unwrap(node);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (*node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::find_allocated_with(&raw const (*(*this).this_).virtual_objects, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
            {
                VirtualObject::for_each_nested_runtime_input_ref::<T>(
                    vobject,
                    (*(*this).this_).virtual_objects,
                    (*this).f,
                    ForEachSlotIterationMode::ForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        <T as maglev_code_generator::Call>::call((*this).f, node);
    }

    #[inline]
    pub unsafe fn call_value_node_ptr_ref(this: *const Self, node: *mut *mut ValueNode)
    where
        VirtualObjectForEachNestedRuntimeInputClosure<*mut T>: Call_2,
    {
        *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*(*this).this_).virtual_objects);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::find_allocated_with(&raw const (*(*this).this_).virtual_objects, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
            {
                VirtualObject::for_each_nested_runtime_input_ref::<T>(
                    vobject,
                    (*(*this).this_).virtual_objects,
                    (*this).f,
                    ForEachSlotIterationMode::ForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut *mut ValueNode)
    where
        VirtualObjectForEachNestedRuntimeInputClosure<*mut T>: Call_2,
        T: maglev_code_generator::Call,
    {
        *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*(*this).this_).virtual_objects);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::find_allocated_with(&raw const (*(*this).this_).virtual_objects, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
            {
                VirtualObject::for_each_nested_runtime_input_ref::<T>(
                    vobject,
                    (*(*this).this_).virtual_objects,
                    (*this).f,
                    ForEachSlotIterationMode::ForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        <T as maglev_code_generator::Call>::call((*this).f, *node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut RewireDeoptFramePhiRefsClosure<DeoptInfoT>>
{
    #[inline]
    pub unsafe fn call_value_node_ptr_ref_2(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::unwrap_and_update_use_count_for_deopt(*node, &raw const (*(*this).this_).virtual_objects);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::find_allocated_with(&raw const (*(*this).this_).virtual_objects, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::has_been_analysed(alloc_) || InlinedAllocation::has_been_elided(alloc_))
            {
                VirtualObject::for_each_nested_runtime_input_ref::<RewireDeoptFramePhiRefsClosure<DeoptInfoT>>(
                    vobject,
                    (*(*this).this_).virtual_objects,
                    (*this).f,
                    ForEachSlotIterationMode::ForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        RewireDeoptFramePhiRefsClosure::<DeoptInfoT>::call((*this).f, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitorVisitSingleFrameClosureRef<DeoptInfoT, Function> {
    pub updated_f: *mut DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, Function>,
}

impl<DeoptInfoT: Copy, T: Copy> DeoptInfoVisitorVisitSingleFrameClosureRef<DeoptInfoT, *mut T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, node: *mut U, reg: Register)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<U>,
    {
        <DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T> as Call<U>>::call((*this).updated_f, node);
    }
}

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_38 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<StoreContextSlotWithWriteBarrier>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_45 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallRuntime>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_63 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<Construct>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_37 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericStrictEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_51 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftRightLogical>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_48 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DeleteProperty>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_44 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateShallowObjectLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_15 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DefineNamedOwnGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_78 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowIfNotCallable>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_54 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<Int32ToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_82 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_11 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_10 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericModulus>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_14 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseNot>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_17 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateShallowArrayLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_40 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallForwardVarargs>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_62 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateRegExpLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_66 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericMultiply>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<maglev_ir::Call>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_59 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowSuperNotCalledIfTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_73 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericGreaterThan>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureRewireDeoptFramePhiRefsClosureLazyDeoptInfo =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut RewireDeoptFramePhiRefsClosure<LazyDeoptInfo>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_33 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowSuperAlreadyCalledIfNotTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_4 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<FastCreateClosure>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_49 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StoreGlobal>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_77 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericNegate>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_23 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericIncrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_27 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericExponentiate>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_16 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericDecrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureLazyDeoptInfo =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<LazyDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_8 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<StringLocaleCompareIntl>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureLazyDeoptInfo_2 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<LazyDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_56 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseXor>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_5 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure_4<ThrowIfNotSuperConstructor>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_36 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<ToObject>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_60 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftLeft>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_26 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownApiFunction>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_65 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<Float64ToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_57 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CheckDerivedConstructResult>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_35 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateFunctionContext>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_22 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GetKeyedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_67 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<HandleNoHeapWritesInterrupt>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_18 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericDivide>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_32 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownJSFunction>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_58 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<FunctionEntryStackCheck>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_21 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GetIterator>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_79 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadDictionaryField>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_71 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_61 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SmiToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_34 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseOr>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_31 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ConstructForwardVarargs>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_39 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericLessThanOrEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_52 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<ToString>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_29 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SetNamedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_81 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<NumberToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_64 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ConstructWithSpread>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_30 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_4<Throw>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_12 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ReduceInterruptBudgetForLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_24 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<GenericAdd>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_50 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<ToName>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_6 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<LoadNamedFromSuperGeneric>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_42 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftRight>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_2 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<GenericLessThan>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_9 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<ForInNext>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_55 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SetKeyedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_68 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<CallSelf>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_19 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StringEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_69 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericGreaterThanOrEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_13 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DefineKeyedOwnGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_25 =
    DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<LoadGlobal>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_28 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowReferenceErrorIfTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_47 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallWithArrayLike>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_76 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ToNumberOrNumeric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_75 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<TestInstanceOf>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_53 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ObjectIsArray>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_83 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateArrayLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_43 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericSubtract>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_20 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadNamedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_72 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<BigIntBinaryOperation>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_70 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateObjectLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_80 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StringConcat>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_7 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<StoreInArrayLiteralGeneric>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_46 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallWithSpread>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_74 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<HasInPrototypeChain>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_3 = DeoptInfoVisitorVisitSingleFrameClosure<
    LazyDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure<GetTemplateObject>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_41 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseAnd>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_61 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckStringOrStringWrapper>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_47 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32DecrementWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_75 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckTypedArrayBounds>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_51 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedInt32ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_30 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<ExtendPropertiesBackingStore>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_86 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateHoleyFloat64AsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_57 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<BigIntBinaryOperation>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_46 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32IncrementWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_32 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<JumpLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_44 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHomomorphicMap>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_87 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_67 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInt32Condition>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_9 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHoleyFloat64IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_17 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagIntPtr>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_62 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<ReduceInterruptBudgetForLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureEagerDeoptInfo_2 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<EagerDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_2 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32AddWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_11 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32MultiplyWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_40 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32NegateWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_63 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<ProcessWasmArgument>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_59 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckDetectableCallable>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_20 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateCheckedNumberOrOddballToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_43 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_54 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckStringOrOddball>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_37 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<TransitionElementsKindOrCheckMap>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_31 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_73 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckUint32IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_74 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedIntPtrToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_79 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_65 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedInternalizedString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_6 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_84 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiIncrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_82 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_80 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_50 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32AbsWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_29 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_72 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHoleyFloat64NotHoleOrUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_5 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNumber>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_3 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithMigrationAndDeopt>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_45 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<MaybeGrowFastElements>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureEagerDeoptInfo =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<EagerDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_70 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_38 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInstanceType>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_34 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_85 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckFloat64SameValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_13 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNotUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_22 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedObjectToIndex>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_66 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckDynamicValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_83 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagHoleyFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_24 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckJSReceiverOrNullOrUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_60 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToUint8Clamped>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_56 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValueEqualsString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_8 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckpointedJump>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo = DeoptInfoVisitorVisitSingleFrameClosure<
    EagerDeoptInfo,
    *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithAlreadyLoadedMap>,
>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_76 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TestInstanceOf>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_18 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInt32IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_21 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<AllocateElementsArray>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_33 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToHoleyFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_12 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateFloat64AsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_78 =
    DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_3<Deopt>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_10 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CallKnownBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureRewireDeoptFramePhiRefsClosureEagerDeoptInfo =
    DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut RewireDeoptFramePhiRefsClosure<EagerDeoptInfo>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_27 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32ModulusWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_55 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_68 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateCheckedNumberAsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_16 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Float64SpeculateSafeAdd>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_4 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckSymbol>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_89 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedIntPtrToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_48 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_53 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValueEqualsInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_49 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNotHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_19 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckTypedArrayValid>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_88 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_28 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<MigrateMapIfNeeded>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_42 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithMigration>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_58 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckCacheIndicesNotCleared>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_23 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_52 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHeapObject>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_35 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_39 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiUntag>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_69 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateUnsafeNumberAsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_7 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_41 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32SubtractWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_14 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<maglev_ir::Call>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_36 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedUint32ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_15 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckJSDataViewBounds>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_25 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32DivideWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_64 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_81 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckFloat64IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_26 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckIntPtrIsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_71 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMaps>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_77 =
    DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiDecrement>,
    >;

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, node: *mut T);
}

impl Call<ValueNode> for DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut AllocateEagerDeoptClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<EagerDeoptInfo, *mut AllocateEagerDeoptClosure>::call_value_node_ptr(
            this, node,
        )
    }
}

impl Call<ValueNode> for DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut AllocateLazyDeoptClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<LazyDeoptInfo, *mut AllocateLazyDeoptClosure>::call_value_node_ptr(
            this, node,
        )
    }
}

impl Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut EagerDeoptInfoUnwrapClosure>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<EagerDeoptInfo, *mut EagerDeoptInfoUnwrapClosure>::call_value_node_ptr_ref(this, node)
    }
}

impl Call<*mut ValueNode> for DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut LazyDeoptInfoUnwrapClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<LazyDeoptInfo, *mut LazyDeoptInfoUnwrapClosure>::call_value_node_ptr_ref(this, node)
    }
}

impl<DeoptInfoT: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut RewireDeoptFramePhiRefsClosure<DeoptInfoT>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<DeoptInfoT, *mut RewireDeoptFramePhiRefsClosure<DeoptInfoT>>::call_value_node_ptr_ref_2(this, node)
    }
}

impl Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut MaglevLoopPeelerIsCloneableClosure>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<EagerDeoptInfo, *mut MaglevLoopPeelerIsCloneableClosure>::call(
            this, node,
        )
    }
}

impl<T: Copy> Call<*mut ValueNode> for DeoptInfoVisitorVisitSingleFrameClosure<T, *mut PostProcessGraphClosure> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<T, *mut PostProcessGraphClosure>::call(this, node)
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<T, *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<T, *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<T>>::call(this, node)
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<T, *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<T, *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<T>>::call(this, node)
    }
}

impl Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<
        EagerDeoptInfo,
        *mut StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure,
        >::call(this, node)
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_2<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<EagerDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_2<T>>::call(this, node)
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<EagerDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_3<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<EagerDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_3<T>>::call(this, node)
    }
}

impl Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut MaglevLoopPeelerIsCloneableClosure_2>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<LazyDeoptInfo, *mut MaglevLoopPeelerIsCloneableClosure_2>::call(
            this, node,
        )
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<T>>::call(this, node)
    }
}

impl<T: Copy> Call<*mut ValueNode>
    for DeoptInfoVisitorVisitSingleFrameClosure<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_4<T>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut *mut ValueNode) {
        DeoptInfoVisitorVisitSingleFrameClosure::<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_4<T>>::call(this, node)
    }
}

pub type DeoptInfoVisitorVisitSingleFrameClosureRewireDeoptFramePhiRefsClosureLazyDeoptInfo_2 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<LazyDeoptInfo, *mut RewireDeoptFramePhiRefsClosure<LazyDeoptInfo>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_137 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithAlreadyLoadedMap>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_116 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<maglev_ir::Call>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_140 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32AddWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_109 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericLessThan>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_161 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GetTemplateObject>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_108 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<FastCreateClosure>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_162 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithMigrationAndDeopt>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_117 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckSymbol>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_113 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowIfNotSuperConstructor>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_155 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNumber>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_133 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_120 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureEagerDeoptInfo_4 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<EagerDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_175 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckpointedJump>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_101 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHoleyFloat64IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_130 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadNamedFromSuperGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_164 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CallKnownBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_99 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32MultiplyWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_130 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateFloat64AsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_153 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNotUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_135 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<maglev_ir::Call>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_147 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckJSDataViewBounds>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_97 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StoreInArrayLiteralGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_143 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Float64SpeculateSafeAdd>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_144 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StringLocaleCompareIntl>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureRewireDeoptFramePhiRefsClosureEagerDeoptInfo_2 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<EagerDeoptInfo, *mut RewireDeoptFramePhiRefsClosure<EagerDeoptInfo>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_144 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagIntPtr>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_167 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInt32IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_90 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckTypedArrayValid>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureLazyDeoptInfo_4 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<LazyDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_104 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ForInNext>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_93 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateCheckedNumberOrOddballToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_129 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericModulus>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_109 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<AllocateElementsArray>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_152 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedObjectToIndex>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_113 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_137 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_138 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckJSReceiverOrNullOrUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_143 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ReduceInterruptBudgetForLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_174 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32DivideWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_134 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DefineKeyedOwnGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_127 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckIntPtrIsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_106 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32ModulusWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_91 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseNot>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_105 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DefineNamedOwnGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_92 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericDecrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureLazyDeoptInfo_3 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure_2<LazyDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_133 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateShallowArrayLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_92 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<MigrateMapIfNeeded>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_90 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericDivide>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_128 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StringEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_88 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadNamedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_126 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_131 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GetIterator>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_145 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<ExtendPropertiesBackingStore>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_173 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_117 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GetKeyedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_149 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<JumpLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_140 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericIncrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_131 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToHoleyFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_162 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericAdd>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_157 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadGlobal>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_103 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_132 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_111 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedUint32ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_132 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownApiFunction>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_100 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericExponentiate>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_136 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<TransitionElementsKindOrCheckMap>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureMarkCheckpointNodesClosureEagerDeoptInfo_3 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessorMarkCheckpointNodesClosure<EagerDeoptInfo>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_86 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowReferenceErrorIfTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_170 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInstanceType>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_165 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SetNamedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_115 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure_4<Throw>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_98 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiUntag>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_99 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ConstructForwardVarargs>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_165 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32NegateWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_151 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownJSFunction>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_101 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowSuperAlreadyCalledIfNotTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_139 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseOr>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_95 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateFunctionContext>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_158 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32SubtractWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_102 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ToObject>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_125 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMapsWithMigration>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_114 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_152 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericStrictEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_84 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<StoreContextSlotWithWriteBarrier>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_172 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHomomorphicMap>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_168 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<MaybeGrowFastElements>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_91 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32IncrementWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_147 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericLessThanOrEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_155 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallForwardVarargs>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_89 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseAnd>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_121 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32DecrementWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_160 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_107 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftRight>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_171 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckNotHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_105 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<Int32AbsWithOverflow>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_107 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedInt32ToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_95 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHeapObject>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_127 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericSubtract>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_111 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateShallowObjectLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_110 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallRuntime>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_156 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValueEqualsInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_148 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckStringOrOddball>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_108 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_157 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckValueEqualsString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_135 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallWithSpread>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_176 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<BigIntBinaryOperation>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_154 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckCacheIndicesNotCleared>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_153 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallWithArrayLike>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_150 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<DeleteProperty>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_112 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckDetectableCallable>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_141 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StoreGlobal>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_150 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedNumberOrOddballToUint8Clamped>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_100 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckStringOrStringWrapper>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_161 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<ReduceInterruptBudgetForLoop>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_164 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<LazyDeoptInfo, *mut PropagateTruncationProcessorProcessClosure<ToName>>;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_166 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<ProcessWasmArgument>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_103 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftRightLogical>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_139 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_129 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedInternalizedString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_115 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckDynamicValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_102 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckInt32Condition>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_96 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_119 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateCheckedNumberAsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_123 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateUnsafeNumberAsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_114 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ObjectIsArray>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_98 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<Int32ToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_146 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SetKeyedGeneric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_145 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericBitwiseXor>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_106 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CheckDerivedConstructResult>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_149 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<FunctionEntryStackCheck>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_138 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowSuperNotCalledIfTdzHole>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_122 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedHoleyFloat64ToSmiSizedInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_87 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericShiftLeft>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_128 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckMaps>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_126 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<SmiToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_159 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateRegExpLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_148 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<Construct>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_146 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckHoleyFloat64NotHoleOrUndefined>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_158 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ConstructWithSpread>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_94 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckUint32IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_136 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<Float64ToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_122 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericMultiply>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_110 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedIntPtrToUint32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_96 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckTypedArrayBounds>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_159 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TestInstanceOf>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_166 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<HandleNoHeapWritesInterrupt>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_141 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiDecrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_118 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<Deopt>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_123 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallSelf>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_163 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_112 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericGreaterThanOrEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_94 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateObjectLiteral>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_151 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_142 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckFloat64IsSmi>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_93 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CallKnownBuiltin>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_163 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<BigIntBinaryOperation>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_156 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericGreaterThan>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_177 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_85 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<HasInPrototypeChain>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_124 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagHoleyFloat64>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_154 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<TestInstanceOf>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_124 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<ToNumberOrNumeric>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_169 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiIncrement>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_160 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericNegate>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_116 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_3<CheckFloat64SameValue>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_125 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_4<ThrowIfNotCallable>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_134 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<TruncateHoleyFloat64AsSafeIntToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_118 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<LoadDictionaryField>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_178 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedSmiTagInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_120 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<StringConcat>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_121 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<NumberToString>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_119 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<GenericEqual>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_97 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedFloat64ToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureEagerDeoptInfo_104 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure_2<CheckedIntPtrToInt32>,
    >;

pub type DeoptInfoVisitorVisitSingleFrameClosureProcessClosureLazyDeoptInfo_142 =
    DeoptInfoVisitorVisitSingleFrameClosureRef<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessorProcessClosure<CreateArrayLiteral>,
    >;

impl<U: Copy, DeoptInfoT: Copy, T: Copy> turbolev_graph_builder::Call<U>
    for DeoptInfoVisitorVisitSingleFrameClosureRef<DeoptInfoT, *mut T>
where
    DeoptInfoVisitorVisitSingleFrameClosure<DeoptInfoT, *mut T>: Call<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut U, reg: Register) {
        DeoptInfoVisitorVisitSingleFrameClosureRef::<DeoptInfoT, *mut T>::call::<U>(this, node, reg)
    }
}

impl EagerDeoptInfo {
    pub unsafe fn for_each_input<T: Copy>(this: *mut Self, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<Self, *mut T>: Call<*mut ValueNode>,
    {
        DeoptInfoVisitor::<Self>::for_eager::<T>(this, f);
    }
}

pub trait ForEachInput<T, Function>: Sized {
    unsafe fn for_each_input(this: *mut Self, f: *mut T);
}

impl<T: Copy, U: Copy> ForEachInput<T, U> for EagerDeoptInfo
where
    DeoptInfoVisitorVisitSingleFrameClosure<Self, *mut T>: Call<*mut ValueNode>,
{
    #[inline(always)]
    unsafe fn for_each_input(this: *mut Self, f: *mut T) { EagerDeoptInfo::for_each_input::<T>(this, f) }
}

impl EagerDeoptInfo {
    pub unsafe fn for_each_input_allocate_eager_deopt_closure(this: *const Self, f: *mut AllocateEagerDeoptClosure) {
        DeoptInfoVisitor::<Self>::for_eager_allocate_eager_deopt_closure(this, f);
    }
}

impl LazyDeoptInfo {
    pub unsafe fn for_each_input<T: Copy>(this: *mut Self, f: *mut T)
    where
        DeoptInfoVisitorVisitSingleFrameClosure<Self, *mut T>: Call<*mut ValueNode>,
    {
        DeoptInfoVisitor::<Self>::for_lazy::<T>(this, f);
    }
}

impl<T: Copy, U: Copy> ForEachInput<T, U> for LazyDeoptInfo
where
    DeoptInfoVisitorVisitSingleFrameClosure<Self, *mut T>: Call<*mut ValueNode>,
{
    #[inline(always)]
    unsafe fn for_each_input(this: *mut Self, f: *mut T) { LazyDeoptInfo::for_each_input::<T>(this, f) }
}

impl LazyDeoptInfo {
    pub unsafe fn for_each_input_allocate_lazy_deopt_closure(this: *const Self, f: *mut AllocateLazyDeoptClosure) {
        DeoptInfoVisitor::<Self>::for_lazy_allocate_lazy_deopt_closure(this, f);
    }
}

impl EagerDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::for_each_input::<EagerDeoptInfoUnwrapClosure>(this, &mut EagerDeoptInfoUnwrapClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EagerDeoptInfoUnwrapClosure {
    pub _empty: u8,
}

impl LazyDeoptInfo {
    #[inline]
    pub unsafe fn unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::for_each_input::<LazyDeoptInfoUnwrapClosure>(this, &mut LazyDeoptInfoUnwrapClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyDeoptInfoUnwrapClosure {
    pub _empty: u8,
}
