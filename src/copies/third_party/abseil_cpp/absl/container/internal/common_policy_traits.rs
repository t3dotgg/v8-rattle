// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h

use crate::lib::__memory::allocator::{
    allocator_1d69, allocator_4abe, allocator_5983, allocator_bcf2, allocator_pair_const_NodeBase_ptr_NodeInfo,
    allocator_pair_const_i32_GapMoveTargets, allocator_pair_const_string_HeapEntry_ptr,
    allocator_pair_const_u32_RegallocLoopInfo, allocator_pair_const_u32_SmallVector_u8_8,
};
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    pair, pair_BasicBlock_ptr_MaybeSnapshot, pair_NodeBase_ptr_Snapshot, pair_const_BlockIndex_035c,
    pair_const_OpIndex_ZoneVector_OpIndex, pair_const_i32_9ae8,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::small_vector::{SmallVector_Tagged_HeapObject_1, SmallVector_u8_8, base_kInlineSize_ff5f3};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, OffsetListTraits};
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey_ValueNode_ptr_NoKeyData, SnapshotTable_Snapshot, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_Register_1_GapMoveTargets;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertInt32, AssertPeeled,
    AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation, BigIntCompare, BigIntNegate,
    BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue,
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
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, EnsureWritableFastElements, ExtendPropertiesBackingStore,
    FastCreateClosure, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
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
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NodeBase,
    NumberToString, ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop,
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
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocator_1b93, ZoneAllocator_3672, ZoneAllocator_6e76, ZoneAllocator_7189, ZoneAllocator_f68d,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32, ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ZoneAllocator_pair_const_OpIndex_BlockIndex, internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
use crate::src::zone::zone_containers::ZoneVector_pair_Phi_ptr_Key;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot, FlatHashMapPolicy_BlockIndex_6995,
    FlatHashMapPolicy_NodeBase_ptr_Snapshot, FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex, FlatHashMapPolicy_i32_2a0c,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::{
    common_policy_traits, common_policy_traits_03ea, common_policy_traits_1ae7, common_policy_traits_1ae7_Rank2,
    common_policy_traits_313e, common_policy_traits_322b, common_policy_traits_322b_Rank2, common_policy_traits_3486,
    common_policy_traits_488b, common_policy_traits_5079, common_policy_traits_5b46, common_policy_traits_5b46_Rank2,
    common_policy_traits_7196, common_policy_traits_85b7, common_policy_traits_85b7_Rank2, common_policy_traits_8aae,
    common_policy_traits_9679, common_policy_traits_9ac8, common_policy_traits_Rank2, common_policy_traits_afba,
    common_policy_traits_afba_Rank2, common_policy_traits_c855, common_policy_traits_cfd5,
    common_policy_traits_cfd5_Rank2, common_policy_traits_e33d, common_policy_traits_e33d_Rank2,
    common_policy_traits_fbd0,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_policy, map_slot_type, map_slot_type_BasicBlock_ptr_MaybeSnapshot, map_slot_type_BlockIndex_f6c8,
    map_slot_type_NodeBase_ptr_Snapshot, map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_i32_ec83,
};

impl common_policy_traits_c855 {
    /// PRECONDITION: `slot` is UNINITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_e5c1(
        alloc_: *mut ZoneAllocator_6e76,
        slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *const AllocateOp>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*const AllocateOp, *const AllocateOp>::construct_1643(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_488b {
    #[inline]
    pub unsafe fn construct_95db(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        slot: *mut map_slot_type<*const AllocateOp, u32>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *const AllocateOp>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*const AllocateOp, u32>::construct_1ee0(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_7196 {
    #[inline]
    pub unsafe fn construct_f76d(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const *const NodeBase>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*const NodeBase, MaglevGraphLabeller_NodeInfo>::construct_22ed(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits<FlatHashMapPolicy_i32_2a0c> {
    #[inline]
    pub unsafe fn construct_25f4(
        alloc_: *mut ZoneAllocator<pair_const_i32_9ae8>,
        slot: *mut map_slot_type_i32_ec83,
        args: *mut i32,
        args_4: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) {
        FlatHashMapPolicy_i32_2a0c::construct_7ad8(alloc_, slot, args, args_4);
    }

    /// Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    /// allocator inside `old_slot` to `new_slot` can be transferred.
    ///
    /// OPTIONAL: defaults to:
    ///
    ///     clone(new_slot, std::move(*old_slot));
    ///     destroy(old_slot);
    ///
    /// PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    /// POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    ///                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_9faf(
        alloc_: *mut ZoneAllocator<pair_const_i32_9ae8>,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
    ) {
        Self::transfer_impl_3d17(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy_i32_2a0c> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Use auto -> decltype as an enabler.
    /// P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    /// node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_3d17(
        alloc_: *mut ZoneAllocator<pair_const_i32_9ae8>,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy_i32_2a0c>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_i32_2a0c::transfer_79c4(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn construct_6896(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const i32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::construct_f69f(
            alloc_, slot, args, args_4, args_5,
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is UNINITIALIZED
    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_a99e(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::destroy_2a37(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_4c95(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) {
        Self::transfer_impl_4581(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_afba_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_4581(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        p4: common_policy_traits_afba_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::transfer_97c8(
            alloc_, new_slot, old_slot,
        )
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn construct_1199(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type<string, *mut HeapEntry>,
        args: *const *const i8,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy::<string, *mut HeapEntry>::construct_a91d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn destroy_2b41(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type<string, *mut HeapEntry>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<string, *mut HeapEntry>::destroy_3ea2(alloc_, slot)
    }
}

impl common_policy_traits_1ae7 {
    #[inline]
    pub unsafe fn construct_50c5(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        args: *mut u32,
        args_4: *mut *mut Zone,
    ) {
        FlatHashMapPolicy::<u32, RegallocBlockInfo_RegallocLoopInfo>::construct_b25b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_4753(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
    ) {
        Self::transfer_impl_6c4e(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_1ae7_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_6c4e(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        p4: common_policy_traits_1ae7_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<u32, RegallocBlockInfo_RegallocLoopInfo>::transfer_f263(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn construct_139c(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        args: *const *mut MutablePage,
        args_4: *mut unique_ptr_TypedSlots,
    ) {
        FlatHashMapPolicy::<*mut MutablePage, unique_ptr_TypedSlots>::construct_cf91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn destroy_5c2c(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut MutablePage, unique_ptr_TypedSlots>::destroy_27f7(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_c081(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        old_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
    ) {
        Self::transfer_impl_1e80(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_322b_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_1e80(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        old_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        p4: common_policy_traits_322b_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut MutablePage, unique_ptr_TypedSlots>::transfer_506f(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn construct_45ab(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const Tagged_HeapObject>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::construct_c747(
            alloc_, slot, args, args_4, args_5,
        );
    }

    #[inline]
    pub unsafe fn destroy_9afc(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::destroy_20ff(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_b161(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        old_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) {
        Self::transfer_impl_928a(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_cfd5_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_928a(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        old_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        p4: common_policy_traits_cfd5_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::transfer_53b0(
            alloc_, new_slot, old_slot,
        )
    }
}

impl common_policy_traits_5b46 {
    #[inline]
    pub unsafe fn construct_8b18(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        args: *mut *mut Block,
        args_4: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        FlatHashMapPolicy::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::construct_4fd6(
            alloc_, slot, args, args_4,
        );
    }

    #[inline]
    pub unsafe fn transfer_dae7(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        old_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    ) {
        Self::transfer_impl_8104(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_5b46_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_8104(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        old_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        p4: common_policy_traits_5b46_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::transfer_723f(
            alloc_, new_slot, old_slot,
        )
    }
}

impl common_policy_traits<FlatHashMapPolicy_BlockIndex_6995> {
    #[inline]
    pub unsafe fn construct_bd08(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        slot: *mut map_slot_type_BlockIndex_f6c8,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut BlockIndex>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy_BlockIndex_6995::construct_cdc9(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn destroy_f271(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_BlockIndex_6995::destroy_bf9c(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_38b6(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
    ) {
        Self::transfer_impl_45cc(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy_BlockIndex_6995> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_45cc(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy_BlockIndex_6995>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_BlockIndex_6995::transfer_4f4a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits<FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex> {
    #[inline]
    pub unsafe fn construct_d9dc(
        alloc_: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        args: *const OpIndex,
        args_4: *mut *mut Zone,
    ) {
        FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex::construct_9d75(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_a279(
        alloc_: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) {
        Self::transfer_impl_9250(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_Rank2::<FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_9250(
        alloc_: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        p4: common_policy_traits_Rank2<FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex::transfer_0097(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_85b7 {
    #[inline]
    pub unsafe fn construct_ea95(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        slot: *mut map_slot_type<OpIndex, BaseData>,
        args: *mut OpIndex,
        args_4: *mut BaseData,
    ) {
        FlatHashMapPolicy::<OpIndex, BaseData>::construct_92f5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_9c2c(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type<OpIndex, BaseData>,
        old_slot: *mut map_slot_type<OpIndex, BaseData>,
    ) {
        Self::transfer_impl_1c96(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_85b7_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn transfer_impl_1c96(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type<OpIndex, BaseData>,
        old_slot: *mut map_slot_type<OpIndex, BaseData>,
        p4: common_policy_traits_85b7_Rank2,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<OpIndex, BaseData>::transfer_64bb(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn construct_29c9(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type<OpIndex, BlockIndex>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const OpIndex>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<OpIndex, BlockIndex>::construct_19e3_ZoneAllocator_pair_const_OpIndex_BlockIndex_ptr(
            alloc_, slot, args, args_4, args_5,
        );
    }

    #[inline]
    pub unsafe fn construct_7480(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type<OpIndex, BlockIndex>,
        args: *const OpIndex,
        args_4: *mut BlockIndex,
    ) {
        FlatHashMapPolicy::<OpIndex, BlockIndex>::construct_a960(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_8aae {
    #[inline]
    pub unsafe fn construct_611c(
        alloc_: *mut ZoneAllocator_7189,
        slot: *mut map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
        args: *mut *mut BasicBlock,
        args_4: *mut *mut rt::c_void,
    ) {
        FlatHashMapPolicy::<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>::construct_0b6b(
            alloc_, slot, args, args_4,
        );
    }
}

impl common_policy_traits<FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot> {
    #[inline]
    pub unsafe fn construct_0a68(
        alloc_: *mut ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
        slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut BasicBlock>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot::construct_c577(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_9679 {
    #[inline]
    pub unsafe fn construct_0ca5(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut InlinedAllocation>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*mut InlinedAllocation, CandidateStatus>::construct_5819(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits<FlatHashMapPolicy_NodeBase_ptr_Snapshot> {
    #[inline]
    pub unsafe fn construct_797b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Abort,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c21(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_960f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocateElementsArray,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b472(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ffb4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocationBlock,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0b7c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3023(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4f13(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aff8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1664(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1153(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_800c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_71f0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertPeeled,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3c39(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1124(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5f43(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f33f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84b8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_66b7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1682(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b14(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_25f0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_640a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntBinaryOperation,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5528(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0088(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntCompare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8f60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d45e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntNegate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8f8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70b5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0a26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f05(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0793(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7808(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fbac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a6a9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7b70(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_76e9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_01d8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d16(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32BitwiseAndNonZero,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_beb1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0434(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2788(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b1a7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e436(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bf4a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfIntPtrToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d846(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_839e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfJSReceiver,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c103(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_11bb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfReferenceEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2955(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8863(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfRootConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2a65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6cc8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_68fe(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2427(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea43(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_10d1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfTypedArrayBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1c4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUint32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2c1c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d824(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndefinedOrNull,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bda5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b2f1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndetectable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_eaf9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5fa2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringFromCharCode,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_679d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d092(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d277(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8b1e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Call,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b089(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f35(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallBuiltin,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f258(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d8a2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallForwardVarargs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b9c0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c213(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownApiFunction,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9c91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b4b4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownBuiltin,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_88de(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3918(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownJSFunction,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7105(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6606(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallRuntime,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0b87(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_31b0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallSelf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a760(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_badb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithArrayLike,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1198(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf6b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithSpread,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7f8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_762c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeFloat64ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f8a5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a1d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9d33(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_35f6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3d66(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4063(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeIntPtrToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d6dc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cf08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f23(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b6c9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e55(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckCacheIndicesNotCleared,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c6a7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_53d3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckConstructResult,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_29e5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8704(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDerivedConstructResult,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7d8d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4dc4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDetectableCallable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bb44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b2a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDynamicValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1977(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0121(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1a52(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bf5f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64SameValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bde3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89c1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHeapObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b0df(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c4f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9a23(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4135(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a2a1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0571(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHomomorphicMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3907(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4420(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInstanceType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3923(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c83(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32Condition,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9530(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b9ab(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2dcd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckIntPtrIsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c102(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5e0f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSDataViewBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a922(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fa0c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSReceiverOrNullOrUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e038(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_764b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaglevType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4dac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f08(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaps,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b2f7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a17(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithAlreadyLoadedMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d43b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3721(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigration,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9db5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8956(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigrationAndDeopt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d664(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_46cb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e35(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2d4c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0a41(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b1c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a1f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4fb3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4244(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc74(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3931(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2d19(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrOddball,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a19(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8dd8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrStringWrapper,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7455(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a932(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSymbol,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b780(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_640e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9c8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_696e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayValid,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3eab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_95f6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckUint32IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a37(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fcd5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e05(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_352a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1713(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7edb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e9b3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7f0e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fc54(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ef7b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a430(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ff3c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b41e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19e6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d076(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15ab(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bd0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5749(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_35e9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c636(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ead9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInt32ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1151(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a31(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b710(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4728(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d8d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_987b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInternalizedString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_874f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_acba(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d2a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8fdc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_028a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a44f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e96(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e2c0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dd93(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9781(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1384(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5cd9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedObjectToIndex,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bdd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fe22(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiDecrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9592(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3aa3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiIncrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6b69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_00ae(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_74ae(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_248e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c322(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9caf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aba3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c762(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_74df(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_437e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagIntPtr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c4e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b634(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_440b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_63e2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiUntag,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea6a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_45c8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedUint32ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fd77(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1703(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckpointedJump,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2b98(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5d51(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConsStringMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1647(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_09d2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstantGapMove,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_311d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e72(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Construct,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4599(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e4ea(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructForwardVarargs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4c22(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3cb6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructWithSpread,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a1a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f550(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertHoleToUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cf91_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ptr(
            alloc_, slot, args, args_4,
        );
    }

    #[inline]
    pub unsafe fn construct_77a9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertReceiver,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bad7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_492b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateArrayLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1b1a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e474(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateClosure,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_319b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da64(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFastArrayElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_19af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a9b6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFunctionContext,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bbc7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7519(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateObjectLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5490(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb1b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateRegExpLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_408a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_69ee(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowArrayLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_10b1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c45(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowObjectLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_20ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5264(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Dead,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bac5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3672(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeadValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c26c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b991(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DebugBreak,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_547f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_acdc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineKeyedOwnGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c4f1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_831a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineNamedOwnGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a823(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df96(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeleteProperty,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c345(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b77f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Deopt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f002(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1cd8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut EnsureWritableFastElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_55b6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8cae(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ExtendPropertiesBackingStore,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e9c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_95d5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FastCreateClosure,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aec7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5294(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Abs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84d5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0191(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Add,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8d32(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_24d3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f19(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d5c7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3911(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9f3a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64CountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2c1e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a292(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Divide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_288d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_017e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Exponentiate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac07(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_49d9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Binary,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_952c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_721c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Unary,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23ef(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d67(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Max,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e1b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b37(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Min,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cd9c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7904(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Modulus,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_47fc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c95a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Multiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f00a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9265(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Negate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3af9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0605(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Round,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cc4d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_63fa(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64RoundToFloat32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a00(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2608(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SameValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1853(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2e11(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SpeculateSafeAdd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7107(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Sqrt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c476(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_96d4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Subtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_65f3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ad54(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3f56(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ba57(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToSilencedFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c108(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_46ce(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1302(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47ec(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToTagged,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_14db(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9ee4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a300(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a8d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInNext,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b125(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_825a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInPrepare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5b17(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60a8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FulfillPromise,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfa5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9b92(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FunctionEntryStackCheck,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a29e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_412e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GapMove,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c135(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_659e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorRestoreRegister,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_83b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3226(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorStore,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4d7c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_69c8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericAdd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6df1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1aaf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseAnd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e755(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_58eb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_340b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9935(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseOr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_717d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_688b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseXor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0030(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2bc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDecrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a88(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f660(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDivide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dcc5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3166(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cad0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88ba(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericExponentiate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e992(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_80ed(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThan,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_30fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8d8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThanOrEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4db6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_203d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericIncrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b857(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1c10(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThan,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a39(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_adad(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThanOrEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_036a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e13(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericModulus,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_151e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericMultiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d86(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df99(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericNegate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b90a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a7a9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftLeft,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac3b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ae55(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRight,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1450(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a546(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRightLogical,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_04da(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98df(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericStrictEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d12(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_476b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericSubtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2eaa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f791(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetContinuationPreservedEmbedderData,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f967(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_473d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetIterator,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4025(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f55f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetKeyedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2b4c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf82(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetSecondReturnedValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0076(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a83e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetTemplateObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b3bf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9388(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HandleNoHeapWritesInterrupt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_178d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fecb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HasInPrototypeChain,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f44c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e944(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HeapConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5898(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3bd3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3f25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1937(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64IsUndefinedOrHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e3bf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fcc0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64ToTagged,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ec7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8db8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Identity,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cb2f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94b5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut InitialValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6c8a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5e58(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AbsWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0307(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c854(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Add,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_94e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_87c3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AddWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9e8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_05c7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseAnd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0371(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ef0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_138f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da07(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseOr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5fb2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_50ab(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseXor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5dd8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7908(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_771d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8918(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a687(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_103e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32CountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ed2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4f63(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Decrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1460(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c0c3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DecrementWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cef7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60b7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Divide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ead7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_39bd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DivideWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1165(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7720(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Increment,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_313c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70b6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32IncrementWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea49(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a237(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ModulusWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c211(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f3cb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Multiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d905(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bcc6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyOverflownBits,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bacf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0d20(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_525f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4b29(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32NegateWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_532f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_de21(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftLeft,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_be92(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bdc8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRight,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_82e5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_81cc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRightLogical,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c1d5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f1f3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Subtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3cc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93d2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32SubtractWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2a82(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_476e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_54af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_34d6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1fe9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1a03(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ebd0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b65(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d9c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2f7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_70e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_18da(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0bd6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f4d6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ecb8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6516(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Jump,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3245(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_41f7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut JumpLoop,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9a5d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c27(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_21e8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_050e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlotNoCells,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_928e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d3c7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewByteLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0df8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e1a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewDataPointer,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_381d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2166(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDictionaryField,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6c25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3be(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6162(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_03b4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleDataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0292(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_22c7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f255(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dff9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadEnumCacheLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f705(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88ed(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3857(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c93c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_767c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_78da(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a163(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dce1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadGlobal,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e8b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_547c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadHoleyFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b343(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3ee3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_021a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2e6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f08c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_af4e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedFromSuperGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6b60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0646(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a3e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_86ef(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bbc6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_36f2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c024(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e51f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedField,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8510(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_53a3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedFieldByFieldIndex,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d86a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b42f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTypedArrayLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_353c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3405(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUint32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_433f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f171(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_31bb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4d4f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0898(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d3b5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LogicalNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a19a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bc44(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MajorGCForCompilerTesting,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ae6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e2ab(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGet,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5131(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0ae5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGetInt32Key,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1d01(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d356(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MaybeGrowFastElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e88c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2ec0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MigrateMapIfNeeded,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9667(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NewConsString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7a8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d5d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NumberToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8603(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4b96(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ObjectIsArray,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_54b6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ed2c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ProcessWasmArgument,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bb3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f403(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForLoop,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e6d9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_861b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForReturn,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a62(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a14c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RegisterInput,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4253(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_572a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RestLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_47f1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_911b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Retain,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0fd3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e40(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Return,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fbb8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a11(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReturnedValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c62b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_06df(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RootConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfa7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5280(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetContinuationPreservedEmbedderData,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a6f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_02b8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetKeyedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1673(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93bb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetNamedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3b9f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df75(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPendingMessage,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8229(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d6b8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPrototypeHas,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b67a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9bc8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_98ba(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1759(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_66eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0c11(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreContextSlotWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8443(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c200(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4fa3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e7e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleDataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_163c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e72c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aa25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89a4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b748(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5cbc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_90d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2815(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89d5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7708(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c750(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedHoleyDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9e58(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d35f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cc2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a33(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64ContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fadd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a493(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreGlobal,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c4ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a600(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInArrayLiteralGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_98f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b32f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a9cf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6644(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32ContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f625(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4151(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b3e8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0563(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4614(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c28a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2e8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_359b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c80(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreSmiContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9b02(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1976(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldNoWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f846(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f278(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8054(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e86a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_15c0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_20c5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringAt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_26d6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_42a4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringConcat,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d539(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_875b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aff3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c4b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringIndexOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ed7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fe6d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a126(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c3c8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLocaleCompareIntl,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8dd4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_82ac(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSlice,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a530(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a7b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSubstring,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4099(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e14a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Switch,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3c83(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c331(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedCountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e9f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_42b2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9743(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_500b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedIndexConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5294(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b9f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedNotEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4727(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b45d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestInstanceOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a849(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2efa(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestTypeOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_02cc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1aaa(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestUndetectable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0205(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_37b7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Throw,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9de6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e36(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotCallable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7dc6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7063(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotSuperConstructor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e797(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_06b3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dc89(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_26a3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5726(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d389(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b621(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c31(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2944(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4099(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBooleanLogicalNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a9a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_627d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToName,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a222(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c47c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToNumberOrNumeric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d6d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9171(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_422c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7568(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8be6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_57a1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionAndStoreArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f36d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f7eb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKind,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f4a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_194f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKindOrCheckMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7955(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6839(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Trap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d1e8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_93d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f194(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c0b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_766f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64AsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e8d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_00ba(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ee42(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aae5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ab47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5b99(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bc5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf7f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUint32ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_60c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8bb2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0820(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ef83(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b769(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2528(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TrustedConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac02(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c64(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TurbofanStaticAssert,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1ecc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_601a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7a1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_223f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a2cd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f27(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dc94(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_146b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_03aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ace3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d5c5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4768(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_da36(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8574(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6822(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98a2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeInt32ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f59(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d56c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_94d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bd1e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_19e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b09b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d069(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15b1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_71ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_637a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fda4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3218(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_608b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1e2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagIntPtr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f232(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_eede(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c3e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1834(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiUntag,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_722f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7f50(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnwrapStringWrapper,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2870(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74b9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UpdateJSArrayLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_45ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_705a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut VirtualObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e6a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b778(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut WeakMapPrototypeGet,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6037(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_313e {
    #[inline]
    pub unsafe fn construct_e0a5(
        alloc_: *mut ZoneAllocator_f68d,
        slot: *mut map_slot_type<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut Phi>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>::construct_3caf(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits_3486 {
    #[inline]
    pub unsafe fn construct_4dd1(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut Phi>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        FlatHashMapPolicy::<*mut ValueNode, *mut ValueNode>::construct_4e8c(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits<FlatHashSetPolicy<*mut ValueNode>> {
    #[inline]
    pub unsafe fn construct_610b(
        alloc_: *mut ZoneAllocator<*mut ValueNode>,
        slot: *mut *mut ValueNode,
        args: *mut Phi,
    ) {
        FlatHashSetPolicy::<*mut ValueNode>::construct_08da(alloc_, slot, args);
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn construct_f71a(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        args: *mut map_slot_type<u32, SmallVector_u8_8>,
    ) {
        map_slot_policy::<u32, SmallVector_u8_8>::construct_e12d(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_109f(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const u32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<u32, SmallVector_u8_8>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_d1fff::<{ base_kInlineSize_ff5f3 }>(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_efd3(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut u32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<u32, SmallVector_u8_8>::construct_decf(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn destroy_af13(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type<u32, SmallVector_u8_8>,
    ) -> integral_constant<bool> {
        map_slot_policy::<u32, SmallVector_u8_8>::container_internal_destroy_T_T_511_e8fbb(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_834a(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        new_slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        old_slot: *mut map_slot_type<u32, SmallVector_u8_8>,
    ) {
        Self::transfer_impl_ffcf(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_e33d_Rank2 { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// PRECONDITION: `slot` is INITIALIZED
    /// POSTCONDITION: `slot` is INITIALIZED
    /// Note: we use remove_const_t so that the two overloads have different args
    /// in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element_5a2f(slot: *mut map_slot_type<u32, SmallVector_u8_8>) -> *mut pair<u32, SmallVector_u8_8> {
        map_slot_policy::<u32, SmallVector_u8_8>::container_internal_element_map_slot_type_u32_SmallVector_u8_8_ptr_94531(slot)
    }

    #[inline]
    pub unsafe fn element_a8e9(
        slot: *const map_slot_type<u32, SmallVector_u8_8>,
    ) -> *const pair<u32, SmallVector_u8_8> {
        map_slot_policy::<u32, SmallVector_u8_8>::container_internal_element_map_slot_type_u32_SmallVector_u8_8_ptr_ba5f7(slot)
    }

    #[inline]
    pub unsafe fn transfer_impl_ffcf(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        new_slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        old_slot: *mut map_slot_type<u32, SmallVector_u8_8>,
        p4: common_policy_traits_e33d_Rank2,
    ) -> integral_constant<bool> {
        map_slot_policy::<u32, SmallVector_u8_8>::container_internal_transfer_T_T_T_521_df107::<
            { base_kInlineSize_ff5f3 },
        >(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn destroy_42b2(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Isolate, vector_PooledVirtualMemory>::destroy_2bd9(alloc_, slot)
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn destroy_b91e(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) -> integral_constant<bool> {
        FlatHashMapPolicy::<*mut Isolate, vector_PooledPage>::destroy_4796(alloc_, slot)
    }
}
