// Copyright 2018 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use std::marker::PhantomData;
use crate::lib::functional::equal_to;
use crate::lib::memory::{AllocatorU32, allocator_traits, default_delete, unique_ptr};
use crate::lib::new::launder;
use crate::lib::optional::OptionalVariable;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairBasicBlock, PairRawHashSetIteratorBool_2, PairRawHashSetIteratorBool_7, pair};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyOpIndex;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::InsertSlot;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::HashBasePage;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{
    DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode, VirtualObject,
};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::objects::{KeyEqualSafe, ObjectHasher};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionCppGCManagedBase;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement, HashElement, HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp,
    HashKeyAllocationBlock, HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare, HashKeyBigIntNegate,
    HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
    HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64ToBooleanTrue,
    HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32Compare,
    HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfJSReceiver,
    HashKeyBranchIfReferenceEqual, HashKeyBranchIfRootConstant, HashKeyBranchIfSmi, HashKeyBranchIfToBooleanTrue,
    HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfUint32Compare, HashKeyBranchIfUndefinedOrNull,
    HashKeyBranchIfUndetectable, HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt,
    HashKeyCall, HashKeyCallBuiltin, HashKeyCallForwardVarargs, HashKeyCallKnownApiFunction, HashKeyCallKnownBuiltin,
    HashKeyCallKnownJSFunction, HashKeyCallRuntime, HashKeyCallSelf, HashKeyCallWithArrayLike, HashKeyCallWithSpread,
    HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToHoleyFloat64,
    HashKeyChangeIntPtrToFloat64, HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToHoleyFloat64,
    HashKeyCheckCacheIndicesNotCleared, HashKeyCheckConstructResult, HashKeyCheckDerivedConstructResult,
    HashKeyCheckDetectableCallable, HashKeyCheckDynamicValue, HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64SameValue,
    HashKeyCheckHeapObject, HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64NotHoleOrUndefined,
    HashKeyCheckHomomorphicMap, HashKeyCheckInstanceType, HashKeyCheckInt32Condition, HashKeyCheckInt32IsSmi,
    HashKeyCheckIntPtrIsSmi, HashKeyCheckJSDataViewBounds, HashKeyCheckJSReceiverOrNullOrUndefined,
    HashKeyCheckMaglevType, HashKeyCheckMaps, HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithMigration,
    HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckNotHole, HashKeyCheckNotUndefined, HashKeyCheckNumber,
    HashKeyCheckSmi, HashKeyCheckString, HashKeyCheckStringOrOddball, HashKeyCheckStringOrStringWrapper,
    HashKeyCheckSymbol, HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayValid, HashKeyCheckUint32IsSmi,
    HashKeyCheckValue, HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsString, HashKeyCheckedFloat64ToInt32,
    HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToUint32, HashKeyCheckedHoleyFloat64ToFloat64,
    HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToUint32,
    HashKeyCheckedInt32ToUint32, HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToUint32,
    HashKeyCheckedInternalizedString, HashKeyCheckedNumberOrOddballToFloat64,
    HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToUint8Clamped,
    HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToInt32, HashKeyCheckedObjectToIndex,
    HashKeyCheckedSmiDecrement, HashKeyCheckedSmiIncrement, HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiTagFloat64,
    HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagIntPtr,
    HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiUntag, HashKeyCheckedUint32ToInt32, HashKeyCheckpointedJump,
    HashKeyConsStringMap, HashKeyConstantGapMove, HashKeyConstruct, HashKeyConstructForwardVarargs,
    HashKeyConstructWithSpread, HashKeyConvertHoleToUndefined, HashKeyConvertReceiver, HashKeyCppGCManagedBase,
    HashKeyCppHeapExternalObject, HashKeyCreateArrayLiteral, HashKeyCreateClosure, HashKeyCreateFastArrayElements,
    HashKeyCreateFunctionContext, HashKeyCreateObjectLiteral, HashKeyCreateRegExpLiteral,
    HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowObjectLiteral, HashKeyDead, HashKeyDeadValue,
    HashKeyDebugBreak, HashKeyDefineKeyedOwnGeneric, HashKeyDefineNamedOwnGeneric, HashKeyDeleteProperty, HashKeyDeopt,
    HashKeyDeoptFrame, HashKeyEnsureWritableFastElements, HashKeyExtendPropertiesBackingStore, HashKeyExternalString,
    HashKeyFastCreateClosure, HashKeyFloat64Abs, HashKeyFloat64Add, HashKeyFloat64Compare, HashKeyFloat64Constant,
    HashKeyFloat64CountLeadingZeros, HashKeyFloat64Divide, HashKeyFloat64Exponentiate, HashKeyFloat64Ieee754Binary,
    HashKeyFloat64Ieee754Unary, HashKeyFloat64Max, HashKeyFloat64Min, HashKeyFloat64Modulus, HashKeyFloat64Multiply,
    HashKeyFloat64Negate, HashKeyFloat64Round, HashKeyFloat64RoundToFloat32, HashKeyFloat64SameValue,
    HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64Sqrt, HashKeyFloat64Subtract, HashKeyFloat64ToBoolean,
    HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToString, HashKeyFloat64ToTagged, HashKeyFloat64ToUint8Clamped,
    HashKeyForInNext, HashKeyForInPrepare, HashKeyFulfillPromise, HashKeyFunctionEntryStackCheck, HashKeyGapMove,
    HashKeyGeneratorRestoreRegister, HashKeyGeneratorStore, HashKeyGenericAdd, HashKeyGenericBitwiseAnd,
    HashKeyGenericBitwiseNot, HashKeyGenericBitwiseOr, HashKeyGenericBitwiseXor, HashKeyGenericDecrement,
    HashKeyGenericDivide, HashKeyGenericEqual, HashKeyGenericExponentiate, HashKeyGenericGreaterThan,
    HashKeyGenericGreaterThanOrEqual, HashKeyGenericIncrement, HashKeyGenericLessThan, HashKeyGenericLessThanOrEqual,
    HashKeyGenericModulus, HashKeyGenericMultiply, HashKeyGenericNegate, HashKeyGenericShiftLeft,
    HashKeyGenericShiftRight, HashKeyGenericShiftRightLogical, HashKeyGenericStrictEqual, HashKeyGenericSubtract,
    HashKeyGetContinuationPreservedEmbedderData, HashKeyGetIterator, HashKeyGetKeyedGeneric,
    HashKeyGetSecondReturnedValue, HashKeyGetTemplateObject, HashKeyHandleNoHeapWritesInterrupt,
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHoleyFloat64Constant,
    HashKeyHoleyFloat64IsUndefinedOrHole, HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity,
    HashKeyInitialValue, HashKeyInlinedAllocation, HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add,
    HashKeyInt32AddWithOverflow, HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr,
    HashKeyInt32BitwiseXor, HashKeyInt32Compare, HashKeyInt32Constant, HashKeyInt32CountLeadingZeros,
    HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow, HashKeyInt32Divide, HashKeyInt32DivideWithOverflow,
    HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow, HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply,
    HashKeyInt32MultiplyOverflownBits, HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow,
    HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight, HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract,
    HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean, HashKeyInt32ToNumber, HashKeyInt32ToString,
    HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant, HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate,
    HashKeyJSObject, HashKeyJump, HashKeyJumpLoop, HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells,
    HashKeyLoadDataViewByteLength, HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField,
    HashKeyLoadDoubleConstantTypedArrayElement, HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement,
    HashKeyLoadEnumCacheLength, HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64,
    HashKeyLoadGlobal, HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhiPair, HashKeyPhi_2,
    HashKeyProcessWasmArgument, HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn,
    HashKeyRegisterInput, HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
    HashKeySetContinuationPreservedEmbedderData, HashKeySetKeyedGeneric, HashKeySetNamedGeneric,
    HashKeySetPendingMessage, HashKeySetPrototypeHas, HashKeySmiConstant, HashKeySmiToString,
    HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreDoubleConstantTypedArrayElement,
    HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleTypedArrayElement,
    HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier,
    HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedHoleyDoubleArrayElement,
    HashKeyStoreFloat64, HashKeyStoreFloat64ContextCell, HashKeyStoreGlobal, HashKeyStoreInArrayLiteralGeneric,
    HashKeyStoreInt32, HashKeyStoreInt32ContextCell, HashKeyStoreInt32DataViewElement,
    HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntTypedArrayElement, HashKeyStoreMap,
    HashKeyStoreSmiContextCell, HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier,
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStringAt, HashKeyStringConcat, HashKeyStringEqual,
    HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
    HashKeyStringSubstring, HashKeyStringTagged, HashKeyStringV, HashKeySwitch, HashKeyTaggedCountLeadingZeros,
    HashKeyTaggedEqual, HashKeyTaggedIndexConstant, HashKeyTaggedNotEqual, HashKeyTestInstanceOf, HashKeyTestTypeOf,
    HashKeyTestUndetectable, HashKeyThrow, HashKeyThrowIfNotCallable, HashKeyThrowIfNotSuperConstructor,
    HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
    HashKeyThrowSuperNotCalledIfTdzHole, HashKeyToBoolean, HashKeyToBooleanLogicalNot, HashKeyToName,
    HashKeyToNumberOrNumeric, HashKeyToObject, HashKeyToString, HashKeyTransitionAndStoreArrayElement,
    HashKeyTransitionElementsKind, HashKeyTransitionElementsKindOrCheckMap, HashKeyTrap,
    HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32,
    HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64ToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32,
    HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateUint32ToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32,
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert, HashKeyU32,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyUsize, HashKeyValueNode, HashKeyValueNodePair,
    HashKeyVirtualObject, HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet, MapSlotPolicyPhi,
    MapSlotTypePhi, is_destruction_trivial, map_slot_policy, map_slot_type, pair_const_first,
    type_erased_apply_to_slot_fn, type_erased_apply_to_slot_fn_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringEq, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EmplaceDecomposable, RawHashSetBlockPhis, RawHashSetIteratorBlock, RawHashSetIteratorMemoryAddress,
    RawHashSetOpIndexSnapshotTableKey, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct AlignedType4 {
    /// When alignment is sufficient for the allocated memory to store pointers,
    /// include a pointer member so that swisstable backing arrays end up in the
    /// pointer-containing partition for heap partitioning.
    pub pointer: i8,
}

/// A helper function for implementing apply() in map policies.
pub unsafe fn decompose_pair_memory_address(
    f: Ptr<EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>>>,
    p: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
) -> bool {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_memory_address(*pair_const_first(p), p.first.p(), p.second.p())
}

pub unsafe fn decompose_pair_emplace_decomposable(
    f: Ptr<EmplaceDecomposable<RawHashSetOpIndexSnapshotTableKey>>,
    p: Ptr<pair<MemoryAddress, SnapshotTableKeyOpIndex>>,
) -> pair<RawHashSetIteratorMemoryAddress, bool> {
    // The code here is tricky because a naive std::forward<Pair>(p).second would
    // incorrectly turn into an lvalue when second_type is an rvalue reference.
    f.call_memory_address(pair_const_first(p), p.first.p(), p.second.p())
}

pub unsafe fn decompose_pair_emplace_decomposable_2(
    f: Ptr<EmplaceDecomposable<RawHashSetBlockPhis>>,
    k: Ptr<Ptr<Block>>,
    v: Ptr<BlockPhis>,
) -> pair<RawHashSetIteratorBlock, bool> {
    let key = k;
    f.call::<Ptr<Ptr<Block>>>(key, k, v)
}

/// A helper function for implementing apply() in set policies.
pub unsafe fn decompose_value_heap_object_header(
    f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
    arg: Ptr<Ptr<HeapObjectHeader>>,
) -> PairRawHashSetIteratorBool_2 {
    let key = arg;
    f.call_heap_object_header(key, arg)
}

pub unsafe fn decompose_value_heap_object_header_move(
    f: Ptr<EmplaceDecomposable<raw_hash_set_2<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>>>,
    arg: Ptr<Ptr<HeapObjectHeader>>,
) -> PairRawHashSetIteratorBool_2 {
    let key = arg;
    f.call_heap_object_header_move(key, arg)
}

pub unsafe fn decompose_value_i32(f: Ptr<InsertSlot>, arg: Ptr<i32>) -> PairRawHashSetIteratorBool_7 {
    let key = arg;
    f.call(key, arg)
}

/// Whether pair<const K, V> and pair<K, V> are layout-compatible. If they are,
/// then it is safe to store them in a union and read from either.
pub const IS_LAYOUT_COMPATIBLE_VALUE: bool = true;

impl map_slot_policy<u32, SmallVector<u8, 8>> {
    #[inline]
    pub unsafe fn element_mut(slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        slot.value.p()
    }

    #[inline]
    pub unsafe fn element(slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>) -> Ptr<pair<u32, SmallVector<u8, 8>>> {
        slot.value.p()
    }

    #[inline]
    pub unsafe fn key(slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>) -> Ptr<u32> {
        if IS_LAYOUT_COMPATIBLE_VALUE { slot.key() } else { slot.value.first.p() }
    }

    /// Construct this slot by moving from another slot.
    #[inline]
    pub unsafe fn construct(
        alloc_: Ptr<AllocatorU32>,
        slot: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
        other: Ptr<map_slot_type<u32, SmallVector<u8, 8>>>,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<AllocatorU32>::construct_with_arg::<
                pair<u32, SmallVector<u8, 8>>,
                pair<u32, SmallVector<u8, 8>>,
                _,
                Ptr<pair<u32, SmallVector<u8, 8>>>,
                { INLINE_SIZE_8 },
                8,
                false,
            >(*alloc_, slot.mutable_value(), other.mutable_value());
        } else {
            allocator_traits::<AllocatorU32>::construct_with_arg::<
                _,
                pair<u32, SmallVector<u8, 8>>,
                _,
                _,
                { INLINE_SIZE_8 },
                8,
                false,
            >(*alloc_, slot.value.p(), other.value.p());
        }
    }
}

impl MapSlotPolicyPhi {
    #[inline]
    pub unsafe fn construct_ptr_basic_block(
        alloc_: Ptr<ZoneAllocator<PairBasicBlock>>,
        slot: Ptr<MapSlotTypePhi>,
        args: Ptr<Ptr<BasicBlock>>,
        args_2: Ptr<Ptr<rt::c_void>>,
    ) {
        Self::emplace(slot);
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<PairBasicBlock>>::construct_with_2_args::<
                PairBasicBlock,
                Ptr<Ptr<BasicBlock>>,
                Ptr<rt::c_void>,
                _,
                _,
                _,
            >(alloc_, slot.mutable_value(), *args, args_2);
        } else {
            allocator_traits::<ZoneAllocator<PairBasicBlock>>::construct_with_2_args::<
                _,
                Ptr<Ptr<BasicBlock>>,
                Ptr<rt::c_void>,
                _,
                _,
                _,
            >(alloc_, slot.value.p(), *args, args_2);
        }
    }
}

impl map_slot_policy<BlockIndex, OptionalVariable> {
    #[inline]
    pub unsafe fn destroy_block_index(
        alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
        slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
    ) -> false_type {
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::destroy::<
                pair<BlockIndex, OptionalVariable>,
                Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
                (),
            >(alloc_, slot.mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::destroy::<
                pair<BlockIndex, OptionalVariable>,
                Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
                (),
            >(alloc_, slot.value.p());
        }
        is_destruction_trivial()
    }

    #[inline]
    pub unsafe fn transfer_block_index(
        alloc_: Ptr<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>,
        new_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
        old_slot: Ptr<map_slot_type<BlockIndex, OptionalVariable>>,
    ) -> false_type {
        // This should really just be
        // typename absl::is_trivially_relocatable<value_type>::type()
        // but std::pair is not trivially copyable in C++23 in some standard
        // library versions.
        // See https://github.com/llvm/llvm-project/pull/95444 for instance.
        let is_relocatable: false_type = rt::zeroed!(false_type);
        Self::emplace(new_slot);
        if is_relocatable.to_value_type::<false>() {
            // TODO(b/247130232,b/251814870): remove casts after fixing warnings.
            rt::memcpy_inline(
                launder(new_slot.value.p()).cast::<rt::c_void>(),
                old_slot.value.p().cast::<rt::c_void>(),
                size_of::<pair<BlockIndex, OptionalVariable>>(),
            );
            return is_relocatable;
        }
        if IS_LAYOUT_COMPATIBLE_VALUE {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::construct_with_arg::<
                pair<BlockIndex, OptionalVariable>,
                pair<BlockIndex, OptionalVariable>,
                _,
                Ptr<pair<BlockIndex, OptionalVariable>>,
                0,
                0,
                false,
            >(alloc_, new_slot.mutable_value(), old_slot.mutable_value());
        } else {
            allocator_traits::<ZoneAllocator<pair<BlockIndex, OptionalVariable>>>::construct_with_arg::<
                _,
                pair<BlockIndex, OptionalVariable>,
                _,
                _,
                0,
                0,
                false,
            >(alloc_, new_slot.value.p(), old_slot.value.p());
        }
        Self::destroy_block_index(alloc_, old_slot);
        is_relocatable
    }
}

impl HashElement<hash<Ptr<BasePage>>, false, 8> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<BasePage>, p2: Ptr<Ptr<BasePage>>, p3: Ptr<isize>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Ptr<BasePage>> { _empty: 0, _of: PhantomData }.call_2(key) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_base_page(&self, key: Ptr<BasePage>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Ptr<BasePage>> { _empty: 0, _of: PhantomData }.call_2(key) ^ self.seed
    }
}

impl HashElement<HashMutablePage, false, 8> {
    #[inline]
    pub unsafe fn call(
        self,
        key: Ptr<MutablePage>,
        p2: Ptr<Ptr<MutablePage>>,
        p3: Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key.cast()) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_mutable_page(self, key: Ptr<MutablePage>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        HashBasePage { _empty: 0 }.call(key.cast()) ^ self.seed
    }
}

impl HashElement<ObjectHasher, false, 8> {
    #[inline]
    pub unsafe fn call_heap_object(
        self,
        key: TaggedHeapObject,
        p2: Ptr<TaggedHeapObject>,
        p3: Ptr<SmallVector<TaggedHeapObject, 1>>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_object_hasher_heap_object(self, key: TaggedHeapObject) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_string(self, key: Tagged<String>, p2: Ptr<Tagged<String>>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_js_object(
        self,
        key: TaggedUnion<UnionCppGCManagedBase>,
        p2: Ptr<TaggedUnion<UnionCppGCManagedBase>>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_object_hasher_js_object(self, key: TaggedUnion<UnionCppGCManagedBase>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        ObjectHasher { _empty: 0 }.call(TaggedObject::from_tagged_impl(key.base.base)) ^ self.seed
    }
}

impl HashKey<HashMutablePage, Ptr<MutablePage>, false, 8> {
    #[inline]
    pub unsafe fn call(&self, seed: usize) -> usize {
        HashElement::<HashMutablePage, false, 8>::new(HashMutablePage { _empty: 0 }, seed).call_mutable_page(self.key)
    }

    pub unsafe fn get_hash_plain_mutable_page(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHeapObjectHeader {
    pub unsafe fn get_hash_plain_heap_object_header(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }

    pub unsafe fn get_hash_plain_heap_object_header_2(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }

    pub unsafe fn get_hash_plain_heap_object_header_3(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAstRawString {
    pub unsafe fn get_hash_plain_ast_raw_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInstruction {
    pub unsafe fn get_hash_plain_instruction(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAllocateOp {
    pub unsafe fn get_hash_plain_allocate_op(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyPackNode {
    pub unsafe fn get_hash_plain_pack_node(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyBasicBlock {
    pub unsafe fn get_hash_plain_basic_block(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }

    pub unsafe fn get_hash_plain_basic_block_2(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyNodeBase {
    pub unsafe fn get_hash_plain_node_base(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyIsolate {
    pub unsafe fn get_hash_plain_isolate(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyNormalPage {
    pub unsafe fn get_hash_plain_normal_page(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBlock {
    pub unsafe fn get_hash_plain_block(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyDeoptFrame {
    pub unsafe fn get_hash_plain_deopt_frame(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInlinedAllocation {
    pub unsafe fn get_hash_plain_inlined_allocation(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadTaggedField {
    pub unsafe fn get_hash_plain_load_tagged_field(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAbort {
    pub unsafe fn get_hash_plain_abort(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyAllocateElementsArray {
    pub unsafe fn get_hash_plain_allocate_elements_array(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAllocationBlock {
    pub unsafe fn get_hash_plain_allocation_block(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyArgumentsElements {
    pub unsafe fn get_hash_plain_arguments_elements(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyArgumentsLength {
    pub unsafe fn get_hash_plain_arguments_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssertInt32 {
    pub unsafe fn get_hash_plain_assert_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssertPeeled {
    pub unsafe fn get_hash_plain_assert_peeled(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssertRangeFloat64 {
    pub unsafe fn get_hash_plain_assert_range_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssertRangeInt32 {
    pub unsafe fn get_hash_plain_assert_range_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssumeMap {
    pub unsafe fn get_hash_plain_assume_map(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyAssumeType {
    pub unsafe fn get_hash_plain_assume_type(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBigIntBinaryOperation {
    pub unsafe fn get_hash_plain_bigint_binary_operation(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBigIntCompare {
    pub unsafe fn get_hash_plain_bigint_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBigIntNegate {
    pub unsafe fn get_hash_plain_bigint_negate(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfFloat64Compare {
    pub unsafe fn get_hash_plain_branch_if_float64_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfFloat64IsHole {
    pub unsafe fn get_hash_plain_branch_if_float64_is_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfFloat64IsUndefinedOrHole {
    pub unsafe fn get_hash_plain_branch_if_float64_is_undefined_or_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfFloat64ToBooleanTrue {
    pub unsafe fn get_hash_plain_branch_if_float64_to_boolean_true(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfHoleyFloat64ToBooleanTrue {
    pub unsafe fn get_hash_plain_branch_if_holey_float64_to_boolean_true(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfInt32BitwiseAndNonZero {
    pub unsafe fn get_hash_plain_branch_if_int32_bitwise_and_non_zero(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfInt32Compare {
    pub unsafe fn get_hash_plain_branch_if_int32_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfInt32ToBooleanTrue {
    pub unsafe fn get_hash_plain_branch_if_int32_to_boolean_true(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfIntPtrToBooleanTrue {
    pub unsafe fn get_hash_plain_branch_if_int_ptr_to_boolean_true(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfJSReceiver {
    pub unsafe fn get_hash_plain_branch_if_js_receiver(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfReferenceEqual {
    pub unsafe fn get_hash_plain_branch_if_reference_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfRootConstant {
    pub unsafe fn get_hash_plain_branch_if_root_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfSmi {
    pub unsafe fn get_hash_plain_branch_if_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfToBooleanTrue {
    pub unsafe fn get_hash_plain_branch_if_to_boolean_true(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfTypedArrayBounds {
    pub unsafe fn get_hash_plain_branch_if_typed_array_bounds(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfUint32Compare {
    pub unsafe fn get_hash_plain_branch_if_uint32_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfUndefinedOrNull {
    pub unsafe fn get_hash_plain_branch_if_undefined_or_null(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBranchIfUndetectable {
    pub unsafe fn get_hash_plain_branch_if_undetectable(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBuiltinStringFromCharCode {
    pub unsafe fn get_hash_plain_builtin_string_from_char_code(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt {
    pub unsafe fn get_hash_plain_builtin_string_prototype_char_code_or_code_point_at(
        p0: *mut rt::c_void,
        p1: usize,
    ) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCall {
    pub unsafe fn get_hash_plain_call(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyCallBuiltin {
    pub unsafe fn get_hash_plain_call_builtin(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallForwardVarargs {
    pub unsafe fn get_hash_plain_call_forward_varargs(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallKnownApiFunction {
    pub unsafe fn get_hash_plain_call_known_api_function(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallKnownBuiltin {
    pub unsafe fn get_hash_plain_call_known_builtin(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallKnownJSFunction {
    pub unsafe fn get_hash_plain_call_known_js_function(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallRuntime {
    pub unsafe fn get_hash_plain_call_runtime(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallSelf {
    pub unsafe fn get_hash_plain_call_self(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyCallWithArrayLike {
    pub unsafe fn get_hash_plain_call_with_array_like(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCallWithSpread {
    pub unsafe fn get_hash_plain_call_with_spread(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeFloat64ToHoleyFloat64 {
    pub unsafe fn get_hash_plain_change_float64_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeInt32ToFloat64 {
    pub unsafe fn get_hash_plain_change_int32_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeInt32ToHoleyFloat64 {
    pub unsafe fn get_hash_plain_change_int32_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeIntPtrToFloat64 {
    pub unsafe fn get_hash_plain_change_int_ptr_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeUint32ToFloat64 {
    pub unsafe fn get_hash_plain_change_uint32_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyChangeUint32ToHoleyFloat64 {
    pub unsafe fn get_hash_plain_change_uint32_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckCacheIndicesNotCleared {
    pub unsafe fn get_hash_plain_check_cache_indices_not_cleared(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckConstructResult {
    pub unsafe fn get_hash_plain_check_construct_result(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckDerivedConstructResult {
    pub unsafe fn get_hash_plain_check_derived_construct_result(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckDetectableCallable {
    pub unsafe fn get_hash_plain_check_detectable_callable(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckDynamicValue {
    pub unsafe fn get_hash_plain_check_dynamic_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckFloat64IsSmi {
    pub unsafe fn get_hash_plain_check_float64_is_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckFloat64SameValue {
    pub unsafe fn get_hash_plain_check_float64_same_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckHeapObject {
    pub unsafe fn get_hash_plain_check_heap_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckHoleyFloat64IsSmi {
    pub unsafe fn get_hash_plain_check_holey_float64_is_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckHoleyFloat64NotHoleOrUndefined {
    pub unsafe fn get_hash_plain_check_holey_float64_not_hole_or_undefined(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckHomomorphicMap {
    pub unsafe fn get_hash_plain_check_homomorphic_map(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckInstanceType {
    pub unsafe fn get_hash_plain_check_instance_type(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckInt32Condition {
    pub unsafe fn get_hash_plain_check_int32_condition(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckInt32IsSmi {
    pub unsafe fn get_hash_plain_check_int32_is_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckIntPtrIsSmi {
    pub unsafe fn get_hash_plain_check_int_ptr_is_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckJSDataViewBounds {
    pub unsafe fn get_hash_plain_check_js_data_view_bounds(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckJSReceiverOrNullOrUndefined {
    pub unsafe fn get_hash_plain_check_js_receiver_or_null_or_undefined(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckMaglevType {
    pub unsafe fn get_hash_plain_check_maglev_type(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckMaps {
    pub unsafe fn get_hash_plain_check_maps(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckMapsWithAlreadyLoadedMap {
    pub unsafe fn get_hash_plain_check_maps_with_already_loaded_map(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckMapsWithMigration {
    pub unsafe fn get_hash_plain_check_maps_with_migration(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckMapsWithMigrationAndDeopt {
    pub unsafe fn get_hash_plain_check_maps_with_migration_and_deopt(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckNotHole {
    pub unsafe fn get_hash_plain_check_not_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckNotUndefined {
    pub unsafe fn get_hash_plain_check_not_undefined(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckNumber {
    pub unsafe fn get_hash_plain_check_number(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckSmi {
    pub unsafe fn get_hash_plain_check_smi(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyCheckString {
    pub unsafe fn get_hash_plain_check_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckStringOrOddball {
    pub unsafe fn get_hash_plain_check_string_or_oddball(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckStringOrStringWrapper {
    pub unsafe fn get_hash_plain_check_string_or_string_wrapper(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckSymbol {
    pub unsafe fn get_hash_plain_check_symbol(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckTypedArrayBounds {
    pub unsafe fn get_hash_plain_check_typed_array_bounds(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckTypedArrayValid {
    pub unsafe fn get_hash_plain_check_typed_array_valid(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckUint32IsSmi {
    pub unsafe fn get_hash_plain_check_uint32_is_smi(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckValue {
    pub unsafe fn get_hash_plain_check_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckValueEqualsInt32 {
    pub unsafe fn get_hash_plain_check_value_equals_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckValueEqualsString {
    pub unsafe fn get_hash_plain_check_value_equals_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedFloat64ToInt32 {
    pub unsafe fn get_hash_plain_checked_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedFloat64ToSmiSizedInt32 {
    pub unsafe fn get_hash_plain_checked_float64_to_smi_sized_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedFloat64ToUint32 {
    pub unsafe fn get_hash_plain_checked_float64_to_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedHoleyFloat64ToFloat64 {
    pub unsafe fn get_hash_plain_checked_holey_float64_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedHoleyFloat64ToInt32 {
    pub unsafe fn get_hash_plain_checked_holey_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedHoleyFloat64ToSmiSizedInt32 {
    pub unsafe fn get_hash_plain_checked_holey_float64_to_smi_sized_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedHoleyFloat64ToUint32 {
    pub unsafe fn get_hash_plain_checked_holey_float64_to_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedInt32ToUint32 {
    pub unsafe fn get_hash_plain_checked_int32_to_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedIntPtrToInt32 {
    pub unsafe fn get_hash_plain_checked_int_ptr_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedIntPtrToUint32 {
    pub unsafe fn get_hash_plain_checked_int_ptr_to_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedInternalizedString {
    pub unsafe fn get_hash_plain_checked_internalized_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedNumberOrOddballToFloat64 {
    pub unsafe fn get_hash_plain_checked_number_or_oddball_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedNumberOrOddballToHoleyFloat64 {
    pub unsafe fn get_hash_plain_checked_number_or_oddball_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedNumberOrOddballToUint8Clamped {
    pub unsafe fn get_hash_plain_checked_number_or_oddball_to_uint8_clamped(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedNumberToFloat64 {
    pub unsafe fn get_hash_plain_checked_number_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedNumberToInt32 {
    pub unsafe fn get_hash_plain_checked_number_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedObjectToIndex {
    pub unsafe fn get_hash_plain_checked_object_to_index(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiDecrement {
    pub unsafe fn get_hash_plain_checked_smi_decrement(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiIncrement {
    pub unsafe fn get_hash_plain_checked_smi_increment(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiSizedInt32 {
    pub unsafe fn get_hash_plain_checked_smi_sized_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiTagFloat64 {
    pub unsafe fn get_hash_plain_checked_smi_tag_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiTagHoleyFloat64 {
    pub unsafe fn get_hash_plain_checked_smi_tag_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiTagInt32 {
    pub unsafe fn get_hash_plain_checked_smi_tag_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiTagIntPtr {
    pub unsafe fn get_hash_plain_checked_smi_tag_int_ptr(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiTagUint32 {
    pub unsafe fn get_hash_plain_checked_smi_tag_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedSmiUntag {
    pub unsafe fn get_hash_plain_checked_smi_untag(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckedUint32ToInt32 {
    pub unsafe fn get_hash_plain_checked_uint32_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCheckpointedJump {
    pub unsafe fn get_hash_plain_checkpointed_jump(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConsStringMap {
    pub unsafe fn get_hash_plain_cons_string_map(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConstantGapMove {
    pub unsafe fn get_hash_plain_constant_gap_move(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConstruct {
    pub unsafe fn get_hash_plain_construct(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyConstructForwardVarargs {
    pub unsafe fn get_hash_plain_construct_forward_varargs(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConstructWithSpread {
    pub unsafe fn get_hash_plain_construct_with_spread(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConvertHoleToUndefined {
    pub unsafe fn get_hash_plain_convert_hole_to_undefined(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyConvertReceiver {
    pub unsafe fn get_hash_plain_convert_receiver(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateArrayLiteral {
    pub unsafe fn get_hash_plain_create_array_literal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateClosure {
    pub unsafe fn get_hash_plain_create_closure(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateFastArrayElements {
    pub unsafe fn get_hash_plain_create_fast_array_elements(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateFunctionContext {
    pub unsafe fn get_hash_plain_create_function_context(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateObjectLiteral {
    pub unsafe fn get_hash_plain_create_object_literal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateRegExpLiteral {
    pub unsafe fn get_hash_plain_create_regexp_literal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateShallowArrayLiteral {
    pub unsafe fn get_hash_plain_create_shallow_array_literal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCreateShallowObjectLiteral {
    pub unsafe fn get_hash_plain_create_shallow_object_literal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDead {
    pub unsafe fn get_hash_plain_dead(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyDeadValue {
    pub unsafe fn get_hash_plain_dead_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDebugBreak {
    pub unsafe fn get_hash_plain_debug_break(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDefineKeyedOwnGeneric {
    pub unsafe fn get_hash_plain_define_keyed_own_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDefineNamedOwnGeneric {
    pub unsafe fn get_hash_plain_define_named_own_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDeleteProperty {
    pub unsafe fn get_hash_plain_delete_property(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyDeopt {
    pub unsafe fn get_hash_plain_deopt(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyEnsureWritableFastElements {
    pub unsafe fn get_hash_plain_ensure_writable_fast_elements(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyExtendPropertiesBackingStore {
    pub unsafe fn get_hash_plain_extend_properties_backing_store(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFastCreateClosure {
    pub unsafe fn get_hash_plain_fast_create_closure(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Abs {
    pub unsafe fn get_hash_plain_float64_abs(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Add {
    pub unsafe fn get_hash_plain_float64_add(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Compare {
    pub unsafe fn get_hash_plain_float64_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Constant {
    pub unsafe fn get_hash_plain_float64_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64CountLeadingZeros {
    pub unsafe fn get_hash_plain_float64_count_leading_zeros(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Divide {
    pub unsafe fn get_hash_plain_float64_divide(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Exponentiate {
    pub unsafe fn get_hash_plain_float64_exponentiate(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Ieee754Binary {
    pub unsafe fn get_hash_plain_float64_ieee754_binary(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Ieee754Unary {
    pub unsafe fn get_hash_plain_float64_ieee754_unary(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Max {
    pub unsafe fn get_hash_plain_float64_max(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Min {
    pub unsafe fn get_hash_plain_float64_min(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Modulus {
    pub unsafe fn get_hash_plain_float64_modulus(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Multiply {
    pub unsafe fn get_hash_plain_float64_multiply(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Negate {
    pub unsafe fn get_hash_plain_float64_negate(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Round {
    pub unsafe fn get_hash_plain_float64_round(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64RoundToFloat32 {
    pub unsafe fn get_hash_plain_float64_round_to_float32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64SameValue {
    pub unsafe fn get_hash_plain_float64_same_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64SpeculateSafeAdd {
    pub unsafe fn get_hash_plain_float64_speculate_safe_add(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Sqrt {
    pub unsafe fn get_hash_plain_float64_sqrt(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64Subtract {
    pub unsafe fn get_hash_plain_float64_subtract(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64ToBoolean {
    pub unsafe fn get_hash_plain_float64_to_boolean(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64ToSilencedFloat64 {
    pub unsafe fn get_hash_plain_float64_to_silenced_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64ToString {
    pub unsafe fn get_hash_plain_float64_to_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64ToTagged {
    pub unsafe fn get_hash_plain_float64_to_tagged(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFloat64ToUint8Clamped {
    pub unsafe fn get_hash_plain_float64_to_uint8_clamped(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyForInNext {
    pub unsafe fn get_hash_plain_for_in_next(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyForInPrepare {
    pub unsafe fn get_hash_plain_for_in_prepare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFulfillPromise {
    pub unsafe fn get_hash_plain_fulfill_promise(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyFunctionEntryStackCheck {
    pub unsafe fn get_hash_plain_function_entry_stack_check(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGapMove {
    pub unsafe fn get_hash_plain_gap_move(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyGeneratorRestoreRegister {
    pub unsafe fn get_hash_plain_generator_restore_register(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGeneratorStore {
    pub unsafe fn get_hash_plain_generator_store(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericAdd {
    pub unsafe fn get_hash_plain_generic_add(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericBitwiseAnd {
    pub unsafe fn get_hash_plain_generic_bitwise_and(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericBitwiseNot {
    pub unsafe fn get_hash_plain_generic_bitwise_not(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericBitwiseOr {
    pub unsafe fn get_hash_plain_generic_bitwise_or(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericBitwiseXor {
    pub unsafe fn get_hash_plain_generic_bitwise_xor(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericDecrement {
    pub unsafe fn get_hash_plain_generic_decrement(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericDivide {
    pub unsafe fn get_hash_plain_generic_divide(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericEqual {
    pub unsafe fn get_hash_plain_generic_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericExponentiate {
    pub unsafe fn get_hash_plain_generic_exponentiate(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericGreaterThan {
    pub unsafe fn get_hash_plain_generic_greater_than(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericGreaterThanOrEqual {
    pub unsafe fn get_hash_plain_generic_greater_than_or_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericIncrement {
    pub unsafe fn get_hash_plain_generic_increment(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericLessThan {
    pub unsafe fn get_hash_plain_generic_less_than(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericLessThanOrEqual {
    pub unsafe fn get_hash_plain_generic_less_than_or_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericModulus {
    pub unsafe fn get_hash_plain_generic_modulus(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericMultiply {
    pub unsafe fn get_hash_plain_generic_multiply(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericNegate {
    pub unsafe fn get_hash_plain_generic_negate(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericShiftLeft {
    pub unsafe fn get_hash_plain_generic_shift_left(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericShiftRight {
    pub unsafe fn get_hash_plain_generic_shift_right(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericShiftRightLogical {
    pub unsafe fn get_hash_plain_generic_shift_right_logical(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericStrictEqual {
    pub unsafe fn get_hash_plain_generic_strict_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGenericSubtract {
    pub unsafe fn get_hash_plain_generic_subtract(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGetContinuationPreservedEmbedderData {
    pub unsafe fn get_hash_plain_get_continuation_preserved_embedder_data(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGetIterator {
    pub unsafe fn get_hash_plain_get_iterator(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGetKeyedGeneric {
    pub unsafe fn get_hash_plain_get_keyed_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGetSecondReturnedValue {
    pub unsafe fn get_hash_plain_get_second_returned_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyGetTemplateObject {
    pub unsafe fn get_hash_plain_get_template_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHandleNoHeapWritesInterrupt {
    pub unsafe fn get_hash_plain_handle_no_heap_writes_interrupt(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHasInPrototypeChain {
    pub unsafe fn get_hash_plain_has_in_prototype_chain(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHeapConstant {
    pub unsafe fn get_hash_plain_heap_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHoleyFloat64Constant {
    pub unsafe fn get_hash_plain_holey_float64_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHoleyFloat64IsUndefinedOrHole {
    pub unsafe fn get_hash_plain_holey_float64_is_undefined_or_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyHoleyFloat64ToTagged {
    pub unsafe fn get_hash_plain_holey_float64_to_tagged(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyIdentity {
    pub unsafe fn get_hash_plain_identity(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyInitialValue {
    pub unsafe fn get_hash_plain_initial_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32AbsWithOverflow {
    pub unsafe fn get_hash_plain_int32_abs_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Add {
    pub unsafe fn get_hash_plain_int32_add(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyInt32AddWithOverflow {
    pub unsafe fn get_hash_plain_int32_add_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32BitwiseAnd {
    pub unsafe fn get_hash_plain_int32_bitwise_and(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32BitwiseNot {
    pub unsafe fn get_hash_plain_int32_bitwise_not(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32BitwiseOr {
    pub unsafe fn get_hash_plain_int32_bitwise_or(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32BitwiseXor {
    pub unsafe fn get_hash_plain_int32_bitwise_xor(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Compare {
    pub unsafe fn get_hash_plain_int32_compare(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Constant {
    pub unsafe fn get_hash_plain_int32_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32CountLeadingZeros {
    pub unsafe fn get_hash_plain_int32_count_leading_zeros(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Decrement {
    pub unsafe fn get_hash_plain_int32_decrement(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32DecrementWithOverflow {
    pub unsafe fn get_hash_plain_int32_decrement_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Divide {
    pub unsafe fn get_hash_plain_int32_divide(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32DivideWithOverflow {
    pub unsafe fn get_hash_plain_int32_divide_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Increment {
    pub unsafe fn get_hash_plain_int32_increment(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32IncrementWithOverflow {
    pub unsafe fn get_hash_plain_int32_increment_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ModulusWithOverflow {
    pub unsafe fn get_hash_plain_int32_modulus_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Multiply {
    pub unsafe fn get_hash_plain_int32_multiply(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32MultiplyOverflownBits {
    pub unsafe fn get_hash_plain_int32_multiply_overflown_bits(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32MultiplyWithOverflow {
    pub unsafe fn get_hash_plain_int32_multiply_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32NegateWithOverflow {
    pub unsafe fn get_hash_plain_int32_negate_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ShiftLeft {
    pub unsafe fn get_hash_plain_int32_shift_left(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ShiftRight {
    pub unsafe fn get_hash_plain_int32_shift_right(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ShiftRightLogical {
    pub unsafe fn get_hash_plain_int32_shift_right_logical(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32Subtract {
    pub unsafe fn get_hash_plain_int32_subtract(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32SubtractWithOverflow {
    pub unsafe fn get_hash_plain_int32_subtract_with_overflow(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ToBoolean {
    pub unsafe fn get_hash_plain_int32_to_boolean(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ToNumber {
    pub unsafe fn get_hash_plain_int32_to_number(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ToString {
    pub unsafe fn get_hash_plain_int32_to_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyInt32ToUint8Clamped {
    pub unsafe fn get_hash_plain_int32_to_uint8_clamped(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyIntPtrConstant {
    pub unsafe fn get_hash_plain_int_ptr_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyIntPtrToBoolean {
    pub unsafe fn get_hash_plain_int_ptr_to_boolean(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyIntPtrToNumber {
    pub unsafe fn get_hash_plain_int_ptr_to_number(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyJump {
    pub unsafe fn get_hash_plain_jump(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyJumpLoop {
    pub unsafe fn get_hash_plain_jump_loop(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyLoadContextSlot {
    pub unsafe fn get_hash_plain_load_context_slot(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadContextSlotNoCells {
    pub unsafe fn get_hash_plain_load_context_slot_no_cells(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDataViewByteLength {
    pub unsafe fn get_hash_plain_load_data_view_byte_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDataViewDataPointer {
    pub unsafe fn get_hash_plain_load_data_view_data_pointer(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDictionaryField {
    pub unsafe fn get_hash_plain_load_dictionary_field(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDoubleConstantTypedArrayElement {
    pub unsafe fn get_hash_plain_load_double_constant_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDoubleDataViewElement {
    pub unsafe fn get_hash_plain_load_double_data_view_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadDoubleTypedArrayElement {
    pub unsafe fn get_hash_plain_load_double_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadEnumCacheLength {
    pub unsafe fn get_hash_plain_load_enum_cache_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadFixedArrayElement {
    pub unsafe fn get_hash_plain_load_fixed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadFixedDoubleArrayElement {
    pub unsafe fn get_hash_plain_load_fixed_double_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadFloat64 {
    pub unsafe fn get_hash_plain_load_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadGlobal {
    pub unsafe fn get_hash_plain_load_global(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadHoleyFixedDoubleArrayElement {
    pub unsafe fn get_hash_plain_load_holey_fixed_double_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadInt32 {
    pub unsafe fn get_hash_plain_load_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadInt32DataViewElement {
    pub unsafe fn get_hash_plain_load_int32_data_view_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadNamedFromSuperGeneric {
    pub unsafe fn get_hash_plain_load_named_from_super_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadNamedGeneric {
    pub unsafe fn get_hash_plain_load_named_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadSignedIntConstantTypedArrayElement {
    pub unsafe fn get_hash_plain_load_signed_int_constant_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadSignedIntTypedArrayElement {
    pub unsafe fn get_hash_plain_load_signed_int_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadTaggedField_2 {
    pub unsafe fn get_hash_plain_load_tagged_field(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadTaggedFieldByFieldIndex {
    pub unsafe fn get_hash_plain_load_tagged_field_by_field_index(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadTypedArrayLength {
    pub unsafe fn get_hash_plain_load_typed_array_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadUint32DataViewElement {
    pub unsafe fn get_hash_plain_load_uint32_data_view_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadUnsignedIntConstantTypedArrayElement {
    pub unsafe fn get_hash_plain_load_unsigned_int_constant_typed_array_element(
        p0: *mut rt::c_void,
        p1: usize,
    ) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLoadUnsignedIntTypedArrayElement {
    pub unsafe fn get_hash_plain_load_unsigned_int_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyLogicalNot {
    pub unsafe fn get_hash_plain_logical_not(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMajorGCForCompilerTesting {
    pub unsafe fn get_hash_plain_major_gc_for_compiler_testing(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMapPrototypeGet {
    pub unsafe fn get_hash_plain_map_prototype_get(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMapPrototypeGetInt32Key {
    pub unsafe fn get_hash_plain_map_prototype_get_int32_key(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMaybeGrowFastElements {
    pub unsafe fn get_hash_plain_maybe_grow_fast_elements(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMigrateMapIfNeeded {
    pub unsafe fn get_hash_plain_migrate_map_if_needed(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyNewConsString {
    pub unsafe fn get_hash_plain_new_cons_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyNumberToString {
    pub unsafe fn get_hash_plain_number_to_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyObjectIsArray {
    pub unsafe fn get_hash_plain_object_is_array(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyProcessWasmArgument {
    pub unsafe fn get_hash_plain_process_wasm_argument(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyReduceInterruptBudgetForLoop {
    pub unsafe fn get_hash_plain_reduce_interrupt_budget_for_loop(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyReduceInterruptBudgetForReturn {
    pub unsafe fn get_hash_plain_reduce_interrupt_budget_for_return(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyRegisterInput {
    pub unsafe fn get_hash_plain_register_input(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyRestLength {
    pub unsafe fn get_hash_plain_rest_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyRetain {
    pub unsafe fn get_hash_plain_retain(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyReturn {
    pub unsafe fn get_hash_plain_return(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyReturnedValue {
    pub unsafe fn get_hash_plain_returned_value(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyRootConstant {
    pub unsafe fn get_hash_plain_root_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySetContinuationPreservedEmbedderData {
    pub unsafe fn get_hash_plain_set_continuation_preserved_embedder_data(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySetKeyedGeneric {
    pub unsafe fn get_hash_plain_set_keyed_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySetNamedGeneric {
    pub unsafe fn get_hash_plain_set_named_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySetPendingMessage {
    pub unsafe fn get_hash_plain_set_pending_message(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySetPrototypeHas {
    pub unsafe fn get_hash_plain_set_prototype_has(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySmiConstant {
    pub unsafe fn get_hash_plain_smi_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySmiToString {
    pub unsafe fn get_hash_plain_smi_to_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreContextSlotWithWriteBarrier {
    pub unsafe fn get_hash_plain_store_context_slot_with_write_barrier(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreDoubleConstantTypedArrayElement {
    pub unsafe fn get_hash_plain_store_double_constant_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreDoubleDataViewElement {
    pub unsafe fn get_hash_plain_store_double_data_view_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreDoubleTypedArrayElement {
    pub unsafe fn get_hash_plain_store_double_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFixedArrayElementNoWriteBarrier {
    pub unsafe fn get_hash_plain_store_fixed_array_element_no_write_barrier(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFixedArrayElementWithWriteBarrier {
    pub unsafe fn get_hash_plain_store_fixed_array_element_with_write_barrier(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFixedDoubleArrayElement {
    pub unsafe fn get_hash_plain_store_fixed_double_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFixedDoubleArrayHole {
    pub unsafe fn get_hash_plain_store_fixed_double_array_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFixedHoleyDoubleArrayElement {
    pub unsafe fn get_hash_plain_store_fixed_holey_double_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFloat64 {
    pub unsafe fn get_hash_plain_store_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreFloat64ContextCell {
    pub unsafe fn get_hash_plain_store_float64_context_cell(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreGlobal {
    pub unsafe fn get_hash_plain_store_global(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreInArrayLiteralGeneric {
    pub unsafe fn get_hash_plain_store_in_array_literal_generic(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreInt32 {
    pub unsafe fn get_hash_plain_store_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreInt32ContextCell {
    pub unsafe fn get_hash_plain_store_int32_context_cell(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreInt32DataViewElement {
    pub unsafe fn get_hash_plain_store_int32_data_view_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreIntConstantTypedArrayElement {
    pub unsafe fn get_hash_plain_store_int_constant_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreIntTypedArrayElement {
    pub unsafe fn get_hash_plain_store_int_typed_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreMap {
    pub unsafe fn get_hash_plain_store_map(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyStoreSmiContextCell {
    pub unsafe fn get_hash_plain_store_smi_context_cell(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreTaggedFieldNoWriteBarrier {
    pub unsafe fn get_hash_plain_store_tagged_field_no_write_barrier(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreTaggedFieldWithWriteBarrier {
    pub unsafe fn get_hash_plain_store_tagged_field_with_write_barrier(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStoreTrustedPointerFieldWithWriteBarrier {
    pub unsafe fn get_hash_plain_store_trusted_pointer_field_with_write_barrier(
        p0: *mut rt::c_void,
        p1: usize,
    ) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringAt {
    pub unsafe fn get_hash_plain_string_at(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyStringConcat {
    pub unsafe fn get_hash_plain_string_concat(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringEqual {
    pub unsafe fn get_hash_plain_string_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringIndexOf {
    pub unsafe fn get_hash_plain_string_index_of(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringLength {
    pub unsafe fn get_hash_plain_string_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringLocaleCompareIntl {
    pub unsafe fn get_hash_plain_string_locale_compare_intl(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringSlice {
    pub unsafe fn get_hash_plain_string_slice(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyStringSubstring {
    pub unsafe fn get_hash_plain_string_substring(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeySwitch {
    pub unsafe fn get_hash_plain_switch(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyTaggedCountLeadingZeros {
    pub unsafe fn get_hash_plain_tagged_count_leading_zeros(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTaggedEqual {
    pub unsafe fn get_hash_plain_tagged_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTaggedIndexConstant {
    pub unsafe fn get_hash_plain_tagged_index_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTaggedNotEqual {
    pub unsafe fn get_hash_plain_tagged_not_equal(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTestInstanceOf {
    pub unsafe fn get_hash_plain_test_instance_of(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTestTypeOf {
    pub unsafe fn get_hash_plain_test_type_of(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTestUndetectable {
    pub unsafe fn get_hash_plain_test_undetectable(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyThrow {
    pub unsafe fn get_hash_plain_throw(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyThrowIfNotCallable {
    pub unsafe fn get_hash_plain_throw_if_not_callable(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyThrowIfNotSuperConstructor {
    pub unsafe fn get_hash_plain_throw_if_not_super_constructor(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyThrowReferenceErrorIfTdzHole {
    pub unsafe fn get_hash_plain_throw_reference_error_if_tdz_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyThrowSuperAlreadyCalledIfNotTdzHole {
    pub unsafe fn get_hash_plain_throw_super_already_called_if_not_tdz_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyThrowSuperNotCalledIfTdzHole {
    pub unsafe fn get_hash_plain_throw_super_not_called_if_tdz_hole(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyToBoolean {
    pub unsafe fn get_hash_plain_to_boolean(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyToBooleanLogicalNot {
    pub unsafe fn get_hash_plain_to_boolean_logical_not(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyToName {
    pub unsafe fn get_hash_plain_to_name(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyToNumberOrNumeric {
    pub unsafe fn get_hash_plain_to_number_or_numeric(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyToObject {
    pub unsafe fn get_hash_plain_to_object(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyToString {
    pub unsafe fn get_hash_plain_to_string(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyTransitionAndStoreArrayElement {
    pub unsafe fn get_hash_plain_transition_and_store_array_element(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTransitionElementsKind {
    pub unsafe fn get_hash_plain_transition_elements_kind(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTransitionElementsKindOrCheckMap {
    pub unsafe fn get_hash_plain_transition_elements_kind_or_check_map(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTrap {
    pub unsafe fn get_hash_plain_trap(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyTruncateCheckedNumberAsSafeIntToInt32 {
    pub unsafe fn get_hash_plain_truncate_checked_number_as_safe_int_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateCheckedNumberOrOddballToInt32 {
    pub unsafe fn get_hash_plain_truncate_checked_number_or_oddball_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateFloat64AsSafeIntToInt32 {
    pub unsafe fn get_hash_plain_truncate_float64_as_safe_int_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateFloat64ToInt32 {
    pub unsafe fn get_hash_plain_truncate_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateHoleyFloat64AsSafeIntToInt32 {
    pub unsafe fn get_hash_plain_truncate_holey_float64_as_safe_int_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateHoleyFloat64ToInt32 {
    pub unsafe fn get_hash_plain_truncate_holey_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateUint32ToInt32 {
    pub unsafe fn get_hash_plain_truncate_uint32_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateUnsafeNumberAsSafeIntToInt32 {
    pub unsafe fn get_hash_plain_truncate_unsafe_number_as_safe_int_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTruncateUnsafeNumberOrOddballToInt32 {
    pub unsafe fn get_hash_plain_truncate_unsafe_number_or_oddball_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTrustedConstant {
    pub unsafe fn get_hash_plain_trusted_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyTurbofanStaticAssert {
    pub unsafe fn get_hash_plain_turbofan_static_assert(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUint32Constant {
    pub unsafe fn get_hash_plain_uint32_constant(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUint32ToNumber {
    pub unsafe fn get_hash_plain_uint32_to_number(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUint32ToUint8Clamped {
    pub unsafe fn get_hash_plain_uint32_to_uint8_clamped(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeFloat64ToHoleyFloat64 {
    pub unsafe fn get_hash_plain_unsafe_float64_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeFloat64ToInt32 {
    pub unsafe fn get_hash_plain_unsafe_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeHoleyFloat64ToFloat64 {
    pub unsafe fn get_hash_plain_unsafe_holey_float64_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeHoleyFloat64ToInt32 {
    pub unsafe fn get_hash_plain_unsafe_holey_float64_to_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeInt32ToUint32 {
    pub unsafe fn get_hash_plain_unsafe_int32_to_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeNumberOrOddballToFloat64 {
    pub unsafe fn get_hash_plain_unsafe_number_or_oddball_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeNumberOrOddballToHoleyFloat64 {
    pub unsafe fn get_hash_plain_unsafe_number_or_oddball_to_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeNumberToFloat64 {
    pub unsafe fn get_hash_plain_unsafe_number_to_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiTagFloat64 {
    pub unsafe fn get_hash_plain_unsafe_smi_tag_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiTagHoleyFloat64 {
    pub unsafe fn get_hash_plain_unsafe_smi_tag_holey_float64(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiTagInt32 {
    pub unsafe fn get_hash_plain_unsafe_smi_tag_int32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiTagIntPtr {
    pub unsafe fn get_hash_plain_unsafe_smi_tag_int_ptr(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiTagUint32 {
    pub unsafe fn get_hash_plain_unsafe_smi_tag_uint32(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnsafeSmiUntag {
    pub unsafe fn get_hash_plain_unsafe_smi_untag(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUnwrapStringWrapper {
    pub unsafe fn get_hash_plain_unwrap_string_wrapper(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyUpdateJSArrayLength {
    pub unsafe fn get_hash_plain_update_js_array_length(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyVirtualObject {
    pub unsafe fn get_hash_plain_virtual_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyWeakMapPrototypeGet {
    pub unsafe fn get_hash_plain_weak_map_prototype_get(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyPhi {
    pub unsafe fn get_hash_plain_phi(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyPhi_2 {
    pub unsafe fn get_hash_plain_phi(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyValueNode {
    pub unsafe fn get_hash_plain_value_node(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyVirtualObject_2 {
    pub unsafe fn get_hash_plain_virtual_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKey<StringHash, Ptr<i8>, true, 0> {
    pub unsafe fn get_hash_plain_str(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKey<StringHash, string_view, true, 0> {
    pub unsafe fn get_hash_plain_string_view(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyI32I32 {
    pub unsafe fn get_hash_plain_i32(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyOpIndexPair {
    pub unsafe fn get_hash_plain_op_index_pair(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyPhiPair {
    pub unsafe fn get_hash_plain_phi_pair(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyValueNodePair {
    pub unsafe fn get_hash_plain_value_node_pair(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyU32 {
    pub unsafe fn get_hash_plain_u32(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyUsize {
    pub unsafe fn get_hash_plain_usize(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyWasmCodePointer {
    pub unsafe fn get_hash_plain_wasm_code_pointer(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBlockIndex {
    pub unsafe fn get_hash_plain_block_index(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyMemoryAddress {
    pub unsafe fn get_hash_plain_memory_address(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyOpIndex {
    pub unsafe fn get_hash_plain_op_index(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyStringV {
    pub unsafe fn get_hash_plain_string_v(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyNone {
    pub unsafe fn get_hash_plain_none(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyObjectField {
    pub unsafe fn get_hash_plain_object_field(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyBasePage {
    pub unsafe fn get_hash_plain_base_page(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyCppGCManagedBase {
    pub unsafe fn get_hash_plain_cpp_gc_managed_base(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyCppHeapExternalObject {
    pub unsafe fn get_hash_plain_cpp_heap_external_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyExternalString {
    pub unsafe fn get_hash_plain_external_string(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKey<ObjectHasher, TaggedHeapObject, false, 8> {
    pub unsafe fn get_hash_plain_heap_object(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyJSObject {
    pub unsafe fn get_hash_plain_js_object(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

impl HashKeyStringTagged {
    pub unsafe fn get_hash_plain_string_tagged(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl EqualElement<Ptr<i8>, StringEq> {
    #[inline]
    pub unsafe fn call(self, lhs: Ptr<string>, p2: Ptr<string>, p3: Ptr<Ptr<HeapEntry>>) -> bool {
        return StringEq { _empty: 0 }.call(lhs.to_basic_string_view(), string_view::from_value(self.rhs));
    }
}

impl EqualElement<TaggedHeapObject, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call(
        self,
        lhs: TaggedHeapObject,
        p2: Ptr<TaggedHeapObject>,
        p3: Ptr<SmallVector<TaggedHeapObject, 1>>,
    ) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base), TaggedObject::from_tagged_impl(self.rhs.base));
    }
}

impl EqualElement<Tagged<String>, KeyEqualSafe> {
    #[inline]
    pub unsafe fn call_string(self, lhs: Tagged<String>, p2: Ptr<Tagged<String>>) -> bool {
        return KeyEqualSafe { _empty: 0 }
            .call(TaggedObject::from_tagged_impl(lhs.base.base), TaggedObject::from_tagged_impl(self.rhs.base.base));
    }
}

impl EqualElement<MemoryAddress, equal_to<MemoryAddress>, Ptr<MemoryAddress>> {
    #[inline]
    pub unsafe fn call_memory_address(
        &self,
        lhs: MemoryAddress,
        p2: Ptr<MemoryAddress>,
        p3: Ptr<SnapshotTableKeyOpIndex>,
    ) -> bool {
        return equal_to::<MemoryAddress> { _empty: 0, _of: PhantomData }.call_memory_address(lhs, *self.rhs);
    }
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_heap_object_header(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_ast_raw_string(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<AstRawString>>, Ptr<AstRawString>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_instruction(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Instruction>>, Ptr<Instruction>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_allocate_op(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<AllocateOp>>, Ptr<AllocateOp>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_pack_node(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<PackNode>>, Ptr<PackNode>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_basic_block(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<BasicBlock>>, Ptr<BasicBlock>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_node_base(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<NodeBase>>, Ptr<NodeBase>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_heap_object_header_2(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<HeapObjectHeader>>, Ptr<HeapObjectHeader>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_isolate(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Isolate>>, Ptr<Isolate>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_normal_page(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<NormalPage>>, Ptr<NormalPage>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_block(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Block>>, Ptr<Block>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_basic_block_2(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<BasicBlock>>, Ptr<BasicBlock>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_deopt_frame(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<DeoptFrame>>, Ptr<DeoptFrame>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_inlined_allocation(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<InlinedAllocation>>, Ptr<InlinedAllocation>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_load_tagged_field(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<LoadTaggedField>>, Ptr<LoadTaggedField>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_node_base_2(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<NodeBase>>, Ptr<NodeBase>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_phi(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<Phi>>, Ptr<Phi>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_value_node(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<ValueNode>>, Ptr<ValueNode>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_virtual_object(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashEqHash<Ptr<VirtualObject>>, Ptr<VirtualObject>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_string(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn_0::<StringHash, string>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_i32(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<Hash<i32>, i32, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_op_index_pair(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<pair<OpIndex, i32>>, pair<OpIndex, i32>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_phi_pair(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<pair<Ptr<Phi>, Ptr<BasicBlock>>>, pair<Ptr<Phi>, Ptr<BasicBlock>>, true, 0>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_value_node_pair(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<
        Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
        pair<Ptr<ValueNode>, Ptr<ValueNode>>,
        true,
        0,
    >(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_u32(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<Hash<u32>, u32, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_usize(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<Hash<usize>, usize, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_wasm_code_pointer(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<WasmCodePointer>, WasmCodePointer, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_block_index(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<BlockIndex>, BlockIndex, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_memory_address(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn_0::<Hash<MemoryAddress>, MemoryAddress>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_op_index(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<OpIndex>, OpIndex, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_string_v(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<V<String>>, V<String>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_none(p0: *const rt::c_void, p1: *mut rt::c_void, p2: usize) -> usize {
    type_erased_apply_to_slot_fn::<Hash<V<None_>>, V<None_>, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_object_field(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<Hash<ObjectField>, ObjectField, true, 0>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_base_page(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<hash<Ptr<BasePage>>, Ptr<BasePage>, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_mutable_page(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<HashMutablePage, Ptr<MutablePage>, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_heap_object(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<ObjectHasher, TaggedHeapObject, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_string_tagged(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<ObjectHasher, Tagged<String>, false, 8>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_apply_to_slot_fn_plain_js_object(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_apply_to_slot_fn::<ObjectHasher, TaggedUnion<UnionCppGCManagedBase>, false, 8>(
        Ptr::new(p0),
        Ptr::new(p1),
        p2,
    )
}
