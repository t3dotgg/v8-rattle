// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-deopt-frame-visitor.h

use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_interpreter_frame_state::CompactInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    AllocateElementsArray, BigIntBinaryOperation, BuiltinContinuationDeoptFrame, Call, CallBuiltin, CallForwardVarargs,
    CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike,
    CallWithSpread, CheckCacheIndicesNotCleared, CheckDerivedConstructResult, CheckDetectableCallable,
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
    Float64ToString, ForInNext, FunctionEntryStackCheck, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot,
    GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate,
    GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual,
    GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical,
    GenericStrictEqual, GenericSubtract, GetIterator, GetKeyedGeneric, GetTemplateObject, HandleNoHeapWritesInterrupt,
    HasInPrototypeChain, InlinedAllocation, InlinedArgumentsDeoptFrame, Int32AbsWithOverflow, Int32AddWithOverflow,
    Int32DecrementWithOverflow, Int32DivideWithOverflow, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32SubtractWithOverflow, Int32ToString,
    InterpretedDeoptFrame, JumpLoop, LazyDeoptInfo, LoadDictionaryField, LoadGlobal, LoadNamedFromSuperGeneric,
    LoadNamedGeneric, MaybeGrowFastElements, MigrateMapIfNeeded, NodeBase, NumberToString, ObjectIsArray,
    ProcessWasmArgument, ReduceInterruptBudgetForLoop, SetKeyedGeneric, SetNamedGeneric, SmiToString,
    StoreContextSlotWithWriteBarrier, StoreGlobal, StoreInArrayLiteralGeneric, StringConcat, StringEqual,
    StringLocaleCompareIntl, TestInstanceOf, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionElementsKindOrCheckMap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateHoleyFloat64AsSafeIntToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, ValueNode, VirtualObject, VirtualObjectAncestors, VirtualObjectList,
    deopt_frame_frame_type, virtual_object_for_each_slot_iteration_mode,
};
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545, MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
    RewireDeoptFramePhiRefs_Lambda,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{
    LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407,
    LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411,
};
use crate::src::maglev::maglev_regalloc::{
    StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
};
use crate::src::maglev::maglev_truncation::{
    PropagateTruncationProcessor_Process_Lambda_128, PropagateTruncationProcessor_Process_Lambda_133,
    PropagateTruncationProcessor_Process_Lambda_183, PropagateTruncationProcessor_Process_Lambda_188,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor<DeoptInfoT> {
    pub deopt_info_: *const DeoptInfoT,
    pub virtual_objects_: VirtualObjectList,
}

impl DeoptInfoVisitor<EagerDeoptInfo> {
    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_47a6f(
        deopt_info: *const EagerDeoptInfo,
        f: *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_979e7(deopt_info);
        Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_0a60b(
            &raw mut visitor,
            DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_7dbf4(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut EagerDeoptInfo_Unwrap_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4d17d::<EagerDeoptInfo_Unwrap_Lambda>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_68f52(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut RewireDeoptFramePhiRefs_Lambda<EagerDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_527f5(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_40002(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_297a2(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_96930(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5b961(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_9080e(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<EagerDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4c9a9(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_4c688(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<EagerDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_49683(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_4f6b7(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_3762b(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_0a60b(
        this: *mut Self,
        frame: *const DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    ) {
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_0a60b(this, DeoptFrame::parent_const(frame), f);
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_8e6e5(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_297a2(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_297a2(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_64dfc(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_3762b(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_3762b(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_f4f2b(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_8e6e5(
        this: *mut Self,
        frame: *const DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_40357(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted_const(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_35a26(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_const(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(frame)), &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<EagerDeoptInfo, *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda> { updated_f: &raw mut updated_f });
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_40357(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure_const(DeoptFrame::as_inlined_arguments_const(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_const(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                    >::maglev_call_ValueNode_ptr_const_40357(&raw const updated_f, *node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_40357(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub_const(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_40357(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub_const(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 =
                    BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_const(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                    >::maglev_call_ValueNode_ptr_const_40357(&raw const updated_f, *node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_40357(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation_const(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_64dfc(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                >::maglev_call_ValueNode_ptr_ref_const_7e394(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_ebc93(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)), &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<EagerDeoptInfo, *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545> { updated_f: &raw mut updated_f });
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                >::maglev_call_ValueNode_ptr_ref_const_7e394(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                    >::maglev_call_ValueNode_ptr_ref_const_7e394(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                >::maglev_call_ValueNode_ptr_ref_const_7e394(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                >::maglev_call_ValueNode_ptr_ref_const_7e394(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                    >::maglev_call_ValueNode_ptr_ref_const_7e394(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
                >::maglev_call_ValueNode_ptr_ref_const_7e394(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_f4f2b(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                >::maglev_call_ValueNode_ptr_ref_const_e35ae(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_9cdb2(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)), &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<EagerDeoptInfo, *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692> { updated_f: &raw mut updated_f });
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                >::maglev_call_ValueNode_ptr_ref_const_e35ae(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                    >::maglev_call_ValueNode_ptr_ref_const_e35ae(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                >::maglev_call_ValueNode_ptr_ref_const_e35ae(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                >::maglev_call_ValueNode_ptr_ref_const_e35ae(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                    >::maglev_call_ValueNode_ptr_ref_const_e35ae(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
                >::maglev_call_ValueNode_ptr_ref_const_e35ae(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_ForEager_EagerDeoptInfo_ptr_Lambda_ref_21_cc5f7<T: Copy>(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5f70b::<T>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForEager_EagerDeoptInfo_ptr_Lambda_ref_21_ef2c1<T: Copy>(
        deopt_info: *mut EagerDeoptInfo,
        f: *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_9a2ef::<T>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5f70b<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5f70b::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_d84e5::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_9a2ef<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_9a2ef::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_5d8d1::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_d84e5<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                >::maglev_call_ValueNode_ptr_ref_const_da4fb(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_0c091::<
                    T,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                >::maglev_call_ValueNode_ptr_ref_const_da4fb(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_da4fb(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                >::maglev_call_ValueNode_ptr_ref_const_da4fb(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                >::maglev_call_ValueNode_ptr_ref_const_da4fb(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_da4fb(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
                >::maglev_call_ValueNode_ptr_ref_const_da4fb(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_5d8d1<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                >::maglev_call_ValueNode_ptr_ref_const_d99b1(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_6cbf9::<
                    T,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                >::maglev_call_ValueNode_ptr_ref_const_d99b1(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_d99b1(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                >::maglev_call_ValueNode_ptr_ref_const_d99b1(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                >::maglev_call_ValueNode_ptr_ref_const_d99b1(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        EagerDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_d99b1(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    EagerDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
                >::maglev_call_ValueNode_ptr_ref_const_d99b1(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }
}

impl DeoptInfoVisitor<LazyDeoptInfo> {
    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_08ae4(
        deopt_info: *const LazyDeoptInfo,
        f: *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_979e7(deopt_info);
        if !DeoptFrame::parent_const(DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo)).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_a9131(
                &raw mut visitor,
                DeoptFrame::parent_const(DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_01676(
            &raw mut visitor,
            DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_6b3f2(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut LazyDeoptInfo_Unwrap_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4d17d::<LazyDeoptInfo_Unwrap_Lambda>(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_3c477::<LazyDeoptInfo_Unwrap_Lambda>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_cf954(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut RewireDeoptFramePhiRefs_Lambda<LazyDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_527f5(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_123e7(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_2868c(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_bb010(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_0b68d(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_1f106(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5b961(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2ca2f(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_a973c(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<LazyDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4c9a9(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2c313(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_88d80(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<LazyDeoptInfo>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_49683(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_6e043(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_a9131(
        this: *mut Self,
        frame: *const DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    ) {
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_a9131(this, DeoptFrame::parent_const(frame), f);
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_01676(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_bb010(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_Lambda_ref_DeoptFrame_ref_Lambda_ref_49_bb010(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_0b68d(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_01676(
        this: *mut Self,
        frame: *const DeoptFrame,
        f: *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_31ece(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted_const(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_8ba2d(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_const(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(frame)), &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<LazyDeoptInfo, *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda> { updated_f: &raw mut updated_f });
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_31ece(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure_const(DeoptFrame::as_inlined_arguments_const(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_const(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                    >::maglev_call_ValueNode_ptr_const_31ece(&raw const updated_f, *node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_31ece(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub_const(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_31ece(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub_const(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 =
                    BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_const(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                    >::maglev_call_ValueNode_ptr_const_31ece(&raw const updated_f, *node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
                >::maglev_call_ValueNode_ptr_const_31ece(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation_const(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_Lambda_ref_DeoptFrame_ref_Lambda_ref_57_0b68d(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                >::maglev_call_ValueNode_ptr_ref_const_dbfe8(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_b927b(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)), &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<LazyDeoptInfo, *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550> { updated_f: &raw mut updated_f });
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                >::maglev_call_ValueNode_ptr_ref_const_dbfe8(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                    >::maglev_call_ValueNode_ptr_ref_const_dbfe8(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                >::maglev_call_ValueNode_ptr_ref_const_dbfe8(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                >::maglev_call_ValueNode_ptr_ref_const_dbfe8(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                    >::maglev_call_ValueNode_ptr_ref_const_dbfe8(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
                >::maglev_call_ValueNode_ptr_ref_const_dbfe8(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_LazyDeoptInfo_ptr_Lambda_ref_27_52d75<T: Copy>(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_443af::<T>(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_cee67::<T>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_ForLazy_LazyDeoptInfo_ptr_Lambda_ref_27_0eea7<T: Copy>(
        deopt_info: *mut LazyDeoptInfo,
        f: *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
    ) {
        let mut visitor = Self::maglev_new_T_57db1(deopt_info);
        if !DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_f24a5::<T>(
                &raw mut visitor,
                DeoptFrame::parent(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
                f,
            );
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_b9b15::<T>(
            &raw mut visitor,
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            f,
        );
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_443af<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_443af::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_cee67::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_f24a5<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_f24a5::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_b9b15::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_cee67<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                >::maglev_call_ValueNode_ptr_ref_const_3daef(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_d2abb::<
                    T,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                >::maglev_call_ValueNode_ptr_ref_const_3daef(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_3daef(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                >::maglev_call_ValueNode_ptr_ref_const_3daef(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                >::maglev_call_ValueNode_ptr_ref_const_3daef(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_3daef(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
                >::maglev_call_ValueNode_ptr_ref_const_3daef(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_b9b15<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                >::maglev_call_ValueNode_ptr_ref_const_2c90d(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_ae39d::<
                    T,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                >::maglev_call_ValueNode_ptr_ref_const_2c90d(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_2c90d(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                >::maglev_call_ValueNode_ptr_ref_const_2c90d(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                >::maglev_call_ValueNode_ptr_ref_const_2c90d(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        LazyDeoptInfo,
                        *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                    >::maglev_call_ValueNode_ptr_ref_const_2c90d(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    LazyDeoptInfo,
                    *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
                >::maglev_call_ValueNode_ptr_ref_const_2c90d(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }
}

impl<DeoptInfoT: Copy> DeoptInfoVisitor<DeoptInfoT> {
    #[inline]
    pub unsafe fn maglev_new_T_979e7(deopt_info: *const DeoptInfoT) -> Self {
        Self {
            deopt_info_: deopt_info,
            virtual_objects_: DeoptFrame::GetVirtualObjects(DeoptInfo::top_frame_const(deopt_info as *const DeoptInfo)),
        }
    }

    #[inline]
    pub unsafe fn maglev_new_T_57db1(deopt_info: *mut DeoptInfoT) -> Self {
        Self {
            deopt_info_: deopt_info,
            virtual_objects_: DeoptFrame::GetVirtualObjects(DeoptInfo::top_frame(deopt_info as *mut DeoptInfo)),
        }
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4d17d<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut T,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4d17d::<T>(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_3c477::<T>(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_527f5(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_527f5(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_123e7(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5b961(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_5b961(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2ca2f(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4c9a9(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_4c9a9(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2c313(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_Visit_DeoptFrame_ref_Lambda_ref_49_49683(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            Self::maglev_Visit_DeoptFrame_ref_Lambda_ref_49_49683(this, DeoptFrame::parent(frame), f);
        }
        Self::maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_6e043(this, frame, f);
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_3c477<T: Copy>(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut T,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T> { this_: this, f };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)));
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_ba125::<
                    DeoptInfoT,
                    T,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<DeoptInfoT, *mut T> {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)));
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)));
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)));
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(&raw const updated_f, BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)));
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_123e7(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_6e3e1(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_3128f::<
                    DeoptInfoT,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        DeoptInfoT,
                        *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_6e3e1(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_6e3e1(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_6e3e1(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_6e3e1(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_6e3e1(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_6e3e1(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2ca2f(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                >::maglev_call_ValueNode_ptr_ref_const_1c57b(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_e8693::<
                    DeoptInfoT,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        DeoptInfoT,
                        *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                >::maglev_call_ValueNode_ptr_ref_const_1c57b(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                    >::maglev_call_ValueNode_ptr_ref_const_1c57b(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                >::maglev_call_ValueNode_ptr_ref_const_1c57b(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                >::maglev_call_ValueNode_ptr_ref_const_1c57b(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                    >::maglev_call_ValueNode_ptr_ref_const_1c57b(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
                >::maglev_call_ValueNode_ptr_ref_const_1c57b(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_2c313(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_915bb(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_fd7df::<
                    DeoptInfoT,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_915bb(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_915bb(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_915bb(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_915bb(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_915bb(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_915bb(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn maglev_VisitSingleFrame_DeoptFrame_ref_Lambda_ref_57_6e043(
        this: *mut Self,
        frame: *mut DeoptFrame,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
    ) {
        let mut updated_f = DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
        > {
            this_: this,
            f,
        };
        match DeoptFrame::type_(frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_11b77(
                    &raw const updated_f,
                    InterpretedDeoptFrame::closure(DeoptFrame::as_interpreted(frame)),
                );
                CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_584cb::<
                    DeoptInfoT,
                >(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut DeoptInfoVisitor_VisitSingleFrame_Lambda_80::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                    > {
                        updated_f: &raw mut updated_f,
                    },
                );
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_11b77(
                    &raw const updated_f,
                    InlinedArgumentsDeoptFrame::closure(DeoptFrame::as_inlined_arguments(frame)),
                );
                let range_1 = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
                for node in rt::each(range_1.begin(), range_1.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_11b77(&raw const updated_f, node);
                }
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_11b77(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::receiver(DeoptFrame::as_construct_stub(frame)),
                );
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_11b77(
                    &raw const updated_f,
                    ConstructInvokeStubDeoptFrame::context(DeoptFrame::as_construct_stub(frame)),
                );
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                let range_2 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
                for node in rt::each(range_2.begin(), range_2.end()) {
                    DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                        DeoptInfoT,
                        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                    >::maglev_call_ValueNode_ptr_ref_const_11b77(&raw const updated_f, node);
                }
                DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
                    DeoptInfoT,
                    *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
                >::maglev_call_ValueNode_ptr_ref_const_11b77(
                    &raw const updated_f,
                    BuiltinContinuationDeoptFrame::context(DeoptFrame::as_builtin_continuation(frame)),
                );
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor_VisitSingleFrame_Lambda_58<DeoptInfoT, Function> {
    pub this_: *mut DeoptInfoVisitor<DeoptInfoT>,
    pub f: Function,
}

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ef7ec =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<StoreContextSlotWithWriteBarrier>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2d3b8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallRuntime>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f89ff =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Construct>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_69eb2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericStrictEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_075de =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftRightLogical>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7b3f5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DeleteProperty>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_8bc52 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateShallowObjectLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1616a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DefineNamedOwnGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2b5e7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowIfNotCallable>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3157d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Int32ToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_88ddf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1b304 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_fda12 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericModulus>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_6da6e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseNot>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e2676 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateShallowArrayLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_91b24 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallForwardVarargs>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_0f90b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateRegExpLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3a31b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericMultiply>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_dc80e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Call>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a2d86 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowSuperNotCalledIfTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_0160e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericGreaterThan>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ed2ce =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<LazyDeoptInfo, *mut RewireDeoptFramePhiRefs_Lambda<LazyDeoptInfo>>;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7442a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowSuperAlreadyCalledIfNotTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_17c83 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<FastCreateClosure>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7474c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StoreGlobal>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_22875 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericNegate>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_92cc5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericIncrement>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_56613 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericExponentiate>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d2632 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericDecrement>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_58a85 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<LazyDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c052e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringLocaleCompareIntl>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a9f89 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<LazyDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3554d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseXor>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2313b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowIfNotSuperConstructor>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_16656 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToObject>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_de547 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftLeft>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3aa57 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownApiFunction>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d3d53 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Float64ToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_768b5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CheckDerivedConstructResult>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c452a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateFunctionContext>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_8dbba =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetKeyedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_11bc9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<HandleNoHeapWritesInterrupt>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_bdd6f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericDivide>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a6011 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownJSFunction>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_5c5d5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<FunctionEntryStackCheck>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_58e3a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetIterator>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2903e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadDictionaryField>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_35119 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3a650 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SmiToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_0be47 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseOr>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_9f2af =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ConstructForwardVarargs>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e53b1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericLessThanOrEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e07c2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a92a8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SetNamedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_6fd4e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<NumberToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_fc6c8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ConstructWithSpread>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2b3d3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<Throw>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_4e6de =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ReduceInterruptBudgetForLoop>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_69db1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericAdd>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a8caa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToName>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_8232c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadNamedFromSuperGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_9b666 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftRight>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c1011 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericLessThan>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_fe5dd =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ForInNext>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7346f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SetKeyedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ecf02 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallSelf>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1a876 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_852f4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericGreaterThanOrEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ab4a5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DefineKeyedOwnGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2c1c8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadGlobal>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_8d4d9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowReferenceErrorIfTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c8d55 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallWithArrayLike>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_59aed =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToNumberOrNumeric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_8b65e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<TestInstanceOf>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f3ebd =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ObjectIsArray>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_53837 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateArrayLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d3495 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericSubtract>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1931b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadNamedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_70daf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<BigIntBinaryOperation>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d58c6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateObjectLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f5fa0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringConcat>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2b99a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StoreInArrayLiteralGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ab7db =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallWithSpread>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_b00b7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<HasInPrototypeChain>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f96fc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetTemplateObject>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_02aff =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseAnd>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_cc02a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckStringOrStringWrapper>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_86166 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32DecrementWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1c53d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckTypedArrayBounds>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_956ee =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedInt32ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d9b88 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<ExtendPropertiesBackingStore>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e5dc7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateHoleyFloat64AsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_4df52 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<BigIntBinaryOperation>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c1f5b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32IncrementWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d65aa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<JumpLoop>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_5439b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHomomorphicMap>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a36ac =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_6924e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInt32Condition>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_db613 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHoleyFloat64IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_35c2e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagIntPtr>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f7d77 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<ReduceInterruptBudgetForLoop>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_4f0a0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<EagerDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_72b8b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32AddWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_bb695 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32MultiplyWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_957d7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32NegateWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_9bd0c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<ProcessWasmArgument>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7c1f7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckDetectableCallable>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_2273e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateCheckedNumberOrOddballToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_40ce5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_049af =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckStringOrOddball>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_72fa7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<TransitionElementsKindOrCheckMap>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a1e54 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValue>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_47066 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckUint32IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_3a98c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedIntPtrToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_5d064 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_6da9f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedInternalizedString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_16d8a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e6c6a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiIncrement>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f760e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_4352b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_33372 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32AbsWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_53fe5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c8aec =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHoleyFloat64NotHoleOrUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_9a403 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNumber>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_54983 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithMigrationAndDeopt>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_294b9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<MaybeGrowFastElements>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f54d3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<EagerDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_f4c00 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_cb815 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInstanceType>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_42703 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_585db =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckFloat64SameValue>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_dc059 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNotUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_7e08b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedObjectToIndex>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_5ba85 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckDynamicValue>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d5565 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagHoleyFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_b4af9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckJSReceiverOrNullOrUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_824d0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToUint8Clamped>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_fb183 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValueEqualsString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_de1cf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckpointedJump>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_35899 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithAlreadyLoadedMap>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a5ded =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TestInstanceOf>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_e1ef7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInt32IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_75b7b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<AllocateElementsArray>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_65ef7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToHoleyFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_db5af =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateFloat64AsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_643d7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<Deopt>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c3fe2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CallKnownBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d70e6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<EagerDeoptInfo, *mut RewireDeoptFramePhiRefs_Lambda<EagerDeoptInfo>>;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_83bb4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32ModulusWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_aabf0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_759e0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateCheckedNumberAsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_98879 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Float64SpeculateSafeAdd>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_6d7d6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckSymbol>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_dce9b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedIntPtrToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_af469 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_67898 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValueEqualsInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_1423f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNotHole>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a310a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckTypedArrayValid>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_97b9b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_58608 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<MigrateMapIfNeeded>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_bc77d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithMigration>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_36ad2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckCacheIndicesNotCleared>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_ad4ce =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_20e20 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHeapObject>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d05a2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d9a51 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiUntag>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a5f31 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateUnsafeNumberAsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_14f04 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_d73c4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32SubtractWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_90e45 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Call>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_5e226 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedUint32ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_14f1b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckJSDataViewBounds>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_49516 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32DivideWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_93cd7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_c2eab =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckFloat64IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_a0128 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckIntPtrIsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_eeae6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMaps>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_58_16baa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiDecrement>,
    >;

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_const_40357(this: *const Self, mut node: *mut ValueNode) {
        node = ValueNode::Unwrap(node);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (*node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_1ddab(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda::call((*this).f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        LazyDeoptInfo,
        *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_const_31ece(this: *const Self, mut node: *mut ValueNode) {
        node = ValueNode::Unwrap(node);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (*node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_682b4(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda::call((*this).f, node);
    }
}

impl<DeoptInfoT: Copy, T: Copy> DeoptInfoVisitor_VisitSingleFrame_Lambda_58<DeoptInfoT, *mut T> {
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_0b017(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_023d5::<
                    T,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
            }
        }
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<DeoptInfoT, *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_6e3e1(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_914e3::<
                    DeoptInfoT,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        RewireDeoptFramePhiRefs_Lambda::<DeoptInfoT>::call((*this).f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_7e394(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_55489(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545::call((*this).f, *node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<DeoptInfoT, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_1c57b(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_fda73(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda::call((*this).f, *node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        DeoptInfoT,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_915bb(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_d0bc1::<
                    DeoptInfoT,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407::<DeoptInfoT>::call((*this).f, *node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        DeoptInfoT,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_11b77(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_b0885::<
                    DeoptInfoT,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411::<DeoptInfoT>::call((*this).f, *node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<
        EagerDeoptInfo,
        *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_e35ae(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_a267e(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692::call((*this).f, *node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<EagerDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_128<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_da4fb(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_13457::<
                    T,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        PropagateTruncationProcessor_Process_Lambda_128::<T>::call((*this).f, *node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<EagerDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_183<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_d99b1(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_5121d::<
                    T,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        PropagateTruncationProcessor_Process_Lambda_183::<T>::call((*this).f, *node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<LazyDeoptInfo, *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_dbfe8(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_Lambda_ref_VirtualObjectList_Lambda_ref_ForEachSlotIterati_68886(vobject, (*(*this).this_).virtual_objects_, (*this).f, virtual_object_for_each_slot_iteration_mode::kForDeopt, std::ptr::null::<VirtualObjectAncestors>());
                return;
            }
        }
        MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550::call((*this).f, *node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<LazyDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_133<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_3daef(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_be7f9::<
                    T,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        PropagateTruncationProcessor_Process_Lambda_133::<T>::call((*this).f, *node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_58<LazyDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_188<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_const_2c90d(this: *const Self, node: *mut *mut ValueNode) {
        *node = ValueNode::UnwrapAndUpdateUseCountForDeopt(*node, &raw const (*(*this).this_).virtual_objects_);
        let alloc_ = NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(
            &raw mut (**node).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::FindAllocatedWith(&raw const (*(*this).this_).virtual_objects_, alloc_);
            if !vobject.is_null()
                && (!InlinedAllocation::HasBeenAnalysed(alloc_) || InlinedAllocation::HasBeenElided(alloc_))
            {
                VirtualObject::maglev_ForEachNestedRuntimeInput_VirtualObjectList_Lambda_ref_ForEachSlotIterati_6adc3::<
                    T,
                >(
                    vobject,
                    (*(*this).this_).virtual_objects_,
                    (*this).f,
                    virtual_object_for_each_slot_iteration_mode::kForDeopt,
                    std::ptr::null::<VirtualObjectAncestors>(),
                );
                return;
            }
        }
        PropagateTruncationProcessor_Process_Lambda_188::<T>::call((*this).f, *node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptInfoVisitor_VisitSingleFrame_Lambda_80<DeoptInfoT, Function> {
    pub updated_f: *mut DeoptInfoVisitor_VisitSingleFrame_Lambda_58<DeoptInfoT, Function>,
}

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e3e61 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<LazyDeoptInfo, *mut RewireDeoptFramePhiRefs_Lambda<LazyDeoptInfo>>;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_540aa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithAlreadyLoadedMap>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1e51d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Call>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_0e29a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32AddWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_7ceb3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericLessThan>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_25254 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetTemplateObject>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c964e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<FastCreateClosure>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_230de =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithMigrationAndDeopt>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b209e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckSymbol>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6bffa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowIfNotSuperConstructor>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_fb84c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNumber>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3cd3b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4e9cb =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_32255 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<EagerDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6cc2c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckpointedJump>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_feb0a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHoleyFloat64IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_16777 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadNamedFromSuperGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_34d9e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CallKnownBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ea768 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32MultiplyWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_0d0be =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateFloat64AsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d115e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNotUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_391ef =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Call>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_72900 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckJSDataViewBounds>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_fcfa6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StoreInArrayLiteralGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_63fb7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Float64SpeculateSafeAdd>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ab122 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringLocaleCompareIntl>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1549b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<EagerDeoptInfo, *mut RewireDeoptFramePhiRefs_Lambda<EagerDeoptInfo>>;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1caab =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagIntPtr>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a8b8d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInt32IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_35efa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckTypedArrayValid>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_fc085 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<LazyDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c3864 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ForInNext>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_7cd8b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateCheckedNumberOrOddballToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e3662 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericModulus>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3cc88 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<AllocateElementsArray>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6f00b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedObjectToIndex>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_12614 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b25c0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_25d64 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckJSReceiverOrNullOrUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f86fc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ReduceInterruptBudgetForLoop>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c007a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32DivideWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b2509 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DefineKeyedOwnGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_cfffc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckIntPtrIsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6f08f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32ModulusWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a9b6e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseNot>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_eb094 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DefineNamedOwnGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6ccbb =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericDecrement>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6f623 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<LazyDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e45f5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateShallowArrayLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d9051 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<MigrateMapIfNeeded>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b28cb =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericDivide>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_862e5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_63e6e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadNamedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_5a6fc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e89e8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetIterator>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8f1e6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<ExtendPropertiesBackingStore>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c47b4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValue>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_22769 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GetKeyedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_2c7f9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<JumpLoop>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6c583 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericIncrement>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4169f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToHoleyFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_310a0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericAdd>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c4585 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadGlobal>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_241d9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d42e8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_dc26d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedUint32ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4e20b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownApiFunction>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_0f2bc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericExponentiate>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_30303 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<TransitionElementsKindOrCheckMap>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a68c3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<EagerDeoptInfo>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_aed51 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowReferenceErrorIfTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_bff13 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInstanceType>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_caa22 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SetNamedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_04445 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<Throw>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a7aad =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiUntag>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_dd5e7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ConstructForwardVarargs>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_62436 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32NegateWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_286d0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownJSFunction>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_bf4e5 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowSuperAlreadyCalledIfNotTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_58d09 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseOr>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c4c43 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateFunctionContext>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ac28e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32SubtractWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_bdae0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToObject>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c58fc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMapsWithMigration>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e8458 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_83aa7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericStrictEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ba930 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<StoreContextSlotWithWriteBarrier>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4725f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHomomorphicMap>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_662a3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<MaybeGrowFastElements>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3a109 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32IncrementWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_91e5a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericLessThanOrEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a100a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallForwardVarargs>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_07515 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseAnd>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b2be3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32DecrementWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a1eb9 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagUint32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_dba3f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftRight>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_7d2f8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckNotHole>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1c62a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<Int32AbsWithOverflow>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_dae2c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedInt32ToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_9c9cf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHeapObject>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_2afb4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericSubtract>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_188d4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateShallowObjectLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e121c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallRuntime>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_eb3b7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValueEqualsInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ab888 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckStringOrOddball>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_819d0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_0ffaf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckValueEqualsString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f574f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallWithSpread>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_89ec3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<BigIntBinaryOperation>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_afd9b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckCacheIndicesNotCleared>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_db2ff =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallWithArrayLike>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c26d1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<DeleteProperty>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3f0a1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckDetectableCallable>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_2f822 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StoreGlobal>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f957a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedNumberOrOddballToUint8Clamped>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_917f1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckStringOrStringWrapper>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_11d52 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<ReduceInterruptBudgetForLoop>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d0ea2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToName>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8295a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<ProcessWasmArgument>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_23d8e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftRightLogical>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_cbb1b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a8551 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedInternalizedString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a9f12 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckDynamicValue>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6a896 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckInt32Condition>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_29865 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8bf91 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateCheckedNumberAsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_033c7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateUnsafeNumberAsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8ac56 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ObjectIsArray>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_cc7a6 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Int32ToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_21133 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SetKeyedGeneric>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_85a1b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericBitwiseXor>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a3445 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CheckDerivedConstructResult>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_7265d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<FunctionEntryStackCheck>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_508bb =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowSuperNotCalledIfTdzHole>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_0a229 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedHoleyFloat64ToSmiSizedInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8043f =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericShiftLeft>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ea6cc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckMaps>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_7ab89 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<SmiToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_11bc8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateRegExpLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3ffe3 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Construct>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f3910 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckHoleyFloat64NotHoleOrUndefined>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c0daf =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ConstructWithSpread>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_eb671 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckUint32IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d4119 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<Float64ToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_08a14 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericMultiply>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d3195 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedIntPtrToUint32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d7ce0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckTypedArrayBounds>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4a8fc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TestInstanceOf>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_21eaa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<HandleNoHeapWritesInterrupt>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_16242 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiDecrement>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_470f7 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<Deopt>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8e8b2 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallSelf>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_11a54 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckSmi>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_4a543 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericGreaterThanOrEqual>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8d4b8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateObjectLiteral>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1e30b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckString>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_955fa =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckFloat64IsSmi>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_8fa14 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CallKnownBuiltin>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_b144c =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<BigIntBinaryOperation>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_22983 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericGreaterThan>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_d2386 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f0ad1 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<HasInPrototypeChain>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ee42a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagHoleyFloat64>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a3281 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<TestInstanceOf>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3341e =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<ToNumberOrNumeric>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_6cbcc =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiIncrement>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_39465 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericNegate>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_f6ebb =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_183<CheckFloat64SameValue>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_cc4ab =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_188<ThrowIfNotCallable>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_3fb5a =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<TruncateHoleyFloat64AsSafeIntToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_e91d8 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<LoadDictionaryField>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_ade6b =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedSmiTagInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_89b19 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<StringConcat>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_c9a56 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<NumberToString>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_1531d =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<GenericEqual>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_a7f44 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedFloat64ToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_EagerDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_25dc0 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_128<CheckedIntPtrToInt32>,
    >;

pub type maglev_DeoptInfoVisitor_LazyDeoptInfo_VisitSingleFrame_Lambda_ref_Lambda_80_961c4 =
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut PropagateTruncationProcessor_Process_Lambda_133<CreateArrayLiteral>,
    >;

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_0ca03(
        this: *const Self,
        node: *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
        >::maglev_call_ValueNode_ptr_const_40357((*this).updated_f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        LazyDeoptInfo,
        *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_94bf1(
        this: *const Self,
        node: *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
        >::maglev_call_ValueNode_ptr_const_31ece((*this).updated_f, node);
    }
}

impl<DeoptInfoT: Copy, T: Copy> DeoptInfoVisitor_VisitSingleFrame_Lambda_80<DeoptInfoT, *mut T> {
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_1fa8b(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut T>::maglev_call_ValueNode_ptr_ref_const_0b017(
            (*this).updated_f,
            node,
        );
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<DeoptInfoT, *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_c0645(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<DeoptInfoT, *mut RewireDeoptFramePhiRefs_Lambda<DeoptInfoT>>::maglev_call_ValueNode_ptr_ref_const_6e3e1((*this).updated_f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_63f78(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
        >::maglev_call_ValueNode_ptr_ref_const_7e394((*this).updated_f, node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<DeoptInfoT, *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_29569(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
        >::maglev_call_ValueNode_ptr_ref_const_1c57b((*this).updated_f, node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        DeoptInfoT,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_ea571(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT>,
        >::maglev_call_ValueNode_ptr_ref_const_915bb((*this).updated_f, node);
    }
}

impl<DeoptInfoT: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        DeoptInfoT,
        *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_ba69d(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            DeoptInfoT,
            *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT>,
        >::maglev_call_ValueNode_ptr_ref_const_11b77((*this).updated_f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<
        EagerDeoptInfo,
        *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_79b62(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
        >::maglev_call_ValueNode_ptr_ref_const_e35ae((*this).updated_f, node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<EagerDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_128<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_c117b(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
        >::maglev_call_ValueNode_ptr_ref_const_da4fb((*this).updated_f, node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<EagerDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_183<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_a45c1(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            EagerDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
        >::maglev_call_ValueNode_ptr_ref_const_d99b1((*this).updated_f, node);
    }
}

impl
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<LazyDeoptInfo, *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_c30b0(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
        >::maglev_call_ValueNode_ptr_ref_const_dbfe8((*this).updated_f, node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<LazyDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_133<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_620cf(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
        >::maglev_call_ValueNode_ptr_ref_const_3daef((*this).updated_f, node);
    }
}

impl<T: Copy>
    DeoptInfoVisitor_VisitSingleFrame_Lambda_80<LazyDeoptInfo, *mut PropagateTruncationProcessor_Process_Lambda_188<T>>
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_ref_Register_const_f1cfb(
        this: *const Self,
        node: *mut *mut ValueNode,
        reg: Register,
    ) {
        DeoptInfoVisitor_VisitSingleFrame_Lambda_58::<
            LazyDeoptInfo,
            *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
        >::maglev_call_ValueNode_ptr_ref_const_2c90d((*this).updated_f, node);
    }
}

impl EagerDeoptInfo {
    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_e9070(
        this: *mut Self,
        f: *mut EagerDeoptInfo_Unwrap_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_7dbf4(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_ab856(
        this: *mut Self,
        f: *mut RewireDeoptFramePhiRefs_Lambda<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_68f52(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_b3201(
        this: *mut Self,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_40002(this, f);
    }

    pub unsafe fn ForEachInput_Lambda_ref(
        this: *mut Self,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_96930(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_261b6(
        this: *mut Self,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_9080e(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_55695(
        this: *mut Self,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_4c688(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_108_65d9b(
        this: *mut Self,
        f: *mut StraightForwardRegisterAllocator_SaveRegisterSnapshot_Lambda_1692,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_4f6b7(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_ref_108_be42b<T: Copy>(
        this: *mut Self,
        f: *mut PropagateTruncationProcessor_Process_Lambda_128<T>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_EagerDeoptInfo_ptr_Lambda_ref_21_cc5f7::<T>(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_ref_108_dfa49<T: Copy>(
        this: *mut Self,
        f: *mut PropagateTruncationProcessor_Process_Lambda_183<T>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_EagerDeoptInfo_ptr_Lambda_ref_21_ef2c1::<T>(this, f);
    }

    pub unsafe fn ForEachInput_Lambda_const(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_AllocateEagerDeopt_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForEager_Lambda_ref_EagerDeoptInfo_ptr_Lambda_ref_21_47a6f(this, f);
    }
}

impl LazyDeoptInfo {
    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_118_4bf61(
        this: *mut Self,
        f: *mut LazyDeoptInfo_Unwrap_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_6b3f2(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_118_e1000(
        this: *mut Self,
        f: *mut RewireDeoptFramePhiRefs_Lambda<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_cf954(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_118_f4042(
        this: *mut Self,
        f: *mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_2868c(this, f);
    }

    pub unsafe fn ForEachInput_Lambda_ref(
        this: *mut Self,
        f: *mut RecomputePhiUseHintsProcessor_PostProcessGraph_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_1f106(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_118_003dc(
        this: *mut Self,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_a973c(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_Lambda_ref_118_67b18(
        this: *mut Self,
        f: *mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<Self>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_88d80(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_ref_118_55d87<T: Copy>(
        this: *mut Self,
        f: *mut PropagateTruncationProcessor_Process_Lambda_133<T>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_LazyDeoptInfo_ptr_Lambda_ref_27_52d75::<T>(this, f);
    }

    pub unsafe fn maglev_ForEachInput_Lambda_ref_118_efe9d<T: Copy>(
        this: *mut Self,
        f: *mut PropagateTruncationProcessor_Process_Lambda_188<T>,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_LazyDeoptInfo_ptr_Lambda_ref_27_0eea7::<T>(this, f);
    }

    pub unsafe fn ForEachInput_Lambda_const(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocator_AllocateLazyDeopt_Lambda,
    ) {
        DeoptInfoVisitor::<Self>::maglev_ForLazy_Lambda_ref_LazyDeoptInfo_ptr_Lambda_ref_27_08ae4(this, f);
    }
}

impl EagerDeoptInfo {
    #[inline]
    pub unsafe fn Unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::maglev_ForEachInput_Lambda_Lambda_ref_108_e9070(this, &mut EagerDeoptInfo_Unwrap_Lambda { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EagerDeoptInfo_Unwrap_Lambda {
    pub _empty: u8,
}

impl LazyDeoptInfo {
    #[inline]
    pub unsafe fn Unwrap(this: *mut Self) {
        // The visitor automatically unwrap conversion, identities and ReturnedValues.
        Self::maglev_ForEachInput_Lambda_Lambda_ref_118_4bf61(this, &mut LazyDeoptInfo_Unwrap_Lambda { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyDeoptInfo_Unwrap_Lambda {
    pub _empty: u8,
}
