// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple
// What libv8.so has in another form than src/copies/lib/tuple.rs, or alone.

use super::*;
use crate::lib::tuple::{
    TupleImplAbortReason_2, TupleImplAllocationAlignment, TupleImplAllocationType, TupleImplBoolBlock,
    TupleImplBoolNativeModule, TupleImplBoolOpEffects, TupleImplBoolSharedFlag, TupleImplByteArray,
    TupleImplConstantOpStorage, TupleImplConvertOpKind, TupleImplConvertReceiverMode, TupleImplDeoptimizeParameters,
    TupleImplDeoptimizeReasonAssertCondition_2, TupleImplDeoptimizeReasonFloat64_2,
    TupleImplDeoptimizeReasonHeapObjectRef_2, TupleImplDeoptimizeReasonI32_2,
    TupleImplDeoptimizeReasonInternalizedStringRef_2, TupleImplElementsKind, TupleImplF64XsumResult,
    TupleImplFeedbackCell, TupleImplFeedbackSourceGrowFastElementsMode, TupleImplFeedbackSourceJSPrimitiveKind,
    TupleImplFloatRepresentationFloatBinopOpKind, TupleImplFloatRepresentationFloatUnaryOpKind,
    TupleImplFloatRepresentationNumericKind, TupleImplFrameStateData, TupleImplI16_2U16, TupleImplI32AbstractCode,
    TupleImplI32ArgumentsLengthOpKind, TupleImplI32AtomicWord32PairOpKind, TupleImplI32CreateArgumentsType,
    TupleImplI32I32_2, TupleImplI32SourcePosition, TupleImplI32U16, TupleImplInput,
    TupleImplInputAssumptionsObjectIsOpKind, TupleImplInputAssumptionsUntaggedKind,
    TupleImplInputAssumptionsUntaggedKind_2, TupleImplLabelI16, TupleImplLabelI32, TupleImplLabelStandardCharacterSet,
    TupleImplLabelU16, TupleImplLazyDeoptOnThrowGenericBinopOpKind, TupleImplLazyDeoptOnThrowGenericUnopOpKind,
    TupleImplLazyDeoptOnThrowObjectConversion, TupleImplLazyDeoptOnThrowStringToCaseIntlOpKind,
    TupleImplMaybeAssignedFlag, TupleImplModuleTypeIndex2, TupleImplNodeNode_2, TupleImplNodeTypeRegister,
    TupleImplNodeZoneLabelRef, TupleImplOpEffects, TupleImplRegister, TupleImplRegisterRepresentationComparisonOpKind,
    TupleImplRegisterRepresentationU16, TupleImplSharedFlagStrongAliasCheckForNull,
    TupleImplSimd128LoadPairDeinterleaveOpKind, TupleImplSmiTagged_2, TupleImplStackCheckFlagI32,
    TupleImplStackCheckFlagU16, TupleImplTrapIdBool, TupleImplTrapIdValueType, TupleImplU16, TupleImplU32I16,
    TupleImplU32Input, TupleImplU32ScopeInfo, TupleImplU32StandardCharacterSet, TupleImplU32U16, TupleImplU32U32,
    TupleImplU8Array, TupleImplU8Simd128ExtractLaneOpKind, TupleImplU8Simd128ReplaceLaneOpKind, TupleImplU8ZoneVector,
    TupleImplWord32VWord32, TupleImplWordRepresentationOverflowCheckedBinopOpKind,
    TupleImplWordRepresentationOverflowCheckedUnaryOpKind, TupleImplWordRepresentationShiftOpKind,
    TupleImplWordRepresentationWordBinopOpKind, TupleImplWordRepresentationWordUnaryOpKind, TupleImplZoneLabelRefUsize,
};

impl TupleImplU8 {
    #[inline]
    pub unsafe fn with_forward_args_value_type(
        p1: __forward_args,
        __args: Ptr<vector<ValueType, allocator<ValueType>>>,
        __args_2: Ptr<vector<u8, allocator<u8>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafValueType::with_value_vector(__args),
            base___tuple_leaf_: TupleLeafU8_1::with_value_vector(__args_2),
            _of: PhantomData,
        }
    }
}

impl TupleImplU8ZoneVector {
    #[inline]
    pub unsafe fn construct_with_forward_args_label(
        &self,
        p1: __forward_args,
        __args: Ptr<label::Label>,
        __args_2: Ptr<ZoneVector<u8>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, Ptr<label::Label>>>().m() = __tuple_leaf::with_value(__args);
        self.base___tuple_leaf_.construct_with_move(__args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_label(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, Ptr<label::Label>>>().m() = other.base___tuple_leaf;
        self.base___tuple_leaf_.construct_copy(other.base___tuple_leaf_.p());
    }
}

impl TupleImplF64XsumResult {
    #[inline]
    pub unsafe fn with_forward_args_xsum_result(p1: __forward_args, __args: XsumResult, __args_2: i32) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_value_i32(__args_2),
            _of: PhantomData,
        }
    }
}

impl TupleImplNodeNode_2 {
    #[inline]
    pub unsafe fn with_forward_args_node(
        p1: __forward_args,
        __args: Ptr<Ptr<rt::c_void>>,
        __args_2: Ptr<Ptr<rt::c_void>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_ptrrtcvoid(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_ptrrtcvoid(__args_2),
            _of: PhantomData,
        }
    }
}

impl TupleImplWord32ConstOrVWord32 {
    #[inline]
    pub unsafe fn with_forward_args_word32(p1: __forward_args, __args: V<Word32>, __args_2: V<Word32>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_4::<_, Word32>(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_4::<_, Word32>(__args_2),
            _of: PhantomData,
        }
    }
}

impl TupleImplNodeZoneLabelRef {
    #[inline]
    pub unsafe fn with_forward_args_zone_label_ref(
        p1: __forward_args,
        __args: ZoneLabelRef,
        __args_2: Ptr<HandleNoHeapWritesInterrupt>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Ptr<Node>>::with_value_handle_no_heap_writes_interrupt(__args_2),
            _of: PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolDeoptimizeParameters {
    pub __base: TupleImplDeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolTrapId {
    pub __base: TupleImplTrapIdBool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolFrameStateData {
    pub __base: TupleImplFrameStateData,
}

impl TupleTSCallDescriptor {
    #[inline]
    pub unsafe fn new(__t: Ptr<TSCallDescriptor>, __t_2: OpEffects) -> Self {
        Self { __base: TupleImplOpEffects::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTSCallDescriptor {
    pub __base: TupleImplOpEffects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStructType {
    pub __base: TupleImplModuleTypeIndex2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32I32 {
    pub __base: TupleImplI32I32_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32DeoptimizeReason {
    pub __base: TupleImplDeoptimizeReasonI32_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32Label {
    pub __base: TupleImplLabelI32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32MaybeAssignedFlag {
    pub __base: TupleImplMaybeAssignedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32StackCheckFlag {
    pub __base: TupleImplStackCheckFlagI32,
}

impl TupleI16U32 {
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: u32) -> Self {
        Self { __base: TupleImplU32I16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16U32 {
    pub __base: TupleImplU32I16,
}

impl TupleI16Label {
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: Ptr<label::Label>) -> Self {
        Self { __base: TupleImplLabelI16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16Label {
    pub __base: TupleImplLabelI16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNativeModule {
    pub __base: TupleImplBoolNativeModule,
}

impl TupleNativeModule {
    #[inline]
    pub unsafe fn new(__u: shared_ptr<NativeModule>, __u_2: Ptr<bool>) -> Self {
        Self { __base: TupleImplBoolNativeModule::with___forward_args_3(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU32U32 {
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: u32) -> Self {
        Self { __base: TupleImplU32U32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32U32 {
    pub __base: TupleImplU32U32,
}

impl TupleU16I32 {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i32) -> Self {
        Self { __base: TupleImplI32U16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16I32 {
    pub __base: TupleImplI32U16,
}

impl TupleU16I16 {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i16) -> Self {
        Self { __base: TupleImplI16_2U16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16I16 {
    pub __base: TupleImplI16_2U16,
}

impl TupleU16U32 {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u32) -> Self {
        Self { __base: TupleImplU32U16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16U32 {
    pub __base: TupleImplU32U16,
}

impl TupleU16U16 {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u16) -> Self {
        Self { __base: TupleImplU16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16U16 {
    pub __base: TupleImplU16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16Label {
    pub __base: TupleImplLabelU16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16RegisterRepresentation {
    pub __base: TupleImplRegisterRepresentationU16,
}

impl TupleU16StackCheckFlag {
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: StackCheckFlag) -> Self {
        Self { __base: TupleImplStackCheckFlagU16::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16StackCheckFlag {
    pub __base: TupleImplStackCheckFlagU16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSharedFlag {
    pub __base: TupleImplBoolSharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAllocationType {
    pub __base: TupleImplAllocationAlignment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCreateArgumentsType {
    pub __base: TupleImplI32CreateArgumentsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloat64 {
    pub __base: TupleImplDeoptimizeReasonFloat64_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleScopeInfo {
    pub __base: TupleImplU32ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSharedFunctionInfoFeedbackCell {
    pub __base: TupleImplFeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelByteArray {
    pub __base: TupleImplByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelU8 {
    pub __base: TupleImplU8ZoneVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObjectConversionLazyDeoptOnThrow {
    pub __base: TupleImplLazyDeoptOnThrowObjectConversion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterRegister {
    pub __base: TupleImplRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterZoneLabelRef {
    pub __base: TupleImplZoneLabelRefUsize,
}

impl TupleSourcePosition {
    #[inline]
    pub unsafe fn new(__u: SourcePosition, __u_2: i32) -> Self {
        Self { __base: TupleImplI32SourcePosition::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSourcePosition {
    pub __base: TupleImplI32SourcePosition,
}

impl TupleAbstractCode {
    #[inline]
    pub unsafe fn new(__u: Tagged<AbstractCode>, __u_2: i32) -> Self {
        Self { __base: TupleImplI32AbstractCode::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAbstractCode {
    pub __base: TupleImplI32AbstractCode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleXsumResult {
    pub __base: TupleImplF64XsumResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCheckForNull {
    pub __base: TupleImplSharedFlagStrongAliasCheckForNull,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGrowFastElementsMode {
    pub __base: TupleImplFeedbackSourceGrowFastElementsMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleHeapObjectRef {
    pub __base: TupleImplDeoptimizeReasonHeapObjectRef_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInternalizedStringRef {
    pub __base: TupleImplDeoptimizeReasonInternalizedStringRef_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSTypedArrayRef {
    pub __base: TupleImplElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNativeContextRef {
    pub __base: TupleImplConvertReceiverMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleArgumentsLengthOpKind {
    pub __base: TupleImplI32ArgumentsLengthOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAtomicWord32PairOpKind {
    pub __base: TupleImplI32AtomicWord32PairOpKind,
}

impl TupleBlock {
    #[inline]
    pub unsafe fn new(__t: Ptr<Block>, __t_2: bool) -> Self {
        Self { __base: TupleImplBoolBlock::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBlock {
    pub __base: TupleImplBoolBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleComparisonOpKind {
    pub __base: TupleImplRegisterRepresentationComparisonOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstantOpKind {
    pub __base: TupleImplConstantOpStorage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUntaggedKind {
    pub __base: TupleImplInputAssumptionsUntaggedKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSPrimitiveKind {
    pub __base: TupleImplFeedbackSourceJSPrimitiveKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConvertOpKind {
    pub __base: TupleImplConvertOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloatBinopOpKind {
    pub __base: TupleImplFloatRepresentationFloatBinopOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloatUnaryOpKind {
    pub __base: TupleImplFloatRepresentationFloatUnaryOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGenericBinopOpKind {
    pub __base: TupleImplLazyDeoptOnThrowGenericBinopOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGenericUnopOpKind {
    pub __base: TupleImplLazyDeoptOnThrowGenericUnopOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLoadOpKind {
    pub __base: TupleImplSimd128LoadPairDeinterleaveOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNewArrayOpKind {
    pub __base: TupleImplAllocationType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumericKind {
    pub __base: TupleImplFloatRepresentationNumericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObjectIsOpKind {
    pub __base: TupleImplInputAssumptionsObjectIsOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOpEffects {
    pub __base: TupleImplBoolOpEffects,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOverflowCheckedBinopOpKind {
    pub __base: TupleImplWordRepresentationOverflowCheckedBinopOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOverflowCheckedUnaryOpKind {
    pub __base: TupleImplWordRepresentationOverflowCheckedUnaryOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleShiftOpKind {
    pub __base: TupleImplWordRepresentationShiftOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ExtractLaneOpKind {
    pub __base: TupleImplU8Simd128ExtractLaneOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ReplaceLaneOpKind {
    pub __base: TupleImplU8Simd128ReplaceLaneOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ShuffleOpKind {
    pub __base: TupleImplU8Array,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringToCaseIntlOpKind {
    pub __base: TupleImplLazyDeoptOnThrowStringToCaseIntlOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUntaggedKind_2 {
    pub __base: TupleImplInputAssumptionsUntaggedKind_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWordBinopOpKind {
    pub __base: TupleImplWordRepresentationWordBinopOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWordUnaryOpKind {
    pub __base: TupleImplWordRepresentationWordUnaryOpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterNodeType {
    pub __base: TupleImplNodeTypeRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAssertConditionAbortReason {
    pub __base: TupleImplAbortReason_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAssertConditionDeoptimizeReason {
    pub __base: TupleImplDeoptimizeReasonAssertCondition_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputU32 {
    pub __base: TupleImplU32Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputSmi {
    pub __base: TupleImplSmiTagged_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputInput {
    pub __base: TupleImplInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleZoneLabelRef {
    pub __base: TupleImplNodeZoneLabelRef,
}

impl TupleStandardCharacterSetU32 {
    #[inline]
    pub unsafe fn new(__u: StandardCharacterSet, __u_2: u32) -> Self {
        Self { __base: TupleImplU32StandardCharacterSet::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStandardCharacterSetU32 {
    pub __base: TupleImplU32StandardCharacterSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStandardCharacterSetLabel {
    pub __base: TupleImplLabelStandardCharacterSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeTrapId {
    pub __base: TupleImplTrapIdValueType,
}

impl TupleVV<V<Word32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: TupleImplWord32VWord32::new() } }
}

impl TupleBoolDeoptimizeParameters {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: Ptr<DeoptimizeParameters>) -> Self {
        Self { __base: TupleImplDeoptimizeParameters::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleBoolTrapId {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: TrapId) -> Self {
        Self { __base: TupleImplTrapIdBool::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleBoolFrameStateData {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: Ptr<FrameStateData>) -> Self {
        Self { __base: TupleImplFrameStateData::with___forward_args_5(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleStructType {
    #[inline]
    pub unsafe fn new(__t: Ptr<StructType>, __t_2: ModuleTypeIndex) -> Self {
        Self { __base: TupleImplModuleTypeIndex2::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleU16RegisterRepresentation {
    #[inline]
    pub unsafe fn new(__t: u16, __t_2: RegisterRepresentation) -> Self {
        Self {
            __base: TupleImplRegisterRepresentationU16::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleSharedFlag {
    #[inline]
    pub unsafe fn new(__t: SharedFlag, __t_2: bool) -> Self {
        Self { __base: TupleImplBoolSharedFlag::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleAllocationType {
    #[inline]
    pub unsafe fn new(__t: AllocationType, __t_2: AllocationAlignment) -> Self {
        Self { __base: TupleImplAllocationAlignment::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleCreateArgumentsType {
    #[inline]
    pub unsafe fn new(__t: CreateArgumentsType, __t_2: i32) -> Self {
        Self { __base: TupleImplI32CreateArgumentsType::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleScopeInfo {
    #[inline]
    pub unsafe fn new(__t: Handle_2<ScopeInfo>, __t_2: u32) -> Self {
        Self { __base: TupleImplU32ScopeInfo::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Handle_2<ScopeInfo>, __u_2: u32) -> Self {
        Self { __base: TupleImplU32ScopeInfo::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleSharedFunctionInfoFeedbackCell {
    #[inline]
    pub unsafe fn new(__t: Handle_2<SharedFunctionInfo>, __t_2: Handle_2<FeedbackCell>) -> Self {
        Self { __base: TupleImplFeedbackCell::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Handle_2<SharedFunctionInfo>, __u_2: Handle_2<FeedbackCell>) -> Self {
        Self { __base: TupleImplFeedbackCell::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleObjectConversionLazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(__t: ObjectConversion, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: TupleImplLazyDeoptOnThrowObjectConversion::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleRegisterRegister {
    #[inline]
    pub unsafe fn new(__t: register_x64::Register, __t_2: register_x64::Register) -> Self {
        Self { __base: TupleImplRegister::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: register_x64::Register, __u_2: register_x64::Register) -> Self {
        Self { __base: TupleImplRegister::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleCheckForNull {
    #[inline]
    pub unsafe fn new(__t: CheckForNull, __t_2: SharedFlag) -> Self {
        Self {
            __base: TupleImplSharedFlagStrongAliasCheckForNull::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleGrowFastElementsMode {
    #[inline]
    pub unsafe fn new(__t: GrowFastElementsMode, __t_2: FeedbackSource) -> Self {
        Self {
            __base: TupleImplFeedbackSourceGrowFastElementsMode::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleJSTypedArrayRef {
    #[inline]
    pub unsafe fn new(__t: JSTypedArrayRef, __t_2: ElementsKind) -> Self {
        Self { __base: TupleImplElementsKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleNativeContextRef {
    #[inline]
    pub unsafe fn new(__t: NativeContextRef, __t_2: ConvertReceiverMode) -> Self {
        Self { __base: TupleImplConvertReceiverMode::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleArgumentsLengthOpKind {
    #[inline]
    pub unsafe fn new(__t: ArgumentsLengthOpKind, __t_2: i32) -> Self {
        Self {
            __base: TupleImplI32ArgumentsLengthOpKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleAtomicWord32PairOpKind {
    #[inline]
    pub unsafe fn new(__t: AtomicWord32PairOpKind, __t_2: i32) -> Self {
        Self {
            __base: TupleImplI32AtomicWord32PairOpKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: ComparisonOpKind, __t_2: RegisterRepresentation) -> Self {
        Self {
            __base: TupleImplRegisterRepresentationComparisonOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleConstantOpKind {
    #[inline]
    pub unsafe fn new(__t: ConstantOpKind, __t_2: ConstantOpStorage) -> Self {
        Self { __base: TupleImplConstantOpStorage::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleUntaggedKind {
    #[inline]
    pub unsafe fn new(
        __t: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self {
            __base: TupleImplInputAssumptionsUntaggedKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleJSPrimitiveKind {
    #[inline]
    pub unsafe fn new(__t: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, __t_2: FeedbackSource) -> Self {
        Self {
            __base: TupleImplFeedbackSourceJSPrimitiveKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleConvertOpKind {
    #[inline]
    pub unsafe fn new(__t: ConvertOpKind, __t_2: ConvertOpKind) -> Self {
        Self { __base: TupleImplConvertOpKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleFloatBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatBinopOpKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: TupleImplFloatRepresentationFloatBinopOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleFloatUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatUnaryOpKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: TupleImplFloatRepresentationFloatUnaryOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleGenericBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericBinopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: TupleImplLazyDeoptOnThrowGenericBinopOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleGenericUnopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericUnopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: TupleImplLazyDeoptOnThrowGenericUnopOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleLoadOpKind {
    #[inline]
    pub unsafe fn new(__t: LoadOpKind, __t_2: Simd128LoadPairDeinterleaveOpKind) -> Self {
        Self {
            __base: TupleImplSimd128LoadPairDeinterleaveOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleNewArrayOpKind {
    #[inline]
    pub unsafe fn new(__t: NewArrayOpKind, __t_2: AllocationType) -> Self {
        Self { __base: TupleImplAllocationType::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleNumericKind {
    #[inline]
    pub unsafe fn new(__t: NumericKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: TupleImplFloatRepresentationNumericKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleObjectIsOpKind {
    #[inline]
    pub unsafe fn new(__t: ObjectIsOpKind, __t_2: ObjectIsOpInputAssumptions) -> Self {
        Self {
            __base: TupleImplInputAssumptionsObjectIsOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleOpEffects {
    #[inline]
    pub unsafe fn new(__t: OpEffects, __t_2: bool) -> Self {
        Self { __base: TupleImplBoolOpEffects::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleOverflowCheckedBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: TupleImplWordRepresentationOverflowCheckedBinopOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleOverflowCheckedUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: TupleImplWordRepresentationOverflowCheckedUnaryOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: ShiftOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: TupleImplWordRepresentationShiftOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleSimd128ExtractLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ExtractLaneOpKind, __t_2: u8) -> Self {
        Self {
            __base: TupleImplU8Simd128ExtractLaneOpKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleSimd128ReplaceLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ReplaceLaneOpKind, __t_2: u8) -> Self {
        Self {
            __base: TupleImplU8Simd128ReplaceLaneOpKind::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleSimd128ShuffleOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ShuffleOpKind, __t_2: array<u8, 16>) -> Self {
        Self { __base: TupleImplU8Array::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleStringToCaseIntlOpKind {
    #[inline]
    pub unsafe fn new(__t: StringToCaseIntlOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: TupleImplLazyDeoptOnThrowStringToCaseIntlOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleUntaggedKind_2 {
    #[inline]
    pub unsafe fn new(
        __t: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self {
            __base: TupleImplInputAssumptionsUntaggedKind_2::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleWordBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: WordBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: TupleImplWordRepresentationWordBinopOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleWordUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: WordUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: TupleImplWordRepresentationWordUnaryOpKind::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleAssertConditionAbortReason {
    #[inline]
    pub unsafe fn new(__t: AssertCondition, __t_2: AbortReason) -> Self {
        Self { __base: TupleImplAbortReason_2::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleInputU32 {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: u32) -> Self {
        Self { __base: TupleImplU32Input::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: u32) -> Self {
        Self { __base: TupleImplU32Input::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleInputSmi {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: TaggedSmi) -> Self {
        Self { __base: TupleImplSmiTagged_2::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: TaggedSmi) -> Self {
        Self { __base: TupleImplSmiTagged_2::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleInputInput {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: Input) -> Self {
        Self { __base: TupleImplInput::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: Input) -> Self {
        Self { __base: TupleImplInput::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleValueTypeTrapId {
    #[inline]
    pub unsafe fn new(__t: ValueType, __t_2: TrapId) -> Self {
        Self { __base: TupleImplTrapIdValueType::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleI32I32 {
    #[inline]
    pub unsafe fn with_value(__u: i32, __u_2: i32) -> Self {
        Self { __base: TupleImplI32I32_2::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32DeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: DeoptimizeReason) -> Self {
        Self { __base: TupleImplDeoptimizeReasonI32_2::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32Label {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: Ptr<label::Label>) -> Self {
        Self { __base: TupleImplLabelI32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32MaybeAssignedFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: MaybeAssignedFlag) -> Self {
        Self { __base: TupleImplMaybeAssignedFlag::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI32StackCheckFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: StackCheckFlag) -> Self {
        Self { __base: TupleImplStackCheckFlagI32::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleFloat64 {
    #[inline]
    pub unsafe fn new(__u: Float64, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: TupleImplDeoptimizeReasonFloat64_2::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl TupleLabelByteArray {
    #[inline]
    pub unsafe fn new(__u: Ptr<label::Label>, __u_2: Handle_2<ByteArray>) -> Self {
        Self { __base: TupleImplByteArray::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleRegisterZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: register_x64::Register, __u_2: ZoneLabelRef) -> Self {
        Self { __base: TupleImplZoneLabelRefUsize::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleXsumResult {
    #[inline]
    pub unsafe fn new_f64(__u: XsumResult, __u_2: f64) -> Self {
        Self { __base: TupleImplF64XsumResult::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_i32(__u: XsumResult, __u_2: i32) -> Self {
        Self { __base: TupleImplF64XsumResult::with_forward_args_xsum_result(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleHeapObjectRef {
    #[inline]
    pub unsafe fn new(__u: HeapObjectRef, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: TupleImplDeoptimizeReasonHeapObjectRef_2::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleInternalizedStringRef {
    #[inline]
    pub unsafe fn new(__u: InternalizedStringRef, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: TupleImplDeoptimizeReasonInternalizedStringRef_2::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple_2<Ptr<node::Node>, Ptr<node::Node>> {
    #[inline]
    pub unsafe fn new_0_ptrrtcvoid(__u: Ptr<Ptr<rt::c_void>>, __u_2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { __base: TupleImplNodeNode_2::with_forward_args_node(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleRegisterNodeType {
    #[inline]
    pub unsafe fn new(__u: Register, __u_2: NodeType) -> Self {
        Self { __base: TupleImplNodeTypeRegister::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleAssertConditionDeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: AssertCondition, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: TupleImplDeoptimizeReasonAssertCondition_2::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: ZoneLabelRef, __u_2: Ptr<HandleNoHeapWritesInterrupt>) -> Self {
        Self {
            __base: TupleImplNodeZoneLabelRef::with_forward_args_zone_label_ref(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[inline]
pub unsafe fn get_mut_bool_0_deoptimize_parameters(__t: Ptr<TupleBoolDeoptimizeParameters>) -> Ptr<bool> {
    __tuple_leaf::<0, bool>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_struct_type_0(__t: Ptr<TupleStructType>) -> Ptr<Ptr<StructType>> {
    __tuple_leaf::<0, Ptr<StructType>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_4(__t: Ptr<TupleI32I32>) -> Ptr<i32> { __tuple_leaf::<0, i32>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_mut_i32_0_label(__t: Ptr<TupleI32Label>) -> Ptr<i32> { __tuple_leaf::<0, i32>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_mut_i32_0_stack_check_flag(__t: Ptr<TupleI32StackCheckFlag>) -> Ptr<i32> {
    __tuple_leaf::<0, i32>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_native_module_0(__t: Ptr<TupleNativeModule>) -> Ptr<shared_ptr<NativeModule>> {
    __tuple_leaf::<0, shared_ptr<NativeModule>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_u32_0(__t: Ptr<TupleU32<Ptr<label::Label>>>) -> Ptr<u32> {
    __tuple_leaf::<0, u32>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_u16_0_label(__t: Ptr<TupleU16Label>) -> Ptr<u16> { __tuple_leaf::<0, u16>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_mut_u16_0_register_representation(__t: Ptr<TupleU16RegisterRepresentation>) -> Ptr<u16> {
    __tuple_leaf::<0, u16>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_shared_flag_0(__t: Ptr<TupleSharedFlag>) -> Ptr<SharedFlag> {
    __tuple_leaf::<0, SharedFlag>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_allocation_type_0(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationType> {
    __tuple_leaf::<0, AllocationType>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_create_arguments_type_0(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<CreateArgumentsType> {
    __tuple_leaf::<0, CreateArgumentsType>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_label_0(__t: Ptr<TupleLabelByteArray>) -> Ptr<Ptr<label::Label>> {
    __tuple_leaf::<0, Ptr<label::Label>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_object_conversion_0(__t: Ptr<TupleObjectConversionLazyDeoptOnThrow>) -> Ptr<ObjectConversion> {
    __tuple_leaf::<0, ObjectConversion>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_xsum_result_0(__t: Ptr<TupleXsumResult>) -> Ptr<XsumResult> {
    __tuple_leaf::<0, XsumResult>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_grow_fast_elements_mode_0(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<GrowFastElementsMode> {
    __tuple_leaf::<0, GrowFastElementsMode>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_arguments_length_op_kind_0(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<ArgumentsLengthOpKind> {
    __tuple_leaf::<0, ArgumentsLengthOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_block_0(__t: Ptr<TupleBlock>) -> Ptr<Ptr<Block>> {
    __tuple_leaf::<0, Ptr<Block>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_comparison_op_kind_0(__t: Ptr<TupleComparisonOpKind>) -> Ptr<ComparisonOpKind> {
    __tuple_leaf::<0, ComparisonOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_constant_op_kind_0(__t: Ptr<TupleConstantOpKind>) -> Ptr<ConstantOpKind> {
    __tuple_leaf::<0, ConstantOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_0(__t: Ptr<TupleUntaggedKind>) -> Ptr<ConvertJSPrimitiveToUntaggedOpUntaggedKind> {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOpUntaggedKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_js_primitive_kind_0(
    __t: Ptr<TupleJSPrimitiveKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_convert_op_kind_0(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> {
    __tuple_leaf::<0, ConvertOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_float_binop_op_kind_0(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatBinopOpKind> {
    __tuple_leaf::<0, FloatBinopOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_float_unary_op_kind_0(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatUnaryOpKind> {
    __tuple_leaf::<0, FloatUnaryOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_generic_binop_op_kind_0(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<GenericBinopOpKind> {
    __tuple_leaf::<0, GenericBinopOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_generic_unop_op_kind_0(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<GenericUnopOpKind> {
    __tuple_leaf::<0, GenericUnopOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_load_op_kind_0(__t: Ptr<TupleLoadOpKind>) -> Ptr<LoadOpKind> {
    __tuple_leaf::<0, LoadOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_new_array_op_kind_0(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<NewArrayOpKind> {
    __tuple_leaf::<0, NewArrayOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_numeric_kind_0(__t: Ptr<TupleNumericKind>) -> Ptr<NumericKind> {
    __tuple_leaf::<0, NumericKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_object_is_op_kind_0(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpKind> {
    __tuple_leaf::<0, ObjectIsOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_binop_op_kind_0(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<OverflowCheckedBinopOpKind> {
    __tuple_leaf::<0, OverflowCheckedBinopOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_unary_op_kind_0(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<OverflowCheckedUnaryOpKind> {
    __tuple_leaf::<0, OverflowCheckedUnaryOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_shift_op_kind_0(__t: Ptr<TupleShiftOpKind>) -> Ptr<ShiftOpKind> {
    __tuple_leaf::<0, ShiftOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_simd128_extract_lane_op_kind_0(
    __t: Ptr<TupleSimd128ExtractLaneOpKind>,
) -> Ptr<Simd128ExtractLaneOpKind> {
    __tuple_leaf::<0, Simd128ExtractLaneOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_simd128_replace_lane_op_kind_0(
    __t: Ptr<TupleSimd128ReplaceLaneOpKind>,
) -> Ptr<Simd128ReplaceLaneOpKind> {
    __tuple_leaf::<0, Simd128ReplaceLaneOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_simd128_shuffle_op_kind_0(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<Simd128ShuffleOpKind> {
    __tuple_leaf::<0, Simd128ShuffleOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_string_to_case_intl_op_kind_0(
    __t: Ptr<TupleStringToCaseIntlOpKind>,
) -> Ptr<StringToCaseIntlOpKind> {
    __tuple_leaf::<0, StringToCaseIntlOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_0_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpUntaggedKind> {
    __tuple_leaf::<0, TruncateJSPrimitiveToUntaggedOpUntaggedKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_word_binop_op_kind_0(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordBinopOpKind> {
    __tuple_leaf::<0, WordBinopOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_word_unary_op_kind_0(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordUnaryOpKind> {
    __tuple_leaf::<0, WordUnaryOpKind>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_value_node_0(__t: Ptr<tuple_3<Ptr<ValueNode>>>) -> Ptr<Ptr<ValueNode>> {
    __tuple_leaf::<0, Ptr<ValueNode>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_standard_character_set_0(__t: Ptr<TupleStandardCharacterSetLabel>) -> Ptr<StandardCharacterSet> {
    __tuple_leaf::<0, i8>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_bool_trap_id_0(__t: Ptr<TupleBoolTrapId>) -> Ptr<bool> {
    __tuple_leaf::<0, bool>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_bool_frame_state_data_0(__t: Ptr<TupleBoolFrameStateData>) -> Ptr<bool> {
    __tuple_leaf::<0, bool>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_ts_call_descriptor_0(__t: Ptr<TupleTSCallDescriptor>) -> Ptr<Ptr<TSCallDescriptor>> {
    __tuple_leaf::<0, Ptr<TSCallDescriptor>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_struct_type_0_struct_type(__t: Ptr<TupleStructType>) -> Ptr<Ptr<StructType>> {
    __tuple_leaf::<0, Ptr<StructType>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_i32_0_deoptimize_reason(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<i32> {
    __tuple_leaf::<0, i32>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_i32_0_maybe_assigned_flag(__t: Ptr<TupleI32MaybeAssignedFlag>) -> Ptr<i32> {
    __tuple_leaf::<0, i32>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_u16_0(__t: Ptr<TupleU16RegisterRepresentation>) -> Ptr<u16> {
    __tuple_leaf::<0, u16>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_shared_flag_0(__t: Ptr<TupleSharedFlag>) -> Ptr<SharedFlag> {
    __tuple_leaf::<0, SharedFlag>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_allocation_type_0(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationType> {
    __tuple_leaf::<0, AllocationType>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_create_arguments_type_0(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<CreateArgumentsType> {
    __tuple_leaf::<0, CreateArgumentsType>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_float64_0(__t: Ptr<TupleFloat64>) -> Ptr<Float64> {
    __tuple_leaf::<0, Float64>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_scope_info_0(__t: Ptr<TupleScopeInfo>) -> Ptr<Handle_2<ScopeInfo>> {
    __tuple_leaf::<0, Handle_2<ScopeInfo>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_shared_function_info_0(
    __t: Ptr<TupleSharedFunctionInfoFeedbackCell>,
) -> Ptr<Handle_2<SharedFunctionInfo>> {
    __tuple_leaf::<0, Handle_2<SharedFunctionInfo>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_object_conversion_0_lazy_deopt_on_throw(
    __t: Ptr<TupleObjectConversionLazyDeoptOnThrow>,
) -> Ptr<ObjectConversion> {
    __tuple_leaf::<0, ObjectConversion>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_register_register_0(__t: Ptr<TupleRegisterRegister>) -> Ptr<register_x64::Register> {
    __tuple_leaf::<0, register_x64::Register>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_check_for_null_0(__t: Ptr<TupleCheckForNull>) -> Ptr<CheckForNull> {
    __tuple_leaf::<0, CheckForNull>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_grow_fast_elements_mode_0(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<GrowFastElementsMode> {
    __tuple_leaf::<0, GrowFastElementsMode>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_heap_object_ref_0(__t: Ptr<TupleHeapObjectRef>) -> Ptr<HeapObjectRef> {
    __tuple_leaf::<0, HeapObjectRef>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_internalized_string_ref_0(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<InternalizedStringRef> {
    __tuple_leaf::<0, InternalizedStringRef>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_js_typed_array_ref_0(__t: Ptr<TupleJSTypedArrayRef>) -> Ptr<JSTypedArrayRef> {
    __tuple_leaf::<0, JSTypedArrayRef>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_native_context_ref_0(__t: Ptr<TupleNativeContextRef>) -> Ptr<NativeContextRef> {
    __tuple_leaf::<0, NativeContextRef>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_arguments_length_op_kind_0(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<ArgumentsLengthOpKind> {
    __tuple_leaf::<0, ArgumentsLengthOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_atomic_word32_pair_op_kind_0(
    __t: Ptr<TupleAtomicWord32PairOpKind>,
) -> Ptr<AtomicWord32PairOpKind> {
    __tuple_leaf::<0, AtomicWord32PairOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_block_0(__t: Ptr<TupleBlock>) -> Ptr<Ptr<Block>> {
    __tuple_leaf::<0, Ptr<Block>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_comparison_op_kind_0(__t: Ptr<TupleComparisonOpKind>) -> Ptr<ComparisonOpKind> {
    __tuple_leaf::<0, ComparisonOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_0(__t: Ptr<TupleUntaggedKind>) -> Ptr<ConvertJSPrimitiveToUntaggedOpUntaggedKind> {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOpUntaggedKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_js_primitive_kind_0(
    __t: Ptr<TupleJSPrimitiveKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_convert_op_kind_0(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> {
    __tuple_leaf::<0, ConvertOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_float_binop_op_kind_0(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatBinopOpKind> {
    __tuple_leaf::<0, FloatBinopOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_float_unary_op_kind_0(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatUnaryOpKind> {
    __tuple_leaf::<0, FloatUnaryOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_generic_binop_op_kind_0(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<GenericBinopOpKind> {
    __tuple_leaf::<0, GenericBinopOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_generic_unop_op_kind_0(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<GenericUnopOpKind> {
    __tuple_leaf::<0, GenericUnopOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_0_simd128_load_pair_deinterleave_op_kind(
    __t: Ptr<TupleLoadOpKind>,
) -> Ptr<LoadOpKind> {
    __tuple_leaf::<0, LoadOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_new_array_op_kind_0(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<NewArrayOpKind> {
    __tuple_leaf::<0, NewArrayOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_numeric_kind_0(__t: Ptr<TupleNumericKind>) -> Ptr<NumericKind> {
    __tuple_leaf::<0, NumericKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_object_is_op_kind_0(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpKind> {
    __tuple_leaf::<0, ObjectIsOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_op_effects_0(__t: Ptr<TupleOpEffects>) -> Ptr<OpEffects> {
    __tuple_leaf::<0, OpEffects>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_binop_op_kind_0(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<OverflowCheckedBinopOpKind> {
    __tuple_leaf::<0, OverflowCheckedBinopOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_unary_op_kind_0(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<OverflowCheckedUnaryOpKind> {
    __tuple_leaf::<0, OverflowCheckedUnaryOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_shift_op_kind_0(__t: Ptr<TupleShiftOpKind>) -> Ptr<ShiftOpKind> {
    __tuple_leaf::<0, ShiftOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_simd128_extract_lane_op_kind_0(
    __t: Ptr<TupleSimd128ExtractLaneOpKind>,
) -> Ptr<Simd128ExtractLaneOpKind> {
    __tuple_leaf::<0, Simd128ExtractLaneOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_simd128_replace_lane_op_kind_0(
    __t: Ptr<TupleSimd128ReplaceLaneOpKind>,
) -> Ptr<Simd128ReplaceLaneOpKind> {
    __tuple_leaf::<0, Simd128ReplaceLaneOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_simd128_shuffle_op_kind_0(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<Simd128ShuffleOpKind> {
    __tuple_leaf::<0, Simd128ShuffleOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_string_to_case_intl_op_kind_0(
    __t: Ptr<TupleStringToCaseIntlOpKind>,
) -> Ptr<StringToCaseIntlOpKind> {
    __tuple_leaf::<0, StringToCaseIntlOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_0_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpUntaggedKind> {
    __tuple_leaf::<0, TruncateJSPrimitiveToUntaggedOpUntaggedKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_word32_v_0(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> {
    __tuple_leaf::<0, V<Word32>>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_word_binop_op_kind_0(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordBinopOpKind> {
    __tuple_leaf::<0, WordBinopOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_word_unary_op_kind_0(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordUnaryOpKind> {
    __tuple_leaf::<0, WordUnaryOpKind>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_register_node_type_0(__t: Ptr<TupleRegisterNodeType>) -> Ptr<Register> {
    __tuple_leaf::<0, Register>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_assert_condition_0_abort_reason(
    __t: Ptr<TupleAssertConditionAbortReason>,
) -> Ptr<AssertCondition> {
    __tuple_leaf::<0, AssertCondition>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_assert_condition_0_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<AssertCondition> {
    __tuple_leaf::<0, AssertCondition>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_input_u32_0(__t: Ptr<TupleInputU32>) -> Ptr<Input> { __tuple_leaf::<0, Input>::get(&__t.__base) }

#[inline]
pub unsafe fn get_copy_input_smi_0(__t: Ptr<TupleInputSmi>) -> Ptr<Input> { __tuple_leaf::<0, Input>::get(&__t.__base) }

#[inline]
pub unsafe fn get_copy_input_input_input_tuple(__t: Ptr<TupleInputInput>) -> Ptr<Input> {
    __tuple_leaf::<0, Input>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_value_type_0_trap_id(__t: Ptr<TupleValueTypeTrapId>) -> Ptr<ValueType> {
    __tuple_leaf::<0, ValueType>::get(&__t.__base)
}

#[inline]
pub unsafe fn get_i32_0(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<i32> { __tuple_leaf::<0, i32>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_float64_0(__t: Ptr<TupleFloat64>) -> Ptr<Float64> { __tuple_leaf::<0, Float64>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_register_0(__t: Ptr<TupleRegisterZoneLabelRef>) -> Ptr<register_x64::Register> {
    __tuple_leaf::<0, register_x64::Register>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_heap_object_ref_0(__t: Ptr<TupleHeapObjectRef>) -> Ptr<HeapObjectRef> {
    __tuple_leaf::<0, HeapObjectRef>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_internalized_string_ref_0(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<InternalizedStringRef> {
    __tuple_leaf::<0, InternalizedStringRef>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_word32_0(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> {
    __tuple_leaf::<0, V<Word32>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_assert_condition_0_abort_reason(__t: Ptr<TupleAssertConditionAbortReason>) -> Ptr<AssertCondition> {
    __tuple_leaf::<0, AssertCondition>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_assert_condition_0_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<AssertCondition> {
    __tuple_leaf::<0, AssertCondition>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_zone_label_ref_0(__t: Ptr<TupleZoneLabelRef>) -> Ptr<ZoneLabelRef> {
    __tuple_leaf::<0, ZoneLabelRef>::get_mut(&__t.__base)
}
