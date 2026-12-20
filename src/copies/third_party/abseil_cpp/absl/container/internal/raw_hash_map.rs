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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h

use crate::imports::ThrowStdOutOfRange;
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_pair_OpIndex_i32};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_4c2e};
use crate::lib::__utility::pair::{
    __Cr_pair_iterator_bool_3d1f8, __Cr_pair_iterator_bool_6f695, __Cr_pair_iterator_bool_b5084, pair, pair_1028,
    pair_BasicBlock_ptr_MaybeSnapshot, pair_DeoptFrame_ptr_pair_Register_i32, pair_NodeBase_ptr_Snapshot,
    pair_Phi_ptr_13cd, pair_const_BlockIndex_035c, pair_const_OpIndex_0ba2, pair_const_OpIndex_22af,
    pair_const_OpIndex_54da, pair_const_OpIndex_ZoneVector_OpIndex, pair_const_V_String__c781, pair_const_i32_9ae8,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::small_vector::SmallVector_Tagged_HeapObject_1;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, NoKeyData, SnapshotTableKey, SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    StringEscapeAnalysisReducer_6c3f_Deduplicator, StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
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
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, EnsureWritableFastElements, ExtendPropertiesBackingStore,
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
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_3338, ZoneAllocator_3628, ZoneAllocator_3672,
    ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_5449, ZoneAllocator_6e76, ZoneAllocator_7189,
    ZoneAllocator_93c7, ZoneAllocator_eebc, ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    ZoneAllocator_pair_const_AstRawString_ptr_i32, ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ZoneAllocator_pair_const_ObjectField_Key, ZoneAllocator_pair_const_OpIndex_BlockIndex,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr, ZoneAllocator_pair_const_ValueNode_ptr_isize,
    ZoneAllocator_pair_const_u32_u32, internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_pair_Phi_ptr_Key, ZoneVector_pair_Variable_OpIndex};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapPolicy_NodeBase_ptr_Snapshot,
    FlatHashMapPolicy_string_HeapEntry_ptr, FlatHashMapPolicy_u32_Snapshot,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    container_internal_map_slot_type_i32_GapMoveTargets_701de, map_slot_type,
    map_slot_type_BasicBlock_ptr_MaybeSnapshot, map_slot_type_BlockIndex_f6c8, map_slot_type_NodeBase_ptr_Snapshot,
    map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_Phi_ptr_2336, map_slot_type_V_String__7626,
    map_slot_type_string_HeapEntry_ptr, map_slot_type_u32_Snapshot,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_10df, raw_hash_map_171c, raw_hash_map_2057, raw_hash_map_23c6,
    raw_hash_map_29b4, raw_hash_map_2dff, raw_hash_map_34be, raw_hash_map_3545, raw_hash_map_408a, raw_hash_map_423c,
    raw_hash_map_53b4, raw_hash_map_5dd3, raw_hash_map_643d, raw_hash_map_6ad4, raw_hash_map_6d01, raw_hash_map_6d5e,
    raw_hash_map_75d1, raw_hash_map_7950, raw_hash_map_7b28, raw_hash_map_7ff4, raw_hash_map_81ac, raw_hash_map_869e,
    raw_hash_map_8a4b, raw_hash_map_9039, raw_hash_map_94c3, raw_hash_map_9532, raw_hash_map_9595, raw_hash_map_9858,
    raw_hash_map_991b, raw_hash_map_a461, raw_hash_map_a4d1, raw_hash_map_b25f, raw_hash_map_b5e4, raw_hash_map_c881,
    raw_hash_map_cab4, raw_hash_map_cd73, raw_hash_map_d2b8, raw_hash_map_d3fc, raw_hash_map_dcfe, raw_hash_map_e356,
    raw_hash_map_e44a, raw_hash_map_e56d, raw_hash_map_f21a, raw_hash_map_f846,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, raw_hash_set_026a, raw_hash_set_0494, raw_hash_set_0494_iterator,
    raw_hash_set_12a2, raw_hash_set_12a2_iterator, raw_hash_set_1302, raw_hash_set_1ad9, raw_hash_set_1bc9,
    raw_hash_set_1bc9_iterator, raw_hash_set_1ec0, raw_hash_set_1ec0_iterator, raw_hash_set_20a8,
    raw_hash_set_20a8_iterator, raw_hash_set_2e8c, raw_hash_set_34eb, raw_hash_set_34eb_iterator, raw_hash_set_3740,
    raw_hash_set_3740_iterator, raw_hash_set_3816, raw_hash_set_3816_iterator, raw_hash_set_49ce,
    raw_hash_set_49ce_iterator, raw_hash_set_4bd7, raw_hash_set_4bd7_iterator, raw_hash_set_4d9d, raw_hash_set_567d,
    raw_hash_set_567d_iterator, raw_hash_set_5795, raw_hash_set_5795_iterator, raw_hash_set_5e65, raw_hash_set_6103,
    raw_hash_set_66dd, raw_hash_set_6822, raw_hash_set_687d, raw_hash_set_6dd8, raw_hash_set_6dd8_iterator,
    raw_hash_set_78a6, raw_hash_set_795e, raw_hash_set_7aac, raw_hash_set_7aac_iterator, raw_hash_set_872d,
    raw_hash_set_872d_iterator, raw_hash_set_8904, raw_hash_set_8a71, raw_hash_set_8a71_iterator, raw_hash_set_8b9b,
    raw_hash_set_8b9b_iterator, raw_hash_set_8d60, raw_hash_set_8f82, raw_hash_set_8f82_iterator, raw_hash_set_9085,
    raw_hash_set_9085_iterator, raw_hash_set_9335, raw_hash_set_9335_iterator, raw_hash_set_9513,
    raw_hash_set_9513_iterator, raw_hash_set_a668, raw_hash_set_a668_iterator, raw_hash_set_acbb, raw_hash_set_b329,
    raw_hash_set_ba4b, raw_hash_set_ba4b_iterator, raw_hash_set_c8d2, raw_hash_set_cc36, raw_hash_set_f401,
    raw_hash_set_f65d, raw_hash_set_fabf, raw_hash_set_fec1, raw_hash_set_fec1_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, Hash_pair_OpIndex_i32};

impl raw_hash_map_a4d1 {
    #[inline]
    pub unsafe fn container_internal_dtor_b5a5b(this: *mut Self) {
        raw_hash_set_cc36::container_internal_dtor_63acf(this as *mut raw_hash_set_cc36);
    }
}

impl raw_hash_map_8a4b {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_AstRawString_ptr_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AstRawString>,
        p3: HashEq_Eq<*const AstRawString>,
        p4: ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ) {
        raw_hash_set_6822::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__c2c1c(
            this as *mut raw_hash_set_6822,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_bbd0c(this: *mut Self) {
        raw_hash_set_6822::container_internal_dtor_03181(this as *mut raw_hash_set_6822);
    }
}

impl raw_hash_map_9595 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_3628_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const Instruction>,
        p3: HashEq_Eq<*const Instruction>,
        p4: ZoneAllocator_3628,
    ) {
        raw_hash_set_026a::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_3628_ref(
            this as *mut raw_hash_set_026a,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

impl raw_hash_map_423c {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_6e76_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AllocateOp>,
        p3: HashEq_Eq<*const AllocateOp>,
        p4: ZoneAllocator_6e76,
    ) {
        raw_hash_set_49ce::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_6e76_ref(
            this as *mut raw_hash_set_49ce,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_06506(this: *mut Self) {
        raw_hash_set_49ce::container_internal_dtor_87cbe(this as *mut raw_hash_set_49ce);
    }

    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace_const_AllocateOp_ptr_0_0(
        this: *mut Self,
        k: *mut *const AllocateOp,
    ) -> pair<raw_hash_set_49ce_iterator, bool> {
        Self::try_emplace_impl_const_AllocateOp_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_1108(this: *mut Self, key: *mut *const AllocateOp) -> *mut *const AllocateOp {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*const AllocateOp, *const AllocateOp>(raw_hash_set_49ce::unchecked_deref(
            Self::try_emplace_const_AllocateOp_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_const_AllocateOp_ptr(
        this: *mut Self,
        k: *mut *const AllocateOp,
    ) -> pair<raw_hash_set_49ce_iterator, bool> {
        let res = raw_hash_set_49ce::container_internal_find_or_prepare_insert_const_AllocateOp_ptr_AllocateOp_ptr_ref_4048_015d5(this as *mut raw_hash_set_49ce, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_49ce::emplace_at_6765(
                this as *mut raw_hash_set_49ce,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *const AllocateOp>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_49ce_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_49ce::non_iterable_iterator_at_slot::<map_slot_type<*const AllocateOp, *const AllocateOp>>(
                this as *mut raw_hash_set_49ce,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_a461 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_AllocateOp_ptr_u32_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AllocateOp>,
        p3: HashEq_Eq<*const AllocateOp>,
        p4: ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    ) {
        raw_hash_set_9335::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__78815(
            this as *mut raw_hash_set_9335,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_c1da0(this: *mut Self) {
        raw_hash_set_9335::container_internal_dtor_d47bf(this as *mut raw_hash_set_9335);
    }

    #[inline]
    pub unsafe fn try_emplace_AllocateOp_ptr_ref_0_0(
        this: *mut Self,
        k: *mut *const AllocateOp,
    ) -> pair<raw_hash_set_9335_iterator, bool> {
        Self::try_emplace_impl_AllocateOp_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_5072(this: *mut Self, key: *mut *const AllocateOp) -> *mut u32 {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*const AllocateOp, u32>(raw_hash_set_9335::unchecked_deref(
            Self::try_emplace_AllocateOp_ptr_ref_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_AllocateOp_ptr_ref(
        this: *mut Self,
        k: *mut *const AllocateOp,
    ) -> pair<raw_hash_set_9335_iterator, bool> {
        let res = raw_hash_set_9335::container_internal_find_or_prepare_insert_const_AllocateOp_ptr_AllocateOp_ptr_ref_4048_03764(this as *mut raw_hash_set_9335, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_9335::emplace_at_7d2f(
                this as *mut raw_hash_set_9335,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *const AllocateOp>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_9335_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_9335::non_iterable_iterator_at_slot::<map_slot_type<*const AllocateOp, u32>>(
                this as *mut raw_hash_set_9335,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_6d01 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_4cc7_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const BasicBlock>,
        p3: HashEq_Eq<*const BasicBlock>,
        p4: ZoneAllocator_4cc7,
    ) {
        raw_hash_set_5795::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_4cc7_ref(
            this as *mut raw_hash_set_5795,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_97ba4(this: *mut Self) {
        raw_hash_set_5795::container_internal_dtor_74571(this as *mut raw_hash_set_5795);
    }

    #[inline]
    pub unsafe fn insert_or_assign_8eab(
        this: *mut Self,
        k: *mut *const BasicBlock,
        v: *mut *const BasicBlock,
    ) -> pair<raw_hash_set_5795_iterator, bool> {
        Self::insert_or_assign_impl_bd95(this, k, v)
    }

    #[inline]
    pub unsafe fn try_emplace_94b5(
        this: *mut Self,
        k: *mut *const BasicBlock,
        args: *mut *const BasicBlock,
    ) -> pair<raw_hash_set_5795_iterator, bool> {
        Self::try_emplace_impl_071e(this, k, args)
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_bd95(
        this: *mut Self,
        k: *mut *const BasicBlock,
        v: *mut *const BasicBlock,
    ) -> pair<raw_hash_set_5795_iterator, bool> {
        let res = raw_hash_set_5795::find_or_prepare_insert_const_BasicBlock_ptr(this as *mut raw_hash_set_5795, k);
        if res.second {
            raw_hash_set_5795::emplace_at_T(this as *mut raw_hash_set_5795, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*const BasicBlock, *const BasicBlock>(FlatHashMapPolicy::<
                *const BasicBlock,
                *const BasicBlock,
            >::element(res.first)) = *v;
        }
        pair::<raw_hash_set_5795_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_5795::non_iterable_iterator_at_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(
                this as *mut raw_hash_set_5795,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_071e(
        this: *mut Self,
        k: *mut *const BasicBlock,
        args: *mut *const BasicBlock,
    ) -> pair<raw_hash_set_5795_iterator, bool> {
        let res = raw_hash_set_5795::find_or_prepare_insert_const_BasicBlock_ptr(this as *mut raw_hash_set_5795, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            raw_hash_set_5795::emplace_at_T(this as *mut raw_hash_set_5795, res.first, k, args);
        }
        pair::<raw_hash_set_5795_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_5795::non_iterable_iterator_at_slot::<map_slot_type<*const BasicBlock, *const BasicBlock>>(
                this as *mut raw_hash_set_5795,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_75d1 {
    #[inline]
    pub unsafe fn container_internal_dtor_fbb87(this: *mut Self) {
        raw_hash_set_8a71::container_internal_dtor_f139a(this as *mut raw_hash_set_8a71);
    }

    #[inline]
    pub unsafe fn try_emplace_const_NodeBase_ptr_0_0(
        this: *mut Self,
        k: *const *const NodeBase,
    ) -> pair<raw_hash_set_8a71_iterator, bool> {
        Self::try_emplace_impl_NodeBase_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_c341(this: *mut Self, key: *const *const NodeBase) -> *mut MaglevGraphLabeller_NodeInfo {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*const NodeBase, MaglevGraphLabeller_NodeInfo>(
            raw_hash_set_8a71::unchecked_deref(Self::try_emplace_const_NodeBase_ptr_0_0(this, key).first),
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_NodeBase_ptr_ref(
        this: *mut Self,
        k: *const *const NodeBase,
    ) -> pair<raw_hash_set_8a71_iterator, bool> {
        let res = raw_hash_set_8a71::find_or_prepare_insert_const_NodeBase_ptr(this as *mut raw_hash_set_8a71, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_8a71::emplace_at_692b(
                this as *mut raw_hash_set_8a71,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *const NodeBase>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_8a71_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_8a71::non_iterable_iterator_at_slot::<
                map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
            >(this as *mut raw_hash_set_8a71, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_d2b8 {
    #[inline]
    pub unsafe fn new_raw_hash_map_d2b8_ref(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set_1302::new_raw_hash_set_1302_ref(p1 as *mut raw_hash_set_1302),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn container_internal_dtor_8ba5b(this: *mut Self) {
        raw_hash_set_1302::container_internal_dtor_1004b(this as *mut raw_hash_set_1302);
    }
}

impl raw_hash_map_cab4 {
    #[inline]
    pub unsafe fn ctor_Hash_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<i32>,
        p3: __Cr_equal_to_7c429<i32>,
        p4: ZoneAllocator<pair_const_i32_9ae8>,
    ) {
        raw_hash_set_78a6::ctor_usize_Hash_i32_ref_equal_to_i32_ref_ZoneAllocat(
            this as *mut raw_hash_set_78a6,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_08271(this: *mut Self) {
        raw_hash_set_78a6::container_internal_dtor_23891(this as *mut raw_hash_set_78a6);
    }
}

impl container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d> {
    #[inline]
    pub unsafe fn container_internal_dtor_3c8ad(this: *mut Self) {
        container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::container_internal_dtor_9ff96(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_32590(
        this: *mut Self,
        k: *const i32,
    ) -> __Cr_pair_iterator_bool_b5084 {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_96c80(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_6f32(
        this: *mut Self,
        key: *const i32,
    ) -> *mut ParallelMoveResolver_GapMoveTargets<Register> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, ParallelMoveResolver_GapMoveTargets<Register>>(container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::unchecked_deref(Self::container_internal_try_emplace_i32_0_0_i32_ref_257_32590(this, key).first))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_96c80(
        this: *mut Self,
        k: *const i32,
    ) -> __Cr_pair_iterator_bool_b5084 {
        let res = container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::container_internal_find_or_prepare_insert_i32_i32_ref_4048_e565f(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::emplace_at_map_slot_type_i32_GapMoveTargets_ptr(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>, res.first, piecewise_construct_.p(), &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k), &mut forward_as_tuple());
        }
        __Cr_pair_iterator_bool_b5084::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::non_iterable_iterator_at_slot::<container_internal_map_slot_type_i32_GapMoveTargets_701de>(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>, res.first), res.second)
    }
}

impl raw_hash_map_643d {
    #[inline]
    pub unsafe fn container_internal_dtor_c936e(this: *mut Self) {
        raw_hash_set_7aac::container_internal_dtor_dd0a6(this as *mut raw_hash_set_7aac);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_606d4(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_7aac_iterator, bool> {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_39c4d(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_428d(
        this: *mut Self,
        key: *const i32,
    ) -> *mut ParallelMoveResolver_Register_1_GapMoveTargets {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>(
            raw_hash_set_7aac::unchecked_deref(
                Self::container_internal_try_emplace_i32_0_0_i32_ref_257_606d4(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_39c4d(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_7aac_iterator, bool> {
        let res = raw_hash_set_7aac::container_internal_find_or_prepare_insert_i32_i32_ref_4048_3f6b9(
            this as *mut raw_hash_set_7aac,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_7aac::emplace_at_0dfc(
                this as *mut raw_hash_set_7aac,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_7aac_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_7aac::non_iterable_iterator_at_slot::<
                map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
            >(this as *mut raw_hash_set_7aac, res.first),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4> {
    #[inline]
    pub unsafe fn container_internal_dtor_a19f5(this: *mut Self) {
        container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::container_internal_dtor_9183c(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_7f6ae(
        this: *mut Self,
        k: *const i32,
    ) -> __Cr_pair_iterator_bool_3d1f8 {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_9ba4d(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_e562(
        this: *mut Self,
        key: *const i32,
    ) -> *mut ParallelMoveResolver_GapMoveTargets<XMMRegister> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>(container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::unchecked_deref(Self::container_internal_try_emplace_i32_0_0_i32_ref_257_7f6ae(this, key).first))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_9ba4d(
        this: *mut Self,
        k: *const i32,
    ) -> __Cr_pair_iterator_bool_3d1f8 {
        let res = container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::container_internal_find_or_prepare_insert_i32_i32_ref_4048_6a60c(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::emplace_at_map_slot_type_i32_GapMoveTargets_ptr(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>, res.first, piecewise_construct_.p(), &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(k), &mut forward_as_tuple());
        }
        __Cr_pair_iterator_bool_3d1f8::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::non_iterable_iterator_at_slot::<container_internal_map_slot_type_i32_GapMoveTargets_5722a>(this as *mut container_internal_raw_hash_set_60269<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>, res.first), res.second)
    }
}

impl raw_hash_map_e356 {
    #[inline]
    pub unsafe fn ctor_Hash_pair_OpIndex_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash_pair_OpIndex_i32,
        p3: equal_to_pair_OpIndex_i32,
        p4: ZoneAllocator<pair_1028>,
    ) {
        raw_hash_set_8904::ctor_usize_Hash_pair_OpIndex_i32_ref_equal_to_pair_O(
            this as *mut raw_hash_set_8904,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_bf363(this: *mut Self) {
        raw_hash_set_8904::container_internal_dtor_143ed(this as *mut raw_hash_set_8904);
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_HeapEntry_ptr> {
    #[inline]
    pub unsafe fn container_internal_dtor_214e1(this: *mut Self) {
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_HeapEntry_ptr>::container_internal_dtor_90b10(
            this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_HeapEntry_ptr>,
        );
    }

    #[inline]
    pub unsafe fn try_emplace_const_i8_ptr_0_0(this: *mut Self, k: *const *const i8) -> __Cr_pair_iterator_bool_6f695 {
        Self::try_emplace_impl_i8_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn op_index_const_i8_ptr_f9cf(this: *mut Self, key: *const *const i8) -> *mut *mut HeapEntry {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<basic_string<i8>, *mut HeapEntry>(container_internal_raw_hash_set_60269::<
            FlatHashMapPolicy_string_HeapEntry_ptr,
        >::unchecked_deref(
            Self::try_emplace_const_i8_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_i8_ptr_ref(this: *mut Self, k: *const *const i8) -> __Cr_pair_iterator_bool_6f695 {
        let res = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_HeapEntry_ptr>::find_or_prepare_insert_const_i8_ptr(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_HeapEntry_ptr>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_HeapEntry_ptr>::emplace_at_i8_ptr_ref_HeapEntry_ptr(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_HeapEntry_ptr>, res.first, k, &mut std::ptr::null_mut::<HeapEntry>());
        }
        __Cr_pair_iterator_bool_6f695::__Cr_new_T_T_155_a811d(container_internal_raw_hash_set_60269::<FlatHashMapPolicy_string_HeapEntry_ptr>::non_iterable_iterator_at_slot::<map_slot_type_string_HeapEntry_ptr>(this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_string_HeapEntry_ptr>, res.first), res.second)
    }
}

impl raw_hash_map_171c {
    #[inline]
    pub unsafe fn ctor_Hash_u32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<u32>,
        p3: __Cr_equal_to_7c429<u32>,
        p4: ZoneAllocator_pair_const_u32_u32,
    ) {
        raw_hash_set_c8d2::container_internal_ctor_usize_Hash_u32_ref_equal_to_u32_ref_ZoneAllocat_6a667(
            this as *mut raw_hash_set_c8d2,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_ba81b(this: *mut Self) {
        raw_hash_set_c8d2::container_internal_dtor_0fb20(this as *mut raw_hash_set_c8d2);
    }
}

impl raw_hash_map_f21a {
    #[inline]
    pub unsafe fn container_internal_dtor_47073(this: *mut Self) {
        raw_hash_set_1ad9::container_internal_dtor_6f184(this as *mut raw_hash_set_1ad9);
    }
}

impl raw_hash_map_e56d {
    #[inline]
    pub unsafe fn op_assign_raw_hash_map_e56d_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_set_6dd8::op_assign_raw_hash_set_6dd8_ref(
            this as *mut raw_hash_set_6dd8,
            p1 as *mut raw_hash_set_6dd8,
        );
        this
    }

    #[inline]
    pub unsafe fn container_internal_dtor_02ea2(this: *mut Self) {
        raw_hash_set_6dd8::container_internal_dtor_05652(this as *mut raw_hash_set_6dd8);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_Isolate_ptr_0_0_Isolate_ptr_ref_257_1eab8(
        this: *mut Self,
        k: *const *mut Isolate,
    ) -> pair<raw_hash_set_6dd8_iterator, bool> {
        Self::container_internal_try_emplace_impl_Isolate_ptr_ref_Isolate_ptr_ref_378_929f5(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Isolate_ptr_5153(
        this: *mut Self,
        key: *const *mut Isolate,
    ) -> *mut vector_PooledVirtualMemory {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Isolate, vector_PooledVirtualMemory>(raw_hash_set_6dd8::unchecked_deref(
            Self::container_internal_try_emplace_Isolate_ptr_0_0_Isolate_ptr_ref_257_1eab8(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Isolate_ptr_ref_Isolate_ptr_ref_378_929f5(
        this: *mut Self,
        k: *const *mut Isolate,
    ) -> pair<raw_hash_set_6dd8_iterator, bool> {
        let res = raw_hash_set_6dd8::container_internal_find_or_prepare_insert_Isolate_ptr_Isolate_ptr_ref_4048_14a85(
            this as *mut raw_hash_set_6dd8,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_6dd8::emplace_at_piecewise_construct_t_ref(
                this as *mut raw_hash_set_6dd8,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_6dd8_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_6dd8::non_iterable_iterator_at_slot::<map_slot_type<*mut Isolate, vector_PooledVirtualMemory>>(
                this as *mut raw_hash_set_6dd8,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_94c3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_set_1bc9::op_assign(this as *mut raw_hash_set_1bc9, p1 as *mut raw_hash_set_1bc9);
        this
    }

    #[inline]
    pub unsafe fn container_internal_dtor_6fee4(this: *mut Self) {
        raw_hash_set_1bc9::container_internal_dtor_8f228(this as *mut raw_hash_set_1bc9);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_Isolate_ptr_0_0_Isolate_ptr_ref_257_d8f4a(
        this: *mut Self,
        k: *const *mut Isolate,
    ) -> pair<raw_hash_set_1bc9_iterator, bool> {
        Self::container_internal_try_emplace_impl_Isolate_ptr_ref_Isolate_ptr_ref_378_1f0dc(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Isolate_ptr_d94a(this: *mut Self, key: *const *mut Isolate) -> *mut vector_PooledPage {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Isolate, vector_PooledPage>(raw_hash_set_1bc9::unchecked_deref(
            Self::container_internal_try_emplace_Isolate_ptr_0_0_Isolate_ptr_ref_257_d8f4a(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Isolate_ptr_ref_Isolate_ptr_ref_378_1f0dc(
        this: *mut Self,
        k: *const *mut Isolate,
    ) -> pair<raw_hash_set_1bc9_iterator, bool> {
        let res = raw_hash_set_1bc9::container_internal_find_or_prepare_insert_Isolate_ptr_Isolate_ptr_ref_4048_0ef3a(
            this as *mut raw_hash_set_1bc9,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_1bc9::emplace_at_piecewise_construct_t_ref(
                this as *mut raw_hash_set_1bc9,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_1bc9_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_1bc9::non_iterable_iterator_at_slot::<map_slot_type<*mut Isolate, vector_PooledPage>>(
                this as *mut raw_hash_set_1bc9,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_10df {
    #[inline]
    pub unsafe fn container_internal_dtor_b0861(this: *mut Self) {
        raw_hash_set_2e8c::container_internal_dtor_f6e37(this as *mut raw_hash_set_2e8c);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map_d8b2 {
    pub base: raw_hash_set_3740,
}

impl raw_hash_map_d8b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        raw_hash_set_3740::container_internal_dtor_68092(this as *mut raw_hash_set_3740);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: raw_hash_set_3740::container_internal_new_9cf7c() } }

    #[inline]
    pub unsafe fn try_emplace_Tagged_HeapObject_0_0(
        this: *mut Self,
        k: *const Tagged_HeapObject,
    ) -> pair<raw_hash_set_3740_iterator, bool> {
        Self::try_emplace_impl_Tagged_HeapObject_ref(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_Tagged_HeapObject_ref(
        this: *mut Self,
        k: *const Tagged_HeapObject,
    ) -> pair<raw_hash_set_3740_iterator, bool> {
        let res = raw_hash_set_3740::find_or_prepare_insert_Tagged_HeapObject(this as *mut raw_hash_set_3740, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_3740::emplace_at_f63d(
                this as *mut raw_hash_set_3740,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Tagged_HeapObject>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_3740_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_3740::non_iterable_iterator_at_slot::<
                map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
            >(this as *mut raw_hash_set_3740, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_dcfe {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_Block_ptr_BlockPhis_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Block>,
        p3: HashEq_Eq<*mut Block>,
        p4: ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ) {
        raw_hash_set_8d60::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__2ad89(
            this as *mut raw_hash_set_8d60,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_de4c9(this: *mut Self) {
        raw_hash_set_8d60::container_internal_dtor_f8ec1(this as *mut raw_hash_set_8d60);
    }
}

impl raw_hash_map_b5e4 {
    #[inline]
    pub unsafe fn ctor_Hash_BlockIndex_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<BlockIndex>,
        p3: __Cr_equal_to_7c429<BlockIndex>,
        p4: ZoneAllocator<pair_const_BlockIndex_035c>,
    ) {
        raw_hash_set_567d::ctor_usize_Hash_BlockIndex_ref_equal_to_BlockIndex_r(
            this as *mut raw_hash_set_567d,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_50186(this: *mut Self) {
        raw_hash_set_567d::container_internal_dtor_93257(this as *mut raw_hash_set_567d);
    }

    #[inline]
    pub unsafe fn try_emplace_BlockIndex_0_0(
        this: *mut Self,
        k: *mut BlockIndex,
    ) -> pair<raw_hash_set_567d_iterator, bool> {
        Self::try_emplace_impl_BlockIndex(this, k)
    }

    #[inline]
    pub unsafe fn op_index_BlockIndex_44fc(
        this: *mut Self,
        key: *mut BlockIndex,
    ) -> *mut __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<
            BlockIndex,
            __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>,
        >(raw_hash_set_567d::unchecked_deref(Self::try_emplace_BlockIndex_0_0(this, key).first))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_BlockIndex(
        this: *mut Self,
        k: *mut BlockIndex,
    ) -> pair<raw_hash_set_567d_iterator, bool> {
        let res = raw_hash_set_567d::find_or_prepare_insert_BlockIndex(this as *mut raw_hash_set_567d, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_567d::emplace_at_545c(
                this as *mut raw_hash_set_567d,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut BlockIndex>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_567d_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_567d::non_iterable_iterator_at_slot::<map_slot_type_BlockIndex_f6c8>(
                this as *mut raw_hash_set_567d,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_53b4 {
    #[inline]
    pub unsafe fn ctor_Hash_MemoryAddress_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<MemoryAddress>,
        p3: __Cr_equal_to_7c429<MemoryAddress>,
        p4: ZoneAllocator_93c7,
    ) {
        raw_hash_set_795e::ctor_usize_Hash_MemoryAddress_ref_equal_to_MemoryAdd(
            this as *mut raw_hash_set_795e,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_41666(this: *mut Self) {
        raw_hash_set_795e::container_internal_dtor_9baaf(this as *mut raw_hash_set_795e);
    }
}

impl raw_hash_map_7ff4 {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_a7677(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
    ) {
        raw_hash_set_fec1::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_4f0bb(
            this as *mut raw_hash_set_fec1,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_3d86b(this: *mut Self) {
        raw_hash_set_fec1::container_internal_dtor_6afdb(this as *mut raw_hash_set_fec1);
    }

    #[inline]
    pub unsafe fn try_emplace_OpIndex_0_Zone_ptr_ref_0(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<raw_hash_set_fec1_iterator, bool> {
        Self::try_emplace_impl_OpIndex_ref_Zone_ptr_ref(this, k, args)
    }

    #[inline]
    pub unsafe fn at_OpIndex_8bc1(this: *mut Self, key: *const OpIndex) -> *mut ZoneVector<OpIndex> {
        let it = raw_hash_set_fec1::find_OpIndex_ref_3509(this as *mut raw_hash_set_fec1, key);
        if raw_hash_set_fec1::unchecked_equals(
            it,
            raw_hash_set_fec1::end::<map_slot_type_OpIndex_ZoneVector_OpIndex>(this as *mut raw_hash_set_fec1),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<OpIndex, ZoneVector<OpIndex>>(raw_hash_set_fec1::unchecked_deref(it))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_OpIndex_ref_Zone_ptr_ref(
        this: *mut Self,
        k: *const OpIndex,
        args: *mut *mut Zone,
    ) -> pair<raw_hash_set_fec1_iterator, bool> {
        let res = raw_hash_set_fec1::container_internal_find_or_prepare_insert_OpIndex_OpIndex_ref_4048_9f057(
            this as *mut raw_hash_set_fec1,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            raw_hash_set_fec1::emplace_at_OpIndex_ref_Zone_ptr_ref(this as *mut raw_hash_set_fec1, res.first, k, args);
        }
        pair::<raw_hash_set_fec1_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_fec1::non_iterable_iterator_at_slot::<map_slot_type_OpIndex_ZoneVector_OpIndex>(
                this as *mut raw_hash_set_fec1,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_5dd3 {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_9ca33(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    ) {
        raw_hash_set_5e65::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_385dc(
            this as *mut raw_hash_set_5e65,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_4bc59(this: *mut Self) {
        raw_hash_set_5e65::container_internal_dtor_716bc(this as *mut raw_hash_set_5e65);
    }
}

impl raw_hash_map_6d5e {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_set_8f82::op_assign(this as *mut raw_hash_set_8f82, p1 as *mut raw_hash_set_8f82);
        this
    }

    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_set_8f82::new::<map_slot_type<OpIndex, BlockIndex>>(p1 as *mut raw_hash_set_8f82),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_b8bcc(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator_pair_const_OpIndex_BlockIndex,
    ) {
        raw_hash_set_8f82::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_d6354(
            this as *mut raw_hash_set_8f82,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_b24bc(this: *mut Self) {
        raw_hash_set_8f82::container_internal_dtor_5ab57(this as *mut raw_hash_set_8f82);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_OpIndex_0_0_OpIndex_ref_257_37817(
        this: *mut Self,
        k: *const OpIndex,
    ) -> pair<raw_hash_set_8f82_iterator, bool> {
        Self::container_internal_try_emplace_impl_OpIndex_ref_OpIndex_ref_378_d70d4(this, k)
    }

    #[inline]
    pub unsafe fn op_index_OpIndex_aae0(this: *mut Self, key: *const OpIndex) -> *mut BlockIndex {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<OpIndex, BlockIndex>(raw_hash_set_8f82::unchecked_deref(
            Self::container_internal_try_emplace_OpIndex_0_0_OpIndex_ref_257_37817(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_OpIndex_ref_OpIndex_ref_378_d70d4(
        this: *mut Self,
        k: *const OpIndex,
    ) -> pair<raw_hash_set_8f82_iterator, bool> {
        let res = raw_hash_set_8f82::container_internal_find_or_prepare_insert_OpIndex_OpIndex_ref_4048_c30c6(
            this as *mut raw_hash_set_8f82,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_8f82::emplace_at_03b4(
                this as *mut raw_hash_set_8f82,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_8f82_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_8f82::non_iterable_iterator_at_slot::<map_slot_type<OpIndex, BlockIndex>>(
                this as *mut raw_hash_set_8f82,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_6ad4 {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_69915(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_22af>,
    ) {
        raw_hash_set_f65d::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_1b166(
            this as *mut raw_hash_set_f65d,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_e180a(this: *mut Self) {
        raw_hash_set_f65d::container_internal_dtor_2a30e(this as *mut raw_hash_set_f65d);
    }
}

impl raw_hash_map_e44a {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_08921(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_0ba2>,
    ) {
        raw_hash_set_6103::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_e8f12(
            this as *mut raw_hash_set_6103,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_3d1b2(this: *mut Self) {
        raw_hash_set_6103::container_internal_dtor_e36ed(this as *mut raw_hash_set_6103);
    }
}

impl raw_hash_map_23c6 {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_e1003(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_54da>,
    ) {
        raw_hash_set_66dd::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_80cd8(
            this as *mut raw_hash_set_66dd,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_3b473(this: *mut Self) {
        raw_hash_set_66dd::container_internal_dtor_fb23f(this as *mut raw_hash_set_66dd);
    }
}

impl raw_hash_map_3545 {
    #[inline]
    pub unsafe fn container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_ea13a(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator_3338,
    ) {
        raw_hash_set_12a2::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_41597(
            this as *mut raw_hash_set_12a2,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_dc12c(this: *mut Self) {
        raw_hash_set_12a2::container_internal_dtor_1147e(this as *mut raw_hash_set_12a2);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_OpIndex_0_0_OpIndex_ref_257_edb13(
        this: *mut Self,
        k: *const OpIndex,
    ) -> pair<raw_hash_set_12a2_iterator, bool> {
        Self::container_internal_try_emplace_impl_OpIndex_ref_OpIndex_ref_378_0cb31(this, k)
    }

    #[inline]
    pub unsafe fn op_index_OpIndex_bbc3(
        this: *mut Self,
        key: *const OpIndex,
    ) -> *mut *mut StringEscapeAnalysisReducer_6c3f_Deduplicator {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>(
            raw_hash_set_12a2::unchecked_deref(
                Self::container_internal_try_emplace_OpIndex_0_0_OpIndex_ref_257_edb13(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_OpIndex_ref_OpIndex_ref_378_0cb31(
        this: *mut Self,
        k: *const OpIndex,
    ) -> pair<raw_hash_set_12a2_iterator, bool> {
        let res = raw_hash_set_12a2::container_internal_find_or_prepare_insert_OpIndex_OpIndex_ref_4048_6b531(
            this as *mut raw_hash_set_12a2,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_12a2::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_ce0d7(
                this as *mut raw_hash_set_12a2,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_12a2_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_12a2::non_iterable_iterator_at_slot::<
                map_slot_type<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>,
            >(this as *mut raw_hash_set_12a2, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_f846 {
    #[inline]
    pub unsafe fn ctor_Hash_V_String__ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<V<String_>>,
        p3: __Cr_equal_to_7c429<V<String_>>,
        p4: ZoneAllocator<pair_const_V_String__c781>,
    ) {
        raw_hash_set_4d9d::ctor_usize_Hash_V_String__ref_equal_to_V_String__ref(
            this as *mut raw_hash_set_4d9d,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_ff97e(this: *mut Self) {
        raw_hash_set_4d9d::container_internal_dtor_f93de(this as *mut raw_hash_set_4d9d);
    }

    #[inline]
    pub unsafe fn at_V_String__e272(
        this: *mut Self,
        key: *const V<String_>,
    ) -> *mut pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>
    {
        let it = raw_hash_set_4d9d::find_V_String_(this as *mut raw_hash_set_4d9d, key);
        if raw_hash_set_4d9d::unchecked_equals(
            it,
            raw_hash_set_4d9d::end::<map_slot_type_V_String__7626>(this as *mut raw_hash_set_4d9d),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<
            V<String_>,
            pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
        >(raw_hash_set_4d9d::unchecked_deref(it))
    }
}

impl raw_hash_map_7950 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_7189_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator_7189,
    ) {
        raw_hash_set_ba4b::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_7189_ref(
            this as *mut raw_hash_set_ba4b,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_e132c(this: *mut Self) {
        raw_hash_set_ba4b::container_internal_dtor_5c3f2(this as *mut raw_hash_set_ba4b);
    }

    #[inline]
    pub unsafe fn try_emplace_fc40(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<raw_hash_set_ba4b_iterator, bool> {
        Self::try_emplace_impl_BasicBlock_ptr_ref_mutrtcvoid(this, k, args)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_BasicBlock_ptr_ref_mutrtcvoid(
        this: *mut Self,
        k: *mut *mut BasicBlock,
        args: *mut *mut rt::c_void,
    ) -> pair<raw_hash_set_ba4b_iterator, bool> {
        let res =
            raw_hash_set_ba4b::container_internal_find_or_prepare_insert_BasicBlock_ptr_BasicBlock_ptr_ref_4048_71d89(
                this as *mut raw_hash_set_ba4b,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            raw_hash_set_ba4b::emplace_at_BasicBlock_ptr_ref_mutrtcvoid(
                this as *mut raw_hash_set_ba4b,
                res.first,
                k,
                args,
            );
        }
        pair::<raw_hash_set_ba4b_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_ba4b::non_iterable_iterator_at_slot::<
                map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
            >(this as *mut raw_hash_set_ba4b, res.first),
            res.second,
        )
    }
}

impl raw_hash_map_c881 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_941c_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
    ) {
        raw_hash_set_0494::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_941c_ref(
            this as *mut raw_hash_set_0494,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_5dd36(this: *mut Self) {
        raw_hash_set_0494::container_internal_dtor_6658e(this as *mut raw_hash_set_0494);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_BasicBlock_ptr_ref_0_0_BasicBlock_ptr_ref_236_672c0(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_0494_iterator, bool> {
        Self::container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_7441f(this, k)
    }

    #[inline]
    pub unsafe fn op_index_4f73(
        this: *mut Self,
        key: *mut *mut BasicBlock,
    ) -> *mut SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_0494::unchecked_deref(
                Self::container_internal_try_emplace_BasicBlock_ptr_ref_0_0_BasicBlock_ptr_ref_236_672c0(this, key)
                    .first,
            ),
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_7441f(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_0494_iterator, bool> {
        let res =
            raw_hash_set_0494::container_internal_find_or_prepare_insert_BasicBlock_ptr_BasicBlock_ptr_ref_4048_b3088(
                this as *mut raw_hash_set_0494,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_0494::emplace_at_0016(
                this as *mut raw_hash_set_0494,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut BasicBlock>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_0494_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_0494::non_iterable_iterator_at_slot::<map_slot_type_BasicBlock_ptr_MaybeSnapshot>(
                this as *mut raw_hash_set_0494,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_9858 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_5449_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator_5449,
    ) {
        raw_hash_set_1ec0::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_5449_ref(
            this as *mut raw_hash_set_1ec0,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_2ec73(this: *mut Self) {
        raw_hash_set_1ec0::container_internal_dtor_f78c6(this as *mut raw_hash_set_1ec0);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_BasicBlock_ptr_ref_0_0_BasicBlock_ptr_ref_236_56ec3(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        Self::container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_de36e(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_BasicBlock_ptr_0_0(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        Self::try_emplace_impl_BasicBlock_ptr(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_BasicBlock_ptr_0_0_257(
        this: *mut Self,
        k: *const *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        Self::container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_7171c(this, k)
    }

    #[inline]
    pub unsafe fn op_index_23dd(this: *mut Self, key: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut BasicBlock, *mut BasicBlock>(raw_hash_set_1ec0::unchecked_deref(
            Self::container_internal_try_emplace_BasicBlock_ptr_ref_0_0_BasicBlock_ptr_ref_236_56ec3(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn op_index_BasicBlock_ptr_6d9a(this: *mut Self, key: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut BasicBlock, *mut BasicBlock>(raw_hash_set_1ec0::unchecked_deref(
            Self::try_emplace_BasicBlock_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn op_index_BasicBlock_ptr_5c63(this: *mut Self, key: *const *mut BasicBlock) -> *mut *mut BasicBlock {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut BasicBlock, *mut BasicBlock>(raw_hash_set_1ec0::unchecked_deref(
            Self::try_emplace_BasicBlock_ptr_0_0_257(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_de36e(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        let res =
            raw_hash_set_1ec0::container_internal_find_or_prepare_insert_BasicBlock_ptr_BasicBlock_ptr_ref_4048_ee356(
                this as *mut raw_hash_set_1ec0,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_1ec0::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_1ec0,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut BasicBlock>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_1ec0_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_1ec0::non_iterable_iterator_at_slot::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                this as *mut raw_hash_set_1ec0,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_BasicBlock_ptr(
        this: *mut Self,
        k: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        let res =
            raw_hash_set_1ec0::container_internal_find_or_prepare_insert_BasicBlock_ptr_BasicBlock_ptr_ref_4048_ee356(
                this as *mut raw_hash_set_1ec0,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_1ec0::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_1ec0,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut BasicBlock>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_1ec0_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_1ec0::non_iterable_iterator_at_slot::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                this as *mut raw_hash_set_1ec0,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_BasicBlock_ptr_ref_BasicBlock_ptr_ref_378_7171c(
        this: *mut Self,
        k: *const *mut BasicBlock,
    ) -> pair<raw_hash_set_1ec0_iterator, bool> {
        let res =
            raw_hash_set_1ec0::container_internal_find_or_prepare_insert_BasicBlock_ptr_BasicBlock_ptr_ref_4048_ee356(
                this as *mut raw_hash_set_1ec0,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_1ec0::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_ce0d7(
                this as *mut raw_hash_set_1ec0,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut BasicBlock>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_1ec0_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_1ec0::non_iterable_iterator_at_slot::<map_slot_type<*mut BasicBlock, *mut BasicBlock>>(
                this as *mut raw_hash_set_1ec0,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_cd73 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_de54_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut DeoptFrame>,
        p3: HashEq_Eq<*mut DeoptFrame>,
        p4: ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
    ) {
        raw_hash_set_687d::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_de54_ref(
            this as *mut raw_hash_set_687d,
            p1,
            p2,
            p3,
            p4,
        );
    }
}

impl raw_hash_map_2dff {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_eebc_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut InlinedAllocation>,
        p3: HashEq_Eq<*mut InlinedAllocation>,
        p4: ZoneAllocator_eebc,
    ) {
        raw_hash_set_9513::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_eebc_ref(
            this as *mut raw_hash_set_9513,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_d00a0(this: *mut Self) {
        raw_hash_set_9513::container_internal_dtor_591b5(this as *mut raw_hash_set_9513);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_InlinedAllocation_ptr_ref_0_0_InlinedAllocation_ptr_ref_236_ab6fb(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
    ) -> pair<raw_hash_set_9513_iterator, bool> {
        Self::container_internal_try_emplace_impl_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_378_eadda(this, k)
    }

    #[inline]
    pub unsafe fn op_index_cdff(this: *mut Self, key: *mut *mut InlinedAllocation) -> *mut *mut BasicBlock {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut InlinedAllocation, *mut BasicBlock>(raw_hash_set_9513::unchecked_deref(
            Self::container_internal_try_emplace_InlinedAllocation_ptr_ref_0_0_InlinedAllocation_ptr_ref_236_ab6fb(
                this, key,
            )
            .first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_378_eadda(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
    ) -> pair<raw_hash_set_9513_iterator, bool> {
        let res = raw_hash_set_9513::container_internal_find_or_prepare_insert_InlinedAllocation_ptr_InlinedAllocation_ptr_ref_4048_0c560(this as *mut raw_hash_set_9513, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_9513::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_9513,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut InlinedAllocation>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_9513_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_9513::non_iterable_iterator_at_slot::<map_slot_type<*mut InlinedAllocation, *mut BasicBlock>>(
                this as *mut raw_hash_set_9513,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_7b28 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut InlinedAllocation>,
        p3: HashEq_Eq<*mut InlinedAllocation>,
        p4: ZoneAllocator_1b93,
    ) {
        raw_hash_set_872d::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_1b93_ref(
            this as *mut raw_hash_set_872d,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_f25c6(this: *mut Self) {
        raw_hash_set_872d::container_internal_dtor_fee55(this as *mut raw_hash_set_872d);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_InlinedAllocation_ptr_ref_0_0_InlinedAllocation_ptr_ref_236_084b6(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
    ) -> pair<raw_hash_set_872d_iterator, bool> {
        Self::container_internal_try_emplace_impl_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_378_bf0aa(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_d65d(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
        args: *mut CandidateStatus,
    ) -> pair<raw_hash_set_872d_iterator, bool> {
        Self::try_emplace_impl_a379(this, k, args)
    }

    #[inline]
    pub unsafe fn op_index_5059(this: *mut Self, key: *mut *mut InlinedAllocation) -> *mut CandidateStatus {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut InlinedAllocation, CandidateStatus>(raw_hash_set_872d::unchecked_deref(
            Self::container_internal_try_emplace_InlinedAllocation_ptr_ref_0_0_InlinedAllocation_ptr_ref_236_084b6(
                this, key,
            )
            .first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_a379(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
        args: *mut CandidateStatus,
    ) -> pair<raw_hash_set_872d_iterator, bool> {
        let res = raw_hash_set_872d::container_internal_find_or_prepare_insert_InlinedAllocation_ptr_InlinedAllocation_ptr_ref_4048_14d81(this as *mut raw_hash_set_872d, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            raw_hash_set_872d::emplace_at_T(this as *mut raw_hash_set_872d, res.first, k, args);
        }
        pair::<raw_hash_set_872d_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_872d::non_iterable_iterator_at_slot::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>(
                this as *mut raw_hash_set_872d,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_InlinedAllocation_ptr_ref_InlinedAllocation_ptr_ref_378_bf0aa(
        this: *mut Self,
        k: *mut *mut InlinedAllocation,
    ) -> pair<raw_hash_set_872d_iterator, bool> {
        let res = raw_hash_set_872d::container_internal_find_or_prepare_insert_InlinedAllocation_ptr_InlinedAllocation_ptr_ref_4048_14d81(this as *mut raw_hash_set_872d, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_872d::emplace_at_3072(
                this as *mut raw_hash_set_872d,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut InlinedAllocation>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_872d_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_872d::non_iterable_iterator_at_slot::<map_slot_type<*mut InlinedAllocation, CandidateStatus>>(
                this as *mut raw_hash_set_872d,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_29b4 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_2516_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut LoadTaggedField>,
        p3: HashEq_Eq<*mut LoadTaggedField>,
        p4: ZoneAllocator_2516,
    ) {
        raw_hash_set_a668::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_2516_ref(
            this as *mut raw_hash_set_a668,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_e4f73(this: *mut Self) {
        raw_hash_set_a668::container_internal_dtor_d5c58(this as *mut raw_hash_set_a668);
    }

    #[inline]
    pub unsafe fn insert_or_assign_309e(
        this: *mut Self,
        k: *mut *mut LoadTaggedField,
        v: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_a668_iterator, bool> {
        Self::insert_or_assign_impl_ec2e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ec2e(
        this: *mut Self,
        k: *mut *mut LoadTaggedField,
        v: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_a668_iterator, bool> {
        let res = raw_hash_set_a668::container_internal_find_or_prepare_insert_LoadTaggedField_ptr_LoadTaggedField_ptr_ref_4048_ac0d7(this as *mut raw_hash_set_a668, k);
        if res.second {
            raw_hash_set_a668::emplace_at_T(this as *mut raw_hash_set_a668, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut LoadTaggedField, *mut ValueNode>(FlatHashMapPolicy::<
                *mut LoadTaggedField,
                *mut ValueNode,
            >::element(res.first)) = *v;
        }
        pair::<raw_hash_set_a668_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_a668::non_iterable_iterator_at_slot::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(
                this as *mut raw_hash_set_a668,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_81ac {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut NodeBase>,
        p3: HashEq_Eq<*mut NodeBase>,
        p4: ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
    ) {
        raw_hash_set_34eb::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__f236f(
            this as *mut raw_hash_set_34eb,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_4d0c2(this: *mut Self) {
        raw_hash_set_34eb::container_internal_dtor_1ceef(this as *mut raw_hash_set_34eb);
    }

    #[inline]
    pub unsafe fn insert_or_assign_Abort_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Abort,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Abort_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_822f(
        this: *mut Self,
        k: *mut *mut AllocateElementsArray,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_644b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f548(
        this: *mut Self,
        k: *mut *mut AllocationBlock,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_cab5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_413f(
        this: *mut Self,
        k: *mut *mut ArgumentsElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_65c8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0581(
        this: *mut Self,
        k: *mut *mut ArgumentsLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c1cd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f6c3(
        this: *mut Self,
        k: *mut *mut AssertInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_AssertInt32_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a200(
        this: *mut Self,
        k: *mut *mut AssertPeeled,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_568e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cb74(
        this: *mut Self,
        k: *mut *mut AssertRangeFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8f18(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3c32(
        this: *mut Self,
        k: *mut *mut AssertRangeInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b25a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_AssumeMap_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut AssumeMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_AssumeMap_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b488(
        this: *mut Self,
        k: *mut *mut AssumeType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_AssumeType_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_278d(
        this: *mut Self,
        k: *mut *mut BigIntBinaryOperation,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0d32(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_44c8(
        this: *mut Self,
        k: *mut *mut BigIntCompare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4986(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_56f8(
        this: *mut Self,
        k: *mut *mut BigIntNegate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8d12(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1d63(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3bc7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_64f0(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64IsHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3932(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_337e(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5bc6(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_99ca(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_bfe4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0cfa(
        this: *mut Self,
        k: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_67d1(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_eb9b(
        this: *mut Self,
        k: *mut *mut BranchIfInt32BitwiseAndNonZero,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_257e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d5bf(
        this: *mut Self,
        k: *mut *mut BranchIfInt32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_848d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9725(
        this: *mut Self,
        k: *mut *mut BranchIfInt32ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ff8e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_381a(
        this: *mut Self,
        k: *mut *mut BranchIfIntPtrToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c744(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8404(
        this: *mut Self,
        k: *mut *mut BranchIfJSReceiver,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6502(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_339f(
        this: *mut Self,
        k: *mut *mut BranchIfReferenceEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_659e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_dce0(
        this: *mut Self,
        k: *mut *mut BranchIfRootConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c4cd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6a5a(
        this: *mut Self,
        k: *mut *mut BranchIfSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_BranchIfSmi_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3f8d(
        this: *mut Self,
        k: *mut *mut BranchIfToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_59fb(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a580(
        this: *mut Self,
        k: *mut *mut BranchIfTypedArrayBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d0f5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_356f(
        this: *mut Self,
        k: *mut *mut BranchIfUint32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f42b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e6df(
        this: *mut Self,
        k: *mut *mut BranchIfUndefinedOrNull,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7393(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cbec(
        this: *mut Self,
        k: *mut *mut BranchIfUndetectable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8ac9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7424(
        this: *mut Self,
        k: *mut *mut BuiltinStringFromCharCode,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5d65(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3d90(
        this: *mut Self,
        k: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f094(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Call_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Call,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Call_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_994e(
        this: *mut Self,
        k: *mut *mut CallBuiltin,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CallBuiltin_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9bc2(
        this: *mut Self,
        k: *mut *mut CallForwardVarargs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c1e2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_59c8(
        this: *mut Self,
        k: *mut *mut CallKnownApiFunction,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ab70(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8700(
        this: *mut Self,
        k: *mut *mut CallKnownBuiltin,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_286f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3a14(
        this: *mut Self,
        k: *mut *mut CallKnownJSFunction,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_adab(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8e0c(
        this: *mut Self,
        k: *mut *mut CallRuntime,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CallRuntime_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_CallSelf_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut CallSelf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CallSelf_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0f96(
        this: *mut Self,
        k: *mut *mut CallWithArrayLike,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4d6c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a6c3(
        this: *mut Self,
        k: *mut *mut CallWithSpread,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ce61(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_566c(
        this: *mut Self,
        k: *mut *mut ChangeFloat64ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_019b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_33fd(
        this: *mut Self,
        k: *mut *mut ChangeInt32ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_aff4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6a7a(
        this: *mut Self,
        k: *mut *mut ChangeInt32ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_197c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_68fa(
        this: *mut Self,
        k: *mut *mut ChangeIntPtrToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_36b9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_52fc(
        this: *mut Self,
        k: *mut *mut ChangeUint32ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_85db(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5e4c(
        this: *mut Self,
        k: *mut *mut ChangeUint32ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3c33_ChangeUint32ToHoleyFloat64_ptr_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bfc8(
        this: *mut Self,
        k: *mut *mut CheckCacheIndicesNotCleared,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_38b8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_dc1a(
        this: *mut Self,
        k: *mut *mut CheckConstructResult,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7c98(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bda3(
        this: *mut Self,
        k: *mut *mut CheckDerivedConstructResult,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f73b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8db9(
        this: *mut Self,
        k: *mut *mut CheckDetectableCallable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f559(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8f08(
        this: *mut Self,
        k: *mut *mut CheckDynamicValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d45a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b5f2(
        this: *mut Self,
        k: *mut *mut CheckFloat64IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_cd8c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_13a9(
        this: *mut Self,
        k: *mut *mut CheckFloat64SameValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a8f4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7919(
        this: *mut Self,
        k: *mut *mut CheckHeapObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_bf3b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ee26(
        this: *mut Self,
        k: *mut *mut CheckHoleyFloat64IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0523(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0d4e(
        this: *mut Self,
        k: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b72d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9e04(
        this: *mut Self,
        k: *mut *mut CheckHomomorphicMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0c60(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d9e1(
        this: *mut Self,
        k: *mut *mut CheckInstanceType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_165e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d9ac(
        this: *mut Self,
        k: *mut *mut CheckInt32Condition,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0ab0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5d30(
        this: *mut Self,
        k: *mut *mut CheckInt32IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_25f2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1c2b(
        this: *mut Self,
        k: *mut *mut CheckIntPtrIsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ed0f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d752(
        this: *mut Self,
        k: *mut *mut CheckJSDataViewBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d279(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4574(
        this: *mut Self,
        k: *mut *mut CheckJSReceiverOrNullOrUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f625(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_70e2(
        this: *mut Self,
        k: *mut *mut CheckMaglevType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f1ea(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_CheckMaps_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut CheckMaps,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckMaps_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ee29(
        this: *mut Self,
        k: *mut *mut CheckMapsWithAlreadyLoadedMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ec27(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e972(
        this: *mut Self,
        k: *mut *mut CheckMapsWithMigration,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8368(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9d5f(
        this: *mut Self,
        k: *mut *mut CheckMapsWithMigrationAndDeopt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b9d1(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c736(
        this: *mut Self,
        k: *mut *mut CheckNotHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1bb8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_46e2(
        this: *mut Self,
        k: *mut *mut CheckNotUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3172(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_13a5(
        this: *mut Self,
        k: *mut *mut CheckNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckNumber_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_CheckSmi_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut CheckSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckSmi_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9d42(
        this: *mut Self,
        k: *mut *mut CheckString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckString_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_fd02(
        this: *mut Self,
        k: *mut *mut CheckStringOrOddball,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6355(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_92e5(
        this: *mut Self,
        k: *mut *mut CheckStringOrStringWrapper,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0ec9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_100e(
        this: *mut Self,
        k: *mut *mut CheckSymbol,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckSymbol_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a162(
        this: *mut Self,
        k: *mut *mut CheckTypedArrayBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2b12(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c765(
        this: *mut Self,
        k: *mut *mut CheckTypedArrayValid,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7443(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5680(
        this: *mut Self,
        k: *mut *mut CheckUint32IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_91dd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ee2c(
        this: *mut Self,
        k: *mut *mut CheckValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_CheckValue_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5fb2(
        this: *mut Self,
        k: *mut *mut CheckValueEqualsInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9cab(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1afc(
        this: *mut Self,
        k: *mut *mut CheckValueEqualsString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5a58(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_650e(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d8be(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_13f4(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ad28(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1539(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_21f8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_410e(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_74d8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_15ee(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_84dd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_aa2f(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5b08(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_625b(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_74a1(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4004(
        this: *mut Self,
        k: *mut *mut CheckedInt32ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_118a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_46ad(
        this: *mut Self,
        k: *mut *mut CheckedIntPtrToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0241(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_29c6(
        this: *mut Self,
        k: *mut *mut CheckedIntPtrToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0975(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0805(
        this: *mut Self,
        k: *mut *mut CheckedInternalizedString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8df9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cf83(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_da0b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0e86(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_90fc(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f32c(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_833c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ee76(
        this: *mut Self,
        k: *mut *mut CheckedNumberToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_67a9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7d1c(
        this: *mut Self,
        k: *mut *mut CheckedNumberToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b617(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b1a0(
        this: *mut Self,
        k: *mut *mut CheckedObjectToIndex,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4f83(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_93fa(
        this: *mut Self,
        k: *mut *mut CheckedSmiDecrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a0ac(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_eeff(
        this: *mut Self,
        k: *mut *mut CheckedSmiIncrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0315(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a660(
        this: *mut Self,
        k: *mut *mut CheckedSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7865(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_df0e(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_23b2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bc4f(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3278(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2d7c(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1009(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1543(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagIntPtr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_82fe(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ce57(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ea99(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2d53(
        this: *mut Self,
        k: *mut *mut CheckedSmiUntag,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6c51(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_587a(
        this: *mut Self,
        k: *mut *mut CheckedUint32ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_bdb5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9e31(
        this: *mut Self,
        k: *mut *mut CheckpointedJump,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d999(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4ded(
        this: *mut Self,
        k: *mut *mut ConsStringMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6028(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_da66(
        this: *mut Self,
        k: *mut *mut ConstantGapMove,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_cb7d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Construct_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Construct,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Construct_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5f4c(
        this: *mut Self,
        k: *mut *mut ConstructForwardVarargs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6630(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8d16(
        this: *mut Self,
        k: *mut *mut ConstructWithSpread,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1f9b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_45d7(
        this: *mut Self,
        k: *mut *mut ConvertHoleToUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0403(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2b36(
        this: *mut Self,
        k: *mut *mut ConvertReceiver,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d20c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a291(
        this: *mut Self,
        k: *mut *mut CreateArrayLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dc17(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_322d(
        this: *mut Self,
        k: *mut *mut CreateClosure,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1f9f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_03db(
        this: *mut Self,
        k: *mut *mut CreateFastArrayElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b004(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1bca(
        this: *mut Self,
        k: *mut *mut CreateFunctionContext,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8326(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c7ab(
        this: *mut Self,
        k: *mut *mut CreateObjectLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_def8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7b19(
        this: *mut Self,
        k: *mut *mut CreateRegExpLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f7af(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_24c9(
        this: *mut Self,
        k: *mut *mut CreateShallowArrayLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ae91(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7539(
        this: *mut Self,
        k: *mut *mut CreateShallowObjectLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3feb(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Dead_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Dead,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Dead_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_DeadValue_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut DeadValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_DeadValue_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_51a6(
        this: *mut Self,
        k: *mut *mut DebugBreak,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_DebugBreak_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ca2d(
        this: *mut Self,
        k: *mut *mut DefineKeyedOwnGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_eb0e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_26cd(
        this: *mut Self,
        k: *mut *mut DefineNamedOwnGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8318(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2e7b(
        this: *mut Self,
        k: *mut *mut DeleteProperty,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_fac2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Deopt_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Deopt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Deopt_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8962(
        this: *mut Self,
        k: *mut *mut EnsureWritableFastElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_81e5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5068(
        this: *mut Self,
        k: *mut *mut ExtendPropertiesBackingStore,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_482f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f830(
        this: *mut Self,
        k: *mut *mut FastCreateClosure,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d2bd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0c00(
        this: *mut Self,
        k: *mut *mut Float64Abs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Float64Abs_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_043f(
        this: *mut Self,
        k: *mut *mut Float64Add,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Float64Add_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6b9a(
        this: *mut Self,
        k: *mut *mut Float64Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dc52(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_fc43(
        this: *mut Self,
        k: *mut *mut Float64Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_765f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d8ec(
        this: *mut Self,
        k: *mut *mut Float64CountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_92be(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_eb81(
        this: *mut Self,
        k: *mut *mut Float64Divide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_015e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1c13(
        this: *mut Self,
        k: *mut *mut Float64Exponentiate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c9ba(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f8ed(
        this: *mut Self,
        k: *mut *mut Float64Ieee754Binary,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f46e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8a70(
        this: *mut Self,
        k: *mut *mut Float64Ieee754Unary,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8ef5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9963(
        this: *mut Self,
        k: *mut *mut Float64Max,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Float64Max_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_babc(
        this: *mut Self,
        k: *mut *mut Float64Min,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Float64Min_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_89f6(
        this: *mut Self,
        k: *mut *mut Float64Modulus,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e1b5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3df0(
        this: *mut Self,
        k: *mut *mut Float64Multiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e92f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f781(
        this: *mut Self,
        k: *mut *mut Float64Negate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1458(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_18f7(
        this: *mut Self,
        k: *mut *mut Float64Round,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5fcd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d971(
        this: *mut Self,
        k: *mut *mut Float64RoundToFloat32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_391f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6569(
        this: *mut Self,
        k: *mut *mut Float64SameValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0577(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f5be(
        this: *mut Self,
        k: *mut *mut Float64SpeculateSafeAdd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b765(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_28ee(
        this: *mut Self,
        k: *mut *mut Float64Sqrt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Float64Sqrt_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e2b7(
        this: *mut Self,
        k: *mut *mut Float64Subtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_47cb(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e491(
        this: *mut Self,
        k: *mut *mut Float64ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5cfc(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f091(
        this: *mut Self,
        k: *mut *mut Float64ToSilencedFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3b2d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5b3f(
        this: *mut Self,
        k: *mut *mut Float64ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e035(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_327b(
        this: *mut Self,
        k: *mut *mut Float64ToTagged,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_63c0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_797c(
        this: *mut Self,
        k: *mut *mut Float64ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_379e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ForInNext_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut ForInNext,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ForInNext_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b48b(
        this: *mut Self,
        k: *mut *mut ForInPrepare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_eb9f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a253(
        this: *mut Self,
        k: *mut *mut FulfillPromise,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3cbf(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9412(
        this: *mut Self,
        k: *mut *mut FunctionEntryStackCheck,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5e67(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_GapMove_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut GapMove,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_GapMove_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_317d(
        this: *mut Self,
        k: *mut *mut GeneratorRestoreRegister,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8e71(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_53bb(
        this: *mut Self,
        k: *mut *mut GeneratorStore,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8fa7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8b45(
        this: *mut Self,
        k: *mut *mut GenericAdd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_GenericAdd_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b795(
        this: *mut Self,
        k: *mut *mut GenericBitwiseAnd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3c31(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ae29(
        this: *mut Self,
        k: *mut *mut GenericBitwiseNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5666(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d623(
        this: *mut Self,
        k: *mut *mut GenericBitwiseOr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_225d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1e6d(
        this: *mut Self,
        k: *mut *mut GenericBitwiseXor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_623f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_84cf(
        this: *mut Self,
        k: *mut *mut GenericDecrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0b7b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2e90(
        this: *mut Self,
        k: *mut *mut GenericDivide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d63d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_00cf(
        this: *mut Self,
        k: *mut *mut GenericEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c34f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6524(
        this: *mut Self,
        k: *mut *mut GenericExponentiate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9252(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c894(
        this: *mut Self,
        k: *mut *mut GenericGreaterThan,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4789(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b9fe(
        this: *mut Self,
        k: *mut *mut GenericGreaterThanOrEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f325(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0fad(
        this: *mut Self,
        k: *mut *mut GenericIncrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f2bf(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_be87(
        this: *mut Self,
        k: *mut *mut GenericLessThan,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4209(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d365(
        this: *mut Self,
        k: *mut *mut GenericLessThanOrEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ee5e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e484(
        this: *mut Self,
        k: *mut *mut GenericModulus,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_cdac(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bad7(
        this: *mut Self,
        k: *mut *mut GenericMultiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_72f9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_715b(
        this: *mut Self,
        k: *mut *mut GenericNegate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b12c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9612(
        this: *mut Self,
        k: *mut *mut GenericShiftLeft,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5888(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_08d2(
        this: *mut Self,
        k: *mut *mut GenericShiftRight,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a7c4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bcb9(
        this: *mut Self,
        k: *mut *mut GenericShiftRightLogical,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6a27(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9673(
        this: *mut Self,
        k: *mut *mut GenericStrictEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_88b2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d08c(
        this: *mut Self,
        k: *mut *mut GenericSubtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_261f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_403a(
        this: *mut Self,
        k: *mut *mut GetContinuationPreservedEmbedderData,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b822(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c9be(
        this: *mut Self,
        k: *mut *mut GetIterator,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_GetIterator_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e663(
        this: *mut Self,
        k: *mut *mut GetKeyedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b93f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_42b9(
        this: *mut Self,
        k: *mut *mut GetSecondReturnedValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c446(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_29fb(
        this: *mut Self,
        k: *mut *mut GetTemplateObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9737(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_206b(
        this: *mut Self,
        k: *mut *mut HandleNoHeapWritesInterrupt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8838(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_613e(
        this: *mut Self,
        k: *mut *mut HasInPrototypeChain,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_97d3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bbe0(
        this: *mut Self,
        k: *mut *mut HeapConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_fd33(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0b61(
        this: *mut Self,
        k: *mut *mut HoleyFloat64Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_adf1(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c05e(
        this: *mut Self,
        k: *mut *mut HoleyFloat64IsUndefinedOrHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4d6e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a127(
        this: *mut Self,
        k: *mut *mut HoleyFloat64ToTagged,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c76b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Identity_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Identity,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Identity_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9c9b(
        this: *mut Self,
        k: *mut *mut InitialValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2c23(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4130(
        this: *mut Self,
        k: *mut *mut Int32AbsWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a4f7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Int32Add_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Int32Add,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Int32Add_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2226(
        this: *mut Self,
        k: *mut *mut Int32AddWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e058(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0acf(
        this: *mut Self,
        k: *mut *mut Int32BitwiseAnd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a6fd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_37a2(
        this: *mut Self,
        k: *mut *mut Int32BitwiseNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ed70(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_59b6(
        this: *mut Self,
        k: *mut *mut Int32BitwiseOr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_f666(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3587(
        this: *mut Self,
        k: *mut *mut Int32BitwiseXor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dbcd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_214e(
        this: *mut Self,
        k: *mut *mut Int32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3c33(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_468b(
        this: *mut Self,
        k: *mut *mut Int32Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_88c0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3563(
        this: *mut Self,
        k: *mut *mut Int32CountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_06b7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6ccc(
        this: *mut Self,
        k: *mut *mut Int32Decrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2864(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d293(
        this: *mut Self,
        k: *mut *mut Int32DecrementWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9e25(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_84f6(
        this: *mut Self,
        k: *mut *mut Int32Divide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Int32Divide_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_de2b(
        this: *mut Self,
        k: *mut *mut Int32DivideWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dcda(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_50b5(
        this: *mut Self,
        k: *mut *mut Int32Increment,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8782(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1893(
        this: *mut Self,
        k: *mut *mut Int32IncrementWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_565a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1e1f(
        this: *mut Self,
        k: *mut *mut Int32ModulusWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0770(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_eda6(
        this: *mut Self,
        k: *mut *mut Int32Multiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_36a4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6603(
        this: *mut Self,
        k: *mut *mut Int32MultiplyOverflownBits,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9206(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5f8c(
        this: *mut Self,
        k: *mut *mut Int32MultiplyWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2b4b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f67f(
        this: *mut Self,
        k: *mut *mut Int32NegateWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8ae6(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2995(
        this: *mut Self,
        k: *mut *mut Int32ShiftLeft,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1972(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c4a1(
        this: *mut Self,
        k: *mut *mut Int32ShiftRight,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_518b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a79a(
        this: *mut Self,
        k: *mut *mut Int32ShiftRightLogical,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5cb0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e3d4(
        this: *mut Self,
        k: *mut *mut Int32Subtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e8f3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3c7f(
        this: *mut Self,
        k: *mut *mut Int32SubtractWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c4db(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2e07(
        this: *mut Self,
        k: *mut *mut Int32ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_da76(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f631(
        this: *mut Self,
        k: *mut *mut Int32ToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6118(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_dd8c(
        this: *mut Self,
        k: *mut *mut Int32ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ecd4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_70b2(
        this: *mut Self,
        k: *mut *mut Int32ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_41d4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e466(
        this: *mut Self,
        k: *mut *mut IntPtrConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c1e4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5781(
        this: *mut Self,
        k: *mut *mut IntPtrToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2423(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7fd2(
        this: *mut Self,
        k: *mut *mut IntPtrToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_25de(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Jump_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Jump,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Jump_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_JumpLoop_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut JumpLoop,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_JumpLoop_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e325(
        this: *mut Self,
        k: *mut *mut LoadContextSlot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c0dd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e549(
        this: *mut Self,
        k: *mut *mut LoadContextSlotNoCells,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_da60(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_21d6(
        this: *mut Self,
        k: *mut *mut LoadDataViewByteLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a418(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b033(
        this: *mut Self,
        k: *mut *mut LoadDataViewDataPointer,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_bf7b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7661(
        this: *mut Self,
        k: *mut *mut LoadDictionaryField,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6da3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8777(
        this: *mut Self,
        k: *mut *mut LoadDoubleConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3ef3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_efb2(
        this: *mut Self,
        k: *mut *mut LoadDoubleDataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b1a4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ecbb(
        this: *mut Self,
        k: *mut *mut LoadDoubleTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b228(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cf87(
        this: *mut Self,
        k: *mut *mut LoadEnumCacheLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9069(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bf35(
        this: *mut Self,
        k: *mut *mut LoadFixedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2276(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2b80(
        this: *mut Self,
        k: *mut *mut LoadFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dae7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3db5(
        this: *mut Self,
        k: *mut *mut LoadFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_LoadFloat64_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0029(
        this: *mut Self,
        k: *mut *mut LoadGlobal,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_LoadGlobal_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_968a(
        this: *mut Self,
        k: *mut *mut LoadHoleyFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6f1a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_LoadInt32_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut LoadInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_LoadInt32_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_dce7(
        this: *mut Self,
        k: *mut *mut LoadInt32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6df3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5be5(
        this: *mut Self,
        k: *mut *mut LoadNamedFromSuperGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b306(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ab7d(
        this: *mut Self,
        k: *mut *mut LoadNamedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4f11(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6779(
        this: *mut Self,
        k: *mut *mut LoadSignedIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8dc1(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7033(
        this: *mut Self,
        k: *mut *mut LoadSignedIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_43cd(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_56fe(
        this: *mut Self,
        k: *mut *mut LoadTaggedField,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_736b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e7e1(
        this: *mut Self,
        k: *mut *mut LoadTaggedFieldByFieldIndex,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6b60(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_662c(
        this: *mut Self,
        k: *mut *mut LoadTypedArrayLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5718(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6d4c(
        this: *mut Self,
        k: *mut *mut LoadUint32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1f5f(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_fbd0(
        this: *mut Self,
        k: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3a26(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c80d(
        this: *mut Self,
        k: *mut *mut LoadUnsignedIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6094(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9a20(
        this: *mut Self,
        k: *mut *mut LogicalNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_LogicalNot_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_970d(
        this: *mut Self,
        k: *mut *mut MajorGCForCompilerTesting,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_79e3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_90e4(
        this: *mut Self,
        k: *mut *mut MapPrototypeGet,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e096(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7443(
        this: *mut Self,
        k: *mut *mut MapPrototypeGetInt32Key,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_518a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ad39(
        this: *mut Self,
        k: *mut *mut MaybeGrowFastElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_688b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_33c6(
        this: *mut Self,
        k: *mut *mut MigrateMapIfNeeded,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4506(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_147d(
        this: *mut Self,
        k: *mut *mut NewConsString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4f6a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_45f8(
        this: *mut Self,
        k: *mut *mut NumberToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d486(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9d74(
        this: *mut Self,
        k: *mut *mut ObjectIsArray,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6d05(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9d96(
        this: *mut Self,
        k: *mut *mut ProcessWasmArgument,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7e69(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2549(
        this: *mut Self,
        k: *mut *mut ReduceInterruptBudgetForLoop,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9683(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6133(
        this: *mut Self,
        k: *mut *mut ReduceInterruptBudgetForReturn,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4aa9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cf17(
        this: *mut Self,
        k: *mut *mut RegisterInput,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_aa81(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_19ee(
        this: *mut Self,
        k: *mut *mut RestLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_RestLength_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Retain_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Retain,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Retain_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Return_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Return,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Return_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7eef(
        this: *mut Self,
        k: *mut *mut ReturnedValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_52ed(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9abc(
        this: *mut Self,
        k: *mut *mut RootConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_40ff(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1bbc(
        this: *mut Self,
        k: *mut *mut SetContinuationPreservedEmbedderData,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c44b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0c43(
        this: *mut Self,
        k: *mut *mut SetKeyedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_454e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_42d9(
        this: *mut Self,
        k: *mut *mut SetNamedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6423(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2285(
        this: *mut Self,
        k: *mut *mut SetPendingMessage,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9d1b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7b26(
        this: *mut Self,
        k: *mut *mut SetPrototypeHas,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_3f0d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3873(
        this: *mut Self,
        k: *mut *mut SmiConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_SmiConstant_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5436(
        this: *mut Self,
        k: *mut *mut SmiToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_SmiToString_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_009b(
        this: *mut Self,
        k: *mut *mut StoreContextSlotWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ba98(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_77ea(
        this: *mut Self,
        k: *mut *mut StoreDoubleConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_575c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a00b(
        this: *mut Self,
        k: *mut *mut StoreDoubleDataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1234(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3d8f(
        this: *mut Self,
        k: *mut *mut StoreDoubleTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ee65(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_94be(
        this: *mut Self,
        k: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5cef(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_e16e(
        this: *mut Self,
        k: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_d5db(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_93f7(
        this: *mut Self,
        k: *mut *mut StoreFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_19ea(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5b9a(
        this: *mut Self,
        k: *mut *mut StoreFixedDoubleArrayHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_edb5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4755(
        this: *mut Self,
        k: *mut *mut StoreFixedHoleyDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c40e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_59b2(
        this: *mut Self,
        k: *mut *mut StoreFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_59a9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3b4e(
        this: *mut Self,
        k: *mut *mut StoreFloat64ContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9013(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_cd72(
        this: *mut Self,
        k: *mut *mut StoreGlobal,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StoreGlobal_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f341(
        this: *mut Self,
        k: *mut *mut StoreInArrayLiteralGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6209(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d9d8(
        this: *mut Self,
        k: *mut *mut StoreInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StoreInt32_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1902(
        this: *mut Self,
        k: *mut *mut StoreInt32ContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c893(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_0262(
        this: *mut Self,
        k: *mut *mut StoreInt32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4f03(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b060(
        this: *mut Self,
        k: *mut *mut StoreIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_cc3a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_76db(
        this: *mut Self,
        k: *mut *mut StoreIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c6bb(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_StoreMap_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut StoreMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StoreMap_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d278(
        this: *mut Self,
        k: *mut *mut StoreSmiContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b0f5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_278d_StoreTaggedFieldNoWriteBarrier_ptr_ref(
        this: *mut Self,
        k: *mut *mut StoreTaggedFieldNoWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dbb8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_fddc(
        this: *mut Self,
        k: *mut *mut StoreTaggedFieldWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e9bb(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7cf3(
        this: *mut Self,
        k: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1816(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_StringAt_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut StringAt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StringAt_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8976(
        this: *mut Self,
        k: *mut *mut StringConcat,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c9ce(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9782(
        this: *mut Self,
        k: *mut *mut StringEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StringEqual_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_12fc(
        this: *mut Self,
        k: *mut *mut StringIndexOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c705(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5a7d(
        this: *mut Self,
        k: *mut *mut StringLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9d42(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5878(
        this: *mut Self,
        k: *mut *mut StringLocaleCompareIntl,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_65d0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5f2c(
        this: *mut Self,
        k: *mut *mut StringSlice,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_StringSlice_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ff72(
        this: *mut Self,
        k: *mut *mut StringSubstring,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_35de(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Switch_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Switch,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Switch_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f6e5(
        this: *mut Self,
        k: *mut *mut TaggedCountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4eb8(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_961d(
        this: *mut Self,
        k: *mut *mut TaggedEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_TaggedEqual_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b4d3(
        this: *mut Self,
        k: *mut *mut TaggedIndexConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8802(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4cd7(
        this: *mut Self,
        k: *mut *mut TaggedNotEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_efa4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c18e(
        this: *mut Self,
        k: *mut *mut TestInstanceOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5ee3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bbf1(
        this: *mut Self,
        k: *mut *mut TestTypeOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_TestTypeOf_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c296(
        this: *mut Self,
        k: *mut *mut TestUndetectable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b38d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Throw_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Throw,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Throw_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_bf6f(
        this: *mut Self,
        k: *mut *mut ThrowIfNotCallable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ee9a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_dfb8(
        this: *mut Self,
        k: *mut *mut ThrowIfNotSuperConstructor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_a46a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_73e2(
        this: *mut Self,
        k: *mut *mut ThrowReferenceErrorIfTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_409a(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6c0b(
        this: *mut Self,
        k: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_dd39(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3f7c(
        this: *mut Self,
        k: *mut *mut ThrowSuperNotCalledIfTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_1fc2(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ToBoolean_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ToBoolean_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_65fe(
        this: *mut Self,
        k: *mut *mut ToBooleanLogicalNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2e06(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ToName_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut ToName,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ToName_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3ccc(
        this: *mut Self,
        k: *mut *mut ToNumberOrNumeric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_896d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ToObject_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut ToObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ToObject_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ToString_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ToString_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_75ae(
        this: *mut Self,
        k: *mut *mut TransitionAndStoreArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_92ac(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_02e8(
        this: *mut Self,
        k: *mut *mut TransitionElementsKind,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9062(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_9a0f(
        this: *mut Self,
        k: *mut *mut TransitionElementsKindOrCheckMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2754(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_Trap_ptr_ref_Snapshot_ref_0(
        this: *mut Self,
        k: *mut *mut Trap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_Trap_ptr_ref_Snapshot_ref(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_a2a7(
        this: *mut Self,
        k: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_36a5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_296b(
        this: *mut Self,
        k: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6f32(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_990f(
        this: *mut Self,
        k: *mut *mut TruncateFloat64AsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c50d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_8ba4(
        this: *mut Self,
        k: *mut *mut TruncateFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5ef0(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_264a(
        this: *mut Self,
        k: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0ac7(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_c9ea(
        this: *mut Self,
        k: *mut *mut TruncateHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_0f0d(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1543_TruncateUint32ToInt32_ptr_ref(
        this: *mut Self,
        k: *mut *mut TruncateUint32ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b891(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_b629(
        this: *mut Self,
        k: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_6efc(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d6ed(
        this: *mut Self,
        k: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9ac5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ef0d(
        this: *mut Self,
        k: *mut *mut TrustedConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_87d5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_afb6(
        this: *mut Self,
        k: *mut *mut TurbofanStaticAssert,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_e13b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_7639(
        this: *mut Self,
        k: *mut *mut Uint32Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_ec43(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4c78(
        this: *mut Self,
        k: *mut *mut Uint32ToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_56e6(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_5f0c(
        this: *mut Self,
        k: *mut *mut Uint32ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_47c4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2368(
        this: *mut Self,
        k: *mut *mut UnsafeFloat64ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_42d9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2521(
        this: *mut Self,
        k: *mut *mut UnsafeFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c598(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4382(
        this: *mut Self,
        k: *mut *mut UnsafeHoleyFloat64ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_b841(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_fd3b(
        this: *mut Self,
        k: *mut *mut UnsafeHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4b4c(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_12ef(
        this: *mut Self,
        k: *mut *mut UnsafeInt32ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_2fe5(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_3c22(
        this: *mut Self,
        k: *mut *mut UnsafeNumberOrOddballToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7fb9(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_ba5e(
        this: *mut Self,
        k: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9d99(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_2f75(
        this: *mut Self,
        k: *mut *mut UnsafeNumberToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_9922(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4a8b(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5c2e(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_6630(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8ec4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_f835(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_7ba3(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_4e24(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagIntPtr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8eef(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d677(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_c056(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1c06(
        this: *mut Self,
        k: *mut *mut UnsafeSmiUntag,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_756b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_22f3(
        this: *mut Self,
        k: *mut *mut UnwrapStringWrapper,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_41e4(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1578(
        this: *mut Self,
        k: *mut *mut UpdateJSArrayLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_5d5b(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_1304(
        this: *mut Self,
        k: *mut *mut VirtualObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_8059(this, k, v)
    }

    #[inline]
    pub unsafe fn insert_or_assign_d9dd(
        this: *mut Self,
        k: *mut *mut WeakMapPrototypeGet,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        Self::insert_or_assign_impl_4f4f(this, k, v)
    }

    #[inline]
    pub unsafe fn at_Abort_ptr_4bfd(
        this: *mut Self,
        key: *const *mut Abort,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Abort_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_57d4(
        this: *mut Self,
        key: *const *mut AllocateElementsArray,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AllocateElementsArray_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bdd5(
        this: *mut Self,
        key: *const *mut AllocationBlock,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AllocationBlock_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c2a7(
        this: *mut Self,
        key: *const *mut ArgumentsElements,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ArgumentsElements_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cc77(
        this: *mut Self,
        key: *const *mut ArgumentsLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ArgumentsLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2ad1(
        this: *mut Self,
        key: *const *mut AssertEscapeAnalysisElided,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssertEscapeAnalysisElided_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_AssertInt32_ptr_92dd(
        this: *mut Self,
        key: *const *mut AssertInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssertInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_AssertPeeled_ptr_4eab(
        this: *mut Self,
        key: *const *mut AssertPeeled,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssertPeeled_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3553(
        this: *mut Self,
        key: *const *mut AssertRangeFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssertRangeFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d58a(
        this: *mut Self,
        key: *const *mut AssertRangeInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssertRangeInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_AssumeMap_ptr_a3f6(
        this: *mut Self,
        key: *const *mut AssumeMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssumeMap_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_AssumeType_ptr_b124(
        this: *mut Self,
        key: *const *mut AssumeType,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_AssumeType_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1029(
        this: *mut Self,
        key: *const *mut BigIntBinaryOperation,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BigIntBinaryOperation_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d23d(
        this: *mut Self,
        key: *const *mut BigIntCompare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BigIntCompare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_BigIntNegate_ptr_118d(
        this: *mut Self,
        key: *const *mut BigIntNegate,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BigIntNegate_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c2cb(
        this: *mut Self,
        key: *const *mut BranchIfFloat64Compare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfFloat64Compare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ed0f(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfFloat64IsHole_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ccf7(
        this: *mut Self,
        key: *const *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_d7bf(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d95c(
        this: *mut Self,
        key: *const *mut BranchIfFloat64ToBooleanTrue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfFloat64ToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0633(
        this: *mut Self,
        key: *const *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_d12a(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_29f8(
        this: *mut Self,
        key: *const *mut BranchIfInt32BitwiseAndNonZero,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_17cd(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6c35(
        this: *mut Self,
        key: *const *mut BranchIfInt32Compare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfInt32Compare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f509(
        this: *mut Self,
        key: *const *mut BranchIfInt32ToBooleanTrue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfInt32ToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ddc4(
        this: *mut Self,
        key: *const *mut BranchIfIntPtrToBooleanTrue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfIntPtrToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1254(
        this: *mut Self,
        key: *const *mut BranchIfJSReceiver,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfJSReceiver_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8ba5(
        this: *mut Self,
        key: *const *mut BranchIfReferenceEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfReferenceEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e330(
        this: *mut Self,
        key: *const *mut BranchIfRootConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfRootConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_BranchIfSmi_ptr_5fa9(
        this: *mut Self,
        key: *const *mut BranchIfSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a27d(
        this: *mut Self,
        key: *const *mut BranchIfToBooleanTrue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d4c5(
        this: *mut Self,
        key: *const *mut BranchIfTypedArrayBounds,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfTypedArrayBounds_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7676(
        this: *mut Self,
        key: *const *mut BranchIfUint32Compare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfUint32Compare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8e2d(
        this: *mut Self,
        key: *const *mut BranchIfUndefinedOrNull,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfUndefinedOrNull_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bfb1(
        this: *mut Self,
        key: *const *mut BranchIfUndetectable,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BranchIfUndetectable_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d3d8(
        this: *mut Self,
        key: *const *mut BuiltinStringFromCharCode,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_BuiltinStringFromCharCode_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_838f(
        this: *mut Self,
        key: *const *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_eb9f(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Call_ptr_983a(
        this: *mut Self,
        key: *const *mut Call,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Call_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CallBuiltin_ptr_f775(
        this: *mut Self,
        key: *const *mut CallBuiltin,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallBuiltin_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e4b0(
        this: *mut Self,
        key: *const *mut CallForwardVarargs,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallForwardVarargs_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1578(
        this: *mut Self,
        key: *const *mut CallKnownApiFunction,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallKnownApiFunction_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6945(
        this: *mut Self,
        key: *const *mut CallKnownBuiltin,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallKnownBuiltin_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d6d1(
        this: *mut Self,
        key: *const *mut CallKnownJSFunction,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallKnownJSFunction_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CallRuntime_ptr_a20a(
        this: *mut Self,
        key: *const *mut CallRuntime,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallRuntime_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CallSelf_ptr_17f1(
        this: *mut Self,
        key: *const *mut CallSelf,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallSelf_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_788f(
        this: *mut Self,
        key: *const *mut CallWithArrayLike,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallWithArrayLike_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0684(
        this: *mut Self,
        key: *const *mut CallWithSpread,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CallWithSpread_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bd5f(
        this: *mut Self,
        key: *const *mut ChangeFloat64ToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeFloat64ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a662(
        this: *mut Self,
        key: *const *mut ChangeInt32ToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeInt32ToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2468(
        this: *mut Self,
        key: *const *mut ChangeInt32ToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeInt32ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8c95(
        this: *mut Self,
        key: *const *mut ChangeIntPtrToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeIntPtrToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9356(
        this: *mut Self,
        key: *const *mut ChangeUint32ToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeUint32ToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7639(
        this: *mut Self,
        key: *const *mut ChangeUint32ToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ChangeUint32ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_15ac(
        this: *mut Self,
        key: *const *mut CheckCacheIndicesNotCleared,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckCacheIndicesNotCleared_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_97ba(
        this: *mut Self,
        key: *const *mut CheckConstructResult,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckConstructResult_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_dd67(
        this: *mut Self,
        key: *const *mut CheckDerivedConstructResult,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckDerivedConstructResult_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5780(
        this: *mut Self,
        key: *const *mut CheckDetectableCallable,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckDetectableCallable_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e3d2(
        this: *mut Self,
        key: *const *mut CheckDynamicValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckDynamicValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f55b(
        this: *mut Self,
        key: *const *mut CheckFloat64IsSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckFloat64IsSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3ed0(
        this: *mut Self,
        key: *const *mut CheckFloat64SameValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckFloat64SameValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b63c(
        this: *mut Self,
        key: *const *mut CheckHeapObject,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckHeapObject_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0942(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64IsSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckHoleyFloat64IsSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3a5c(
        this: *mut Self,
        key: *const *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_c8e7(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6c05(
        this: *mut Self,
        key: *const *mut CheckHomomorphicMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckHomomorphicMap_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1c34(
        this: *mut Self,
        key: *const *mut CheckInstanceType,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckInstanceType_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_11a6(
        this: *mut Self,
        key: *const *mut CheckInt32Condition,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckInt32Condition_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4991(
        this: *mut Self,
        key: *const *mut CheckInt32IsSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckInt32IsSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2521(
        this: *mut Self,
        key: *const *mut CheckIntPtrIsSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckIntPtrIsSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8479(
        this: *mut Self,
        key: *const *mut CheckJSDataViewBounds,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckJSDataViewBounds_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7f27(
        this: *mut Self,
        key: *const *mut CheckJSReceiverOrNullOrUndefined,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_866a(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7b96(
        this: *mut Self,
        key: *const *mut CheckMaglevType,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckMaglevType_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckMaps_ptr_dcdb(
        this: *mut Self,
        key: *const *mut CheckMaps,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckMaps_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_74de(
        this: *mut Self,
        key: *const *mut CheckMapsWithAlreadyLoadedMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_2769(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3803(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigration,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckMapsWithMigration_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5ea2(
        this: *mut Self,
        key: *const *mut CheckMapsWithMigrationAndDeopt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_00e7(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckNotHole_ptr_58ba(
        this: *mut Self,
        key: *const *mut CheckNotHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckNotHole_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cab7(
        this: *mut Self,
        key: *const *mut CheckNotUndefined,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckNotUndefined_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckNumber_ptr_9dfd(
        this: *mut Self,
        key: *const *mut CheckNumber,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckNumber_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckSmi_ptr_5a9d(
        this: *mut Self,
        key: *const *mut CheckSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckString_ptr_17e3(
        this: *mut Self,
        key: *const *mut CheckString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a8a2(
        this: *mut Self,
        key: *const *mut CheckStringOrOddball,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckStringOrOddball_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cf6d(
        this: *mut Self,
        key: *const *mut CheckStringOrStringWrapper,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckStringOrStringWrapper_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckSymbol_ptr_40e1(
        this: *mut Self,
        key: *const *mut CheckSymbol,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckSymbol_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_99ed(
        this: *mut Self,
        key: *const *mut CheckTypedArrayBounds,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckTypedArrayBounds_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_962b(
        this: *mut Self,
        key: *const *mut CheckTypedArrayValid,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckTypedArrayValid_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_246e(
        this: *mut Self,
        key: *const *mut CheckUint32IsSmi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckUint32IsSmi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_CheckValue_ptr_717c(
        this: *mut Self,
        key: *const *mut CheckValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ebe1(
        this: *mut Self,
        key: *const *mut CheckValueEqualsInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckValueEqualsInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c1d0(
        this: *mut Self,
        key: *const *mut CheckValueEqualsString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckValueEqualsString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ba37(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a928(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToSmiSizedInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_d389(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_94c6(
        this: *mut Self,
        key: *const *mut CheckedFloat64ToUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedFloat64ToUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a48b(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedHoleyFloat64ToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_865f(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedHoleyFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e6da(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_2f0e(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_82fd(
        this: *mut Self,
        key: *const *mut CheckedHoleyFloat64ToUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedHoleyFloat64ToUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_61f5(
        this: *mut Self,
        key: *const *mut CheckedInt32ToUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedInt32ToUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7b7e(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedIntPtrToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_446f(
        this: *mut Self,
        key: *const *mut CheckedIntPtrToUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedIntPtrToUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a6f9(
        this: *mut Self,
        key: *const *mut CheckedInternalizedString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedInternalizedString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0fe9(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_b5cb(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_853e(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_9c44(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3f15(
        this: *mut Self,
        key: *const *mut CheckedNumberOrOddballToUint8Clamped,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_dbaa(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f074(
        this: *mut Self,
        key: *const *mut CheckedNumberToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedNumberToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9dc9(
        this: *mut Self,
        key: *const *mut CheckedNumberToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedNumberToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_096d(
        this: *mut Self,
        key: *const *mut CheckedObjectToIndex,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedObjectToIndex_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_47a0(
        this: *mut Self,
        key: *const *mut CheckedSmiDecrement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiDecrement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7ba2(
        this: *mut Self,
        key: *const *mut CheckedSmiIncrement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiIncrement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e344(
        this: *mut Self,
        key: *const *mut CheckedSmiSizedInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiSizedInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_530d(
        this: *mut Self,
        key: *const *mut CheckedSmiTagFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiTagFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f817(
        this: *mut Self,
        key: *const *mut CheckedSmiTagHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiTagHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c404(
        this: *mut Self,
        key: *const *mut CheckedSmiTagInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiTagInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5ad7(
        this: *mut Self,
        key: *const *mut CheckedSmiTagIntPtr,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiTagIntPtr_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8c91(
        this: *mut Self,
        key: *const *mut CheckedSmiTagUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiTagUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ee14(
        this: *mut Self,
        key: *const *mut CheckedSmiUntag,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedSmiUntag_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_dbcd(
        this: *mut Self,
        key: *const *mut CheckedUint32ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckedUint32ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8b95(
        this: *mut Self,
        key: *const *mut CheckpointedJump,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CheckpointedJump_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f93b(
        this: *mut Self,
        key: *const *mut ConsStringMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConsStringMap_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e9ca(
        this: *mut Self,
        key: *const *mut ConstantGapMove,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConstantGapMove_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Construct_ptr_4cc5(
        this: *mut Self,
        key: *const *mut Construct,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Construct_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_137d(
        this: *mut Self,
        key: *const *mut ConstructForwardVarargs,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConstructForwardVarargs_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_89b3(
        this: *mut Self,
        key: *const *mut ConstructWithSpread,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConstructWithSpread_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ab2f(
        this: *mut Self,
        key: *const *mut ConvertHoleToUndefined,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConvertHoleToUndefined_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d4b6(
        this: *mut Self,
        key: *const *mut ConvertReceiver,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ConvertReceiver_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2b02(
        this: *mut Self,
        key: *const *mut CreateArrayLiteral,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateArrayLiteral_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8070(
        this: *mut Self,
        key: *const *mut CreateClosure,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateClosure_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1d4c(
        this: *mut Self,
        key: *const *mut CreateFastArrayElements,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateFastArrayElements_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3c84(
        this: *mut Self,
        key: *const *mut CreateFunctionContext,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateFunctionContext_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d0a0(
        this: *mut Self,
        key: *const *mut CreateObjectLiteral,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateObjectLiteral_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_36c1(
        this: *mut Self,
        key: *const *mut CreateRegExpLiteral,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateRegExpLiteral_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9d30(
        this: *mut Self,
        key: *const *mut CreateShallowArrayLiteral,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateShallowArrayLiteral_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_db80(
        this: *mut Self,
        key: *const *mut CreateShallowObjectLiteral,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_CreateShallowObjectLiteral_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Dead_ptr_4a13(
        this: *mut Self,
        key: *const *mut Dead,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Dead_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_DeadValue_ptr_a7e4(
        this: *mut Self,
        key: *const *mut DeadValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_DeadValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_DebugBreak_ptr_b455(
        this: *mut Self,
        key: *const *mut DebugBreak,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_DebugBreak_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cb41(
        this: *mut Self,
        key: *const *mut DefineKeyedOwnGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_DefineKeyedOwnGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_27ee(
        this: *mut Self,
        key: *const *mut DefineNamedOwnGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_DefineNamedOwnGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c66c(
        this: *mut Self,
        key: *const *mut DeleteProperty,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_DeleteProperty_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Deopt_ptr_bdac(
        this: *mut Self,
        key: *const *mut Deopt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Deopt_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c19d(
        this: *mut Self,
        key: *const *mut EnsureWritableFastElements,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_EnsureWritableFastElements_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8aad(
        this: *mut Self,
        key: *const *mut ExtendPropertiesBackingStore,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ExtendPropertiesBackingStore_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5714(
        this: *mut Self,
        key: *const *mut FastCreateClosure,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_FastCreateClosure_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Abs_ptr_f623(
        this: *mut Self,
        key: *const *mut Float64Abs,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Abs_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Add_ptr_4ffa(
        this: *mut Self,
        key: *const *mut Float64Add,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Add_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4d88(
        this: *mut Self,
        key: *const *mut Float64Compare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Compare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7516(
        this: *mut Self,
        key: *const *mut Float64Constant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Constant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0961(
        this: *mut Self,
        key: *const *mut Float64CountLeadingZeros,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64CountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bb61(
        this: *mut Self,
        key: *const *mut Float64Divide,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Divide_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ed3a(
        this: *mut Self,
        key: *const *mut Float64Exponentiate,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Exponentiate_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4da4(
        this: *mut Self,
        key: *const *mut Float64Ieee754Binary,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Ieee754Binary_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6698(
        this: *mut Self,
        key: *const *mut Float64Ieee754Unary,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Ieee754Unary_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Max_ptr_c1a0(
        this: *mut Self,
        key: *const *mut Float64Max,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Max_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Min_ptr_4c96(
        this: *mut Self,
        key: *const *mut Float64Min,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Min_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_21be(
        this: *mut Self,
        key: *const *mut Float64Modulus,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Modulus_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_07de(
        this: *mut Self,
        key: *const *mut Float64Multiply,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Multiply_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_abff(
        this: *mut Self,
        key: *const *mut Float64Negate,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Negate_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Round_ptr_1514(
        this: *mut Self,
        key: *const *mut Float64Round,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Round_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3905(
        this: *mut Self,
        key: *const *mut Float64RoundToFloat32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64RoundToFloat32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c892(
        this: *mut Self,
        key: *const *mut Float64SameValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64SameValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6b71(
        this: *mut Self,
        key: *const *mut Float64SpeculateSafeAdd,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64SpeculateSafeAdd_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Float64Sqrt_ptr_3061(
        this: *mut Self,
        key: *const *mut Float64Sqrt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Sqrt_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c363(
        this: *mut Self,
        key: *const *mut Float64Subtract,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64Subtract_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4653(
        this: *mut Self,
        key: *const *mut Float64ToBoolean,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64ToBoolean_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b952(
        this: *mut Self,
        key: *const *mut Float64ToSilencedFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64ToSilencedFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_932a(
        this: *mut Self,
        key: *const *mut Float64ToString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64ToString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_464b(
        this: *mut Self,
        key: *const *mut Float64ToTagged,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64ToTagged_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0e99(
        this: *mut Self,
        key: *const *mut Float64ToUint8Clamped,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Float64ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ForInNext_ptr_fb9f(
        this: *mut Self,
        key: *const *mut ForInNext,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ForInNext_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ForInPrepare_ptr_965f(
        this: *mut Self,
        key: *const *mut ForInPrepare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ForInPrepare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4e4a(
        this: *mut Self,
        key: *const *mut FulfillPromise,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_FulfillPromise_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_613a(
        this: *mut Self,
        key: *const *mut FunctionEntryStackCheck,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_FunctionEntryStackCheck_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_GapMove_ptr_5483(
        this: *mut Self,
        key: *const *mut GapMove,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GapMove_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5c00(
        this: *mut Self,
        key: *const *mut GeneratorRestoreRegister,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GeneratorRestoreRegister_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_58d4(
        this: *mut Self,
        key: *const *mut GeneratorStore,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GeneratorStore_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_GenericAdd_ptr_3bc1(
        this: *mut Self,
        key: *const *mut GenericAdd,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericAdd_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bc74(
        this: *mut Self,
        key: *const *mut GenericBitwiseAnd,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericBitwiseAnd_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a926(
        this: *mut Self,
        key: *const *mut GenericBitwiseNot,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericBitwiseNot_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5e7d(
        this: *mut Self,
        key: *const *mut GenericBitwiseOr,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericBitwiseOr_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2481(
        this: *mut Self,
        key: *const *mut GenericBitwiseXor,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericBitwiseXor_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_04f2(
        this: *mut Self,
        key: *const *mut GenericDecrement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericDecrement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_27c0(
        this: *mut Self,
        key: *const *mut GenericDivide,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericDivide_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_GenericEqual_ptr_24bc(
        this: *mut Self,
        key: *const *mut GenericEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_fe07(
        this: *mut Self,
        key: *const *mut GenericExponentiate,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericExponentiate_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_edf3(
        this: *mut Self,
        key: *const *mut GenericGreaterThan,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericGreaterThan_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_244b(
        this: *mut Self,
        key: *const *mut GenericGreaterThanOrEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericGreaterThanOrEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1741(
        this: *mut Self,
        key: *const *mut GenericIncrement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericIncrement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b227(
        this: *mut Self,
        key: *const *mut GenericLessThan,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericLessThan_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7c9c(
        this: *mut Self,
        key: *const *mut GenericLessThanOrEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericLessThanOrEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a82e(
        this: *mut Self,
        key: *const *mut GenericModulus,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericModulus_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9f4c(
        this: *mut Self,
        key: *const *mut GenericMultiply,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericMultiply_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d8cb(
        this: *mut Self,
        key: *const *mut GenericNegate,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericNegate_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_24c6(
        this: *mut Self,
        key: *const *mut GenericShiftLeft,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericShiftLeft_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b86c(
        this: *mut Self,
        key: *const *mut GenericShiftRight,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericShiftRight_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_da78(
        this: *mut Self,
        key: *const *mut GenericShiftRightLogical,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericShiftRightLogical_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f6fc(
        this: *mut Self,
        key: *const *mut GenericStrictEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericStrictEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b926(
        this: *mut Self,
        key: *const *mut GenericSubtract,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GenericSubtract_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1d08(
        this: *mut Self,
        key: *const *mut GetContinuationPreservedEmbedderData,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_bd4d(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_GetIterator_ptr_8d10(
        this: *mut Self,
        key: *const *mut GetIterator,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GetIterator_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d94b(
        this: *mut Self,
        key: *const *mut GetKeyedGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GetKeyedGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b383(
        this: *mut Self,
        key: *const *mut GetSecondReturnedValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GetSecondReturnedValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d181(
        this: *mut Self,
        key: *const *mut GetTemplateObject,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_GetTemplateObject_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bb7b(
        this: *mut Self,
        key: *const *mut HandleNoHeapWritesInterrupt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_HandleNoHeapWritesInterrupt_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9559(
        this: *mut Self,
        key: *const *mut HasInPrototypeChain,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_HasInPrototypeChain_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_HeapConstant_ptr_c63f(
        this: *mut Self,
        key: *const *mut HeapConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_HeapConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_fd02(
        this: *mut Self,
        key: *const *mut HoleyFloat64Constant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_HoleyFloat64Constant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_31a8(
        this: *mut Self,
        key: *const *mut HoleyFloat64IsUndefinedOrHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_f4cf(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_28b2(
        this: *mut Self,
        key: *const *mut HoleyFloat64ToTagged,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_HoleyFloat64ToTagged_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Identity_ptr_f211(
        this: *mut Self,
        key: *const *mut Identity,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Identity_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_InitialValue_ptr_8ef5(
        this: *mut Self,
        key: *const *mut InitialValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_InitialValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d7a0(
        this: *mut Self,
        key: *const *mut InlinedAllocation,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_InlinedAllocation_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_34f7(
        this: *mut Self,
        key: *const *mut Int32AbsWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32AbsWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Int32Add_ptr_d0eb(
        this: *mut Self,
        key: *const *mut Int32Add,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Add_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f719(
        this: *mut Self,
        key: *const *mut Int32AddWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32AddWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0585(
        this: *mut Self,
        key: *const *mut Int32BitwiseAnd,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32BitwiseAnd_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cb90(
        this: *mut Self,
        key: *const *mut Int32BitwiseNot,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32BitwiseNot_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_df2e(
        this: *mut Self,
        key: *const *mut Int32BitwiseOr,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32BitwiseOr_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d5c8(
        this: *mut Self,
        key: *const *mut Int32BitwiseXor,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32BitwiseXor_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Int32Compare_ptr_06ee(
        this: *mut Self,
        key: *const *mut Int32Compare,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Compare_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e340(
        this: *mut Self,
        key: *const *mut Int32Constant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Constant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e58a(
        this: *mut Self,
        key: *const *mut Int32CountLeadingZeros,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32CountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8358(
        this: *mut Self,
        key: *const *mut Int32Decrement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Decrement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_527d(
        this: *mut Self,
        key: *const *mut Int32DecrementWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32DecrementWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Int32Divide_ptr_5e16(
        this: *mut Self,
        key: *const *mut Int32Divide,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Divide_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_841f(
        this: *mut Self,
        key: *const *mut Int32DivideWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32DivideWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bbc8(
        this: *mut Self,
        key: *const *mut Int32Increment,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Increment_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8373(
        this: *mut Self,
        key: *const *mut Int32IncrementWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32IncrementWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c2ae(
        this: *mut Self,
        key: *const *mut Int32ModulusWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ModulusWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d212(
        this: *mut Self,
        key: *const *mut Int32Multiply,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Multiply_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8795(
        this: *mut Self,
        key: *const *mut Int32MultiplyOverflownBits,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32MultiplyOverflownBits_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c25c(
        this: *mut Self,
        key: *const *mut Int32MultiplyWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32MultiplyWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cd78(
        this: *mut Self,
        key: *const *mut Int32NegateWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32NegateWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3983(
        this: *mut Self,
        key: *const *mut Int32ShiftLeft,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ShiftLeft_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3779(
        this: *mut Self,
        key: *const *mut Int32ShiftRight,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ShiftRight_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2328(
        this: *mut Self,
        key: *const *mut Int32ShiftRightLogical,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ShiftRightLogical_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_88cd(
        this: *mut Self,
        key: *const *mut Int32Subtract,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32Subtract_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d387(
        this: *mut Self,
        key: *const *mut Int32SubtractWithOverflow,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32SubtractWithOverflow_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f596(
        this: *mut Self,
        key: *const *mut Int32ToBoolean,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ToBoolean_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2cae(
        this: *mut Self,
        key: *const *mut Int32ToNumber,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ToNumber_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4ea1(
        this: *mut Self,
        key: *const *mut Int32ToString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ToString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e475(
        this: *mut Self,
        key: *const *mut Int32ToUint8Clamped,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Int32ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2ab9(
        this: *mut Self,
        key: *const *mut IntPtrConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_IntPtrConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4112(
        this: *mut Self,
        key: *const *mut IntPtrToBoolean,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_IntPtrToBoolean_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d8bc(
        this: *mut Self,
        key: *const *mut IntPtrToNumber,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_IntPtrToNumber_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Jump_ptr_013a(
        this: *mut Self,
        key: *const *mut Jump,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Jump_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_JumpLoop_ptr_3c72(
        this: *mut Self,
        key: *const *mut JumpLoop,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_JumpLoop_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c191(
        this: *mut Self,
        key: *const *mut LoadContextSlot,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadContextSlot_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_66f9(
        this: *mut Self,
        key: *const *mut LoadContextSlotNoCells,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadContextSlotNoCells_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_48aa(
        this: *mut Self,
        key: *const *mut LoadDataViewByteLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadDataViewByteLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1b40(
        this: *mut Self,
        key: *const *mut LoadDataViewDataPointer,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadDataViewDataPointer_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8c7e(
        this: *mut Self,
        key: *const *mut LoadDictionaryField,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadDictionaryField_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b2c1(
        this: *mut Self,
        key: *const *mut LoadDoubleConstantTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_001a(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cd6e(
        this: *mut Self,
        key: *const *mut LoadDoubleDataViewElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadDoubleDataViewElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b27c(
        this: *mut Self,
        key: *const *mut LoadDoubleTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadDoubleTypedArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1664(
        this: *mut Self,
        key: *const *mut LoadEnumCacheLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadEnumCacheLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4de5(
        this: *mut Self,
        key: *const *mut LoadFixedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadFixedArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_cfcc(
        this: *mut Self,
        key: *const *mut LoadFixedDoubleArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadFixedDoubleArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_LoadFloat64_ptr_5bfe(
        this: *mut Self,
        key: *const *mut LoadFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_LoadGlobal_ptr_ba23(
        this: *mut Self,
        key: *const *mut LoadGlobal,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadGlobal_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ceb6(
        this: *mut Self,
        key: *const *mut LoadHoleyFixedDoubleArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ceed(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_LoadInt32_ptr_ed4c(
        this: *mut Self,
        key: *const *mut LoadInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_1151(
        this: *mut Self,
        key: *const *mut LoadInt32DataViewElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadInt32DataViewElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e19a(
        this: *mut Self,
        key: *const *mut LoadNamedFromSuperGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadNamedFromSuperGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5d50(
        this: *mut Self,
        key: *const *mut LoadNamedGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadNamedGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ed3b(
        this: *mut Self,
        key: *const *mut LoadSignedIntConstantTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_00ff(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ec6c(
        this: *mut Self,
        key: *const *mut LoadSignedIntTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_5c6b(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4919(
        this: *mut Self,
        key: *const *mut LoadTaggedField,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadTaggedField_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9400(
        this: *mut Self,
        key: *const *mut LoadTaggedFieldByFieldIndex,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadTaggedFieldByFieldIndex_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_72fd(
        this: *mut Self,
        key: *const *mut LoadTypedArrayLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadTypedArrayLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_52e0(
        this: *mut Self,
        key: *const *mut LoadUint32DataViewElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LoadUint32DataViewElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e016(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntConstantTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_14d3(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6122(
        this: *mut Self,
        key: *const *mut LoadUnsignedIntTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_6f9c(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_LogicalNot_ptr_3dee(
        this: *mut Self,
        key: *const *mut LogicalNot,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_LogicalNot_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0715(
        this: *mut Self,
        key: *const *mut MajorGCForCompilerTesting,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_MajorGCForCompilerTesting_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0f07(
        this: *mut Self,
        key: *const *mut MapPrototypeGet,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_MapPrototypeGet_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ab49(
        this: *mut Self,
        key: *const *mut MapPrototypeGetInt32Key,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_MapPrototypeGetInt32Key_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5535(
        this: *mut Self,
        key: *const *mut MaybeGrowFastElements,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_MaybeGrowFastElements_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6020(
        this: *mut Self,
        key: *const *mut MigrateMapIfNeeded,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_MigrateMapIfNeeded_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3fdc(
        this: *mut Self,
        key: *const *mut NewConsString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_NewConsString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c203(
        this: *mut Self,
        key: *const *mut NumberToString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_NumberToString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c079(
        this: *mut Self,
        key: *const *mut ObjectIsArray,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ObjectIsArray_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Phi_ptr_f98c(
        this: *mut Self,
        key: *const *mut Phi,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Phi_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_136f(
        this: *mut Self,
        key: *const *mut ProcessWasmArgument,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ProcessWasmArgument_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_022e(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForLoop,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ReduceInterruptBudgetForLoop_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0afc(
        this: *mut Self,
        key: *const *mut ReduceInterruptBudgetForReturn,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_90ee(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_34d0(
        this: *mut Self,
        key: *const *mut RegisterInput,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_RegisterInput_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_RestLength_ptr_5b11(
        this: *mut Self,
        key: *const *mut RestLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_RestLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Retain_ptr_c809(
        this: *mut Self,
        key: *const *mut Retain,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Retain_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Return_ptr_6a18(
        this: *mut Self,
        key: *const *mut Return,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Return_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7602(
        this: *mut Self,
        key: *const *mut ReturnedValue,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ReturnedValue_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_RootConstant_ptr_1580(
        this: *mut Self,
        key: *const *mut RootConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_RootConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d33a(
        this: *mut Self,
        key: *const *mut SetContinuationPreservedEmbedderData,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_8c64(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_231a(
        this: *mut Self,
        key: *const *mut SetKeyedGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SetKeyedGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c223(
        this: *mut Self,
        key: *const *mut SetNamedGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SetNamedGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a29b(
        this: *mut Self,
        key: *const *mut SetPendingMessage,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SetPendingMessage_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d9d6(
        this: *mut Self,
        key: *const *mut SetPrototypeHas,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SetPrototypeHas_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_SmiConstant_ptr_39bd(
        this: *mut Self,
        key: *const *mut SmiConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SmiConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_SmiToString_ptr_8c0e(
        this: *mut Self,
        key: *const *mut SmiToString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_SmiToString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9238(
        this: *mut Self,
        key: *const *mut StoreContextSlotWithWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ac0a(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4956(
        this: *mut Self,
        key: *const *mut StoreDoubleConstantTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_f6ac(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5c2a(
        this: *mut Self,
        key: *const *mut StoreDoubleDataViewElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreDoubleDataViewElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8f69(
        this: *mut Self,
        key: *const *mut StoreDoubleTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreDoubleTypedArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c836(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementNoWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_d6a1(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c236(
        this: *mut Self,
        key: *const *mut StoreFixedArrayElementWithWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_7783(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7027(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreFixedDoubleArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_49b0(
        this: *mut Self,
        key: *const *mut StoreFixedDoubleArrayHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreFixedDoubleArrayHole_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_90cd(
        this: *mut Self,
        key: *const *mut StoreFixedHoleyDoubleArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_a094(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StoreFloat64_ptr_db16(
        this: *mut Self,
        key: *const *mut StoreFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_18b1(
        this: *mut Self,
        key: *const *mut StoreFloat64ContextCell,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreFloat64ContextCell_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StoreGlobal_ptr_fb50(
        this: *mut Self,
        key: *const *mut StoreGlobal,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreGlobal_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0b53(
        this: *mut Self,
        key: *const *mut StoreInArrayLiteralGeneric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreInArrayLiteralGeneric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StoreInt32_ptr_76de(
        this: *mut Self,
        key: *const *mut StoreInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6016(
        this: *mut Self,
        key: *const *mut StoreInt32ContextCell,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreInt32ContextCell_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_966e(
        this: *mut Self,
        key: *const *mut StoreInt32DataViewElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreInt32DataViewElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_750e(
        this: *mut Self,
        key: *const *mut StoreIntConstantTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_e949(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2b28(
        this: *mut Self,
        key: *const *mut StoreIntTypedArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreIntTypedArrayElement_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StoreMap_ptr_7740(
        this: *mut Self,
        key: *const *mut StoreMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreMap_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3c5a(
        this: *mut Self,
        key: *const *mut StoreSmiContextCell,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StoreSmiContextCell_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3f7c(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldNoWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_9cb4(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_4d05(
        this: *mut Self,
        key: *const *mut StoreTaggedFieldWithWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ccc2(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d44b(
        this: *mut Self,
        key: *const *mut StoreTrustedPointerFieldWithWriteBarrier,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_2e47(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StringAt_ptr_0f2e(
        this: *mut Self,
        key: *const *mut StringAt,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringAt_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StringConcat_ptr_e41f(
        this: *mut Self,
        key: *const *mut StringConcat,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringConcat_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StringEqual_ptr_3ad2(
        this: *mut Self,
        key: *const *mut StringEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5ef3(
        this: *mut Self,
        key: *const *mut StringIndexOf,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringIndexOf_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StringLength_ptr_2f15(
        this: *mut Self,
        key: *const *mut StringLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_337e(
        this: *mut Self,
        key: *const *mut StringLocaleCompareIntl,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringLocaleCompareIntl_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_StringSlice_ptr_ebea(
        this: *mut Self,
        key: *const *mut StringSlice,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringSlice_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7503(
        this: *mut Self,
        key: *const *mut StringSubstring,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_StringSubstring_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Switch_ptr_48b3(
        this: *mut Self,
        key: *const *mut Switch,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Switch_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_8585(
        this: *mut Self,
        key: *const *mut TaggedCountLeadingZeros,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TaggedCountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_TaggedEqual_ptr_0baa(
        this: *mut Self,
        key: *const *mut TaggedEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TaggedEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_a81a(
        this: *mut Self,
        key: *const *mut TaggedIndexConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TaggedIndexConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e998(
        this: *mut Self,
        key: *const *mut TaggedNotEqual,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TaggedNotEqual_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_52f1(
        this: *mut Self,
        key: *const *mut TestInstanceOf,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TestInstanceOf_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_TestTypeOf_ptr_9e32(
        this: *mut Self,
        key: *const *mut TestTypeOf,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TestTypeOf_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_22f1(
        this: *mut Self,
        key: *const *mut TestUndetectable,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TestUndetectable_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Throw_ptr_db1b(
        this: *mut Self,
        key: *const *mut Throw,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Throw_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f3b5(
        this: *mut Self,
        key: *const *mut ThrowIfNotCallable,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ThrowIfNotCallable_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e0aa(
        this: *mut Self,
        key: *const *mut ThrowIfNotSuperConstructor,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ThrowIfNotSuperConstructor_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_23a1(
        this: *mut Self,
        key: *const *mut ThrowReferenceErrorIfTdzHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ThrowReferenceErrorIfTdzHole_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_aafd(
        this: *mut Self,
        key: *const *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_4f0d(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2f9d(
        this: *mut Self,
        key: *const *mut ThrowSuperNotCalledIfTdzHole,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ThrowSuperNotCalledIfTdzHole_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ToBoolean_ptr_8861(
        this: *mut Self,
        key: *const *mut ToBoolean,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToBoolean_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_6734(
        this: *mut Self,
        key: *const *mut ToBooleanLogicalNot,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToBooleanLogicalNot_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ToName_ptr_31fd(
        this: *mut Self,
        key: *const *mut ToName,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToName_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5b29(
        this: *mut Self,
        key: *const *mut ToNumberOrNumeric,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToNumberOrNumeric_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ToObject_ptr_08c6(
        this: *mut Self,
        key: *const *mut ToObject,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToObject_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ToString_ptr_3aaf(
        this: *mut Self,
        key: *const *mut ToString,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_ToString_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_db65(
        this: *mut Self,
        key: *const *mut TransitionAndStoreArrayElement,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_1101(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b618(
        this: *mut Self,
        key: *const *mut TransitionElementsKind,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TransitionElementsKind_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_fed1(
        this: *mut Self,
        key: *const *mut TransitionElementsKindOrCheckMap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_91f0(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_Trap_ptr_91aa(
        this: *mut Self,
        key: *const *mut Trap,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Trap_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_506f(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberAsSafeIntToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_1697(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_efc2(
        this: *mut Self,
        key: *const *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_05ac(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d030(
        this: *mut Self,
        key: *const *mut TruncateFloat64AsSafeIntToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_77bb(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7af9(
        this: *mut Self,
        key: *const *mut TruncateFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TruncateFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_2599(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_1808(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5c00_TruncateHoleyFloat64ToInt32_ptr_ref(
        this: *mut Self,
        key: *const *mut TruncateHoleyFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TruncateHoleyFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ad0e(
        this: *mut Self,
        key: *const *mut TruncateUint32ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TruncateUint32ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_b873(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberAsSafeIntToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_98f3(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_d294(
        this: *mut Self,
        key: *const *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_2681(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_3703(
        this: *mut Self,
        key: *const *mut TrustedConstant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TrustedConstant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c472(
        this: *mut Self,
        key: *const *mut TurbofanStaticAssert,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_TurbofanStaticAssert_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_c34d(
        this: *mut Self,
        key: *const *mut Uint32Constant,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Uint32Constant_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ed4b(
        this: *mut Self,
        key: *const *mut Uint32ToNumber,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Uint32ToNumber_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_bcbc(
        this: *mut Self,
        key: *const *mut Uint32ToUint8Clamped,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_Uint32ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_92ba(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeFloat64ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_60a2(
        this: *mut Self,
        key: *const *mut UnsafeFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_139d(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeHoleyFloat64ToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9e24(
        this: *mut Self,
        key: *const *mut UnsafeHoleyFloat64ToInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeHoleyFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0343(
        this: *mut Self,
        key: *const *mut UnsafeInt32ToUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeInt32ToUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_58e5(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_6670(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ae71(
        this: *mut Self,
        key: *const *mut UnsafeNumberOrOddballToHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_5b38(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_ae07(
        this: *mut Self,
        key: *const *mut UnsafeNumberToFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeNumberToFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_0750(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiTagFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_832c(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagHoleyFloat64,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiTagHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9c8c(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagInt32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiTagInt32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_f946(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagIntPtr,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiTagIntPtr_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_fb6d(
        this: *mut Self,
        key: *const *mut UnsafeSmiTagUint32,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiTagUint32_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_9a29(
        this: *mut Self,
        key: *const *mut UnsafeSmiUntag,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnsafeSmiUntag_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_55a5(
        this: *mut Self,
        key: *const *mut UnwrapStringWrapper,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UnwrapStringWrapper_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_7253(
        this: *mut Self,
        key: *const *mut UpdateJSArrayLength,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_UpdateJSArrayLength_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_e32d(
        this: *mut Self,
        key: *const *mut VirtualObject,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_VirtualObject_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn at_5210(
        this: *mut Self,
        key: *const *mut WeakMapPrototypeGet,
    ) -> *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField> {
        let it = raw_hash_set_34eb::find_WeakMapPrototypeGet_ptr(this as *mut raw_hash_set_34eb, key);
        if raw_hash_set_34eb::unchecked_equals(
            it,
            raw_hash_set_34eb::end::<map_slot_type_NodeBase_ptr_Snapshot>(this as *mut raw_hash_set_34eb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
            raw_hash_set_34eb::unchecked_deref(it),
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Abort_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Abort,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Abort_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Abort_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_644b(
        this: *mut Self,
        k: *mut *mut AllocateElementsArray,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_AllocateElementsArray_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7bc4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_cab5(
        this: *mut Self,
        k: *mut *mut AllocationBlock,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AllocationBlock_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6a7f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_65c8(
        this: *mut Self,
        k: *mut *mut ArgumentsElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ArgumentsElements_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d4f1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c1cd(
        this: *mut Self,
        k: *mut *mut ArgumentsLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ArgumentsLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b287(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_AssertInt32_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut AssertInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssertInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_AssertInt32_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_568e(
        this: *mut Self,
        k: *mut *mut AssertPeeled,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssertPeeled_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_80e8(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8f18(
        this: *mut Self,
        k: *mut *mut AssertRangeFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssertRangeFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1e6d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b25a(
        this: *mut Self,
        k: *mut *mut AssertRangeInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssertRangeInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_31c4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_AssumeMap_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut AssumeMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssumeMap_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_AssumeMap_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_AssumeType_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut AssumeType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_AssumeType_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_AssumeType_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0d32(
        this: *mut Self,
        k: *mut *mut BigIntBinaryOperation,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BigIntBinaryOperation_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c4e4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4986(
        this: *mut Self,
        k: *mut *mut BigIntCompare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BigIntCompare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3509(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8d12(
        this: *mut Self,
        k: *mut *mut BigIntNegate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BigIntNegate_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2576(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3bc7(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfFloat64Compare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_08ee(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3932(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64IsHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfFloat64IsHole_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_912a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5bc6(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_c817(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_69ec(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_bfe4(
        this: *mut Self,
        k: *mut *mut BranchIfFloat64ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfFloat64ToBooleanTrue_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_460f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_67d1(
        this: *mut Self,
        k: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_a5f8(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c810(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_257e(
        this: *mut Self,
        k: *mut *mut BranchIfInt32BitwiseAndNonZero,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_157e(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_28d3(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_848d(
        this: *mut Self,
        k: *mut *mut BranchIfInt32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfInt32Compare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_94ad(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ff8e(
        this: *mut Self,
        k: *mut *mut BranchIfInt32ToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfInt32ToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f074(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c744(
        this: *mut Self,
        k: *mut *mut BranchIfIntPtrToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfIntPtrToBooleanTrue_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_1b59(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6502(
        this: *mut Self,
        k: *mut *mut BranchIfJSReceiver,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfJSReceiver_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c04d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_659e(
        this: *mut Self,
        k: *mut *mut BranchIfReferenceEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfReferenceEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a727(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c4cd(
        this: *mut Self,
        k: *mut *mut BranchIfRootConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfRootConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_337f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_BranchIfSmi_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut BranchIfSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_BranchIfSmi_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_59fb(
        this: *mut Self,
        k: *mut *mut BranchIfToBooleanTrue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfToBooleanTrue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0732(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d0f5(
        this: *mut Self,
        k: *mut *mut BranchIfTypedArrayBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfTypedArrayBounds_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9947(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f42b(
        this: *mut Self,
        k: *mut *mut BranchIfUint32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfUint32Compare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b44b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7393(
        this: *mut Self,
        k: *mut *mut BranchIfUndefinedOrNull,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BranchIfUndefinedOrNull_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_871a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8ac9(
        this: *mut Self,
        k: *mut *mut BranchIfUndetectable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_BranchIfUndetectable_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c5ea(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5d65(
        this: *mut Self,
        k: *mut *mut BuiltinStringFromCharCode,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_BuiltinStringFromCharCode_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cbf5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f094(
        this: *mut Self,
        k: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_734b(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6b7a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Call_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Call,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Call_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Call_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CallBuiltin_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CallBuiltin,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallBuiltin_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CallBuiltin_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c1e2(
        this: *mut Self,
        k: *mut *mut CallForwardVarargs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallForwardVarargs_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0ce0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ab70(
        this: *mut Self,
        k: *mut *mut CallKnownApiFunction,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallKnownApiFunction_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e902(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_286f(
        this: *mut Self,
        k: *mut *mut CallKnownBuiltin,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallKnownBuiltin_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ba21(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_adab(
        this: *mut Self,
        k: *mut *mut CallKnownJSFunction,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallKnownJSFunction_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1e14(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CallRuntime_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CallRuntime,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallRuntime_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CallRuntime_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CallSelf_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CallSelf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallSelf_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CallSelf_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4d6c(
        this: *mut Self,
        k: *mut *mut CallWithArrayLike,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallWithArrayLike_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_92af(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ce61(
        this: *mut Self,
        k: *mut *mut CallWithSpread,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CallWithSpread_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2c10(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_019b(
        this: *mut Self,
        k: *mut *mut ChangeFloat64ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ChangeFloat64ToHoleyFloat64_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_dddb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_aff4(
        this: *mut Self,
        k: *mut *mut ChangeInt32ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ChangeInt32ToFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5d0e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_197c(
        this: *mut Self,
        k: *mut *mut ChangeInt32ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ChangeInt32ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e7b8(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_36b9(
        this: *mut Self,
        k: *mut *mut ChangeIntPtrToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ChangeIntPtrToFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b528(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_85db(
        this: *mut Self,
        k: *mut *mut ChangeUint32ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ChangeUint32ToFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2af5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3c33_ChangeUint32ToHoleyFloat64_ptr_ref(
        this: *mut Self,
        k: *mut *mut ChangeUint32ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ChangeUint32ToHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3aee(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_38b8(
        this: *mut Self,
        k: *mut *mut CheckCacheIndicesNotCleared,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckCacheIndicesNotCleared_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_3891(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7c98(
        this: *mut Self,
        k: *mut *mut CheckConstructResult,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckConstructResult_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5920(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f73b(
        this: *mut Self,
        k: *mut *mut CheckDerivedConstructResult,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckDerivedConstructResult_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_834e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f559(
        this: *mut Self,
        k: *mut *mut CheckDetectableCallable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckDetectableCallable_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7056(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d45a(
        this: *mut Self,
        k: *mut *mut CheckDynamicValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckDynamicValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_112d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_cd8c(
        this: *mut Self,
        k: *mut *mut CheckFloat64IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckFloat64IsSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1bad(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a8f4(
        this: *mut Self,
        k: *mut *mut CheckFloat64SameValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckFloat64SameValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_db08(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_bf3b(
        this: *mut Self,
        k: *mut *mut CheckHeapObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckHeapObject_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5c2f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0523(
        this: *mut Self,
        k: *mut *mut CheckHoleyFloat64IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckHoleyFloat64IsSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7292(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b72d(
        this: *mut Self,
        k: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_7ce7(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a925(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0c60(
        this: *mut Self,
        k: *mut *mut CheckHomomorphicMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckHomomorphicMap_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b7ed(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_165e(
        this: *mut Self,
        k: *mut *mut CheckInstanceType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckInstanceType_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3b1e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0ab0(
        this: *mut Self,
        k: *mut *mut CheckInt32Condition,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckInt32Condition_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_bc61(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_25f2(
        this: *mut Self,
        k: *mut *mut CheckInt32IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckInt32IsSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5e2e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ed0f(
        this: *mut Self,
        k: *mut *mut CheckIntPtrIsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckIntPtrIsSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8f5a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d279(
        this: *mut Self,
        k: *mut *mut CheckJSDataViewBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckJSDataViewBounds_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_439c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f625(
        this: *mut Self,
        k: *mut *mut CheckJSReceiverOrNullOrUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_3ff0(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_aec6(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f1ea(
        this: *mut Self,
        k: *mut *mut CheckMaglevType,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckMaglevType_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_eb4d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckMaps_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckMaps,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckMaps_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckMaps_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ec27(
        this: *mut Self,
        k: *mut *mut CheckMapsWithAlreadyLoadedMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_cba4(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_85d7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8368(
        this: *mut Self,
        k: *mut *mut CheckMapsWithMigration,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckMapsWithMigration_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_55db(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b9d1(
        this: *mut Self,
        k: *mut *mut CheckMapsWithMigrationAndDeopt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_244a(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4584(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1bb8(
        this: *mut Self,
        k: *mut *mut CheckNotHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckNotHole_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9e73(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3172(
        this: *mut Self,
        k: *mut *mut CheckNotUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckNotUndefined_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_79e0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckNumber_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckNumber_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckNumber_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckSmi_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckSmi_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckString_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckString_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6355(
        this: *mut Self,
        k: *mut *mut CheckStringOrOddball,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckStringOrOddball_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_df64(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0ec9(
        this: *mut Self,
        k: *mut *mut CheckStringOrStringWrapper,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckStringOrStringWrapper_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ada1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckSymbol_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckSymbol,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckSymbol_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckSymbol_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2b12(
        this: *mut Self,
        k: *mut *mut CheckTypedArrayBounds,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckTypedArrayBounds_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_34df(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7443(
        this: *mut Self,
        k: *mut *mut CheckTypedArrayValid,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckTypedArrayValid_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9273(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_91dd(
        this: *mut Self,
        k: *mut *mut CheckUint32IsSmi,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckUint32IsSmi_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f1d1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_CheckValue_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut CheckValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_CheckValue_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9cab(
        this: *mut Self,
        k: *mut *mut CheckValueEqualsInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckValueEqualsInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9432(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5a58(
        this: *mut Self,
        k: *mut *mut CheckValueEqualsString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckValueEqualsString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8183(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d8be(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6457(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ad28(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ce68(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5850(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_21f8(
        this: *mut Self,
        k: *mut *mut CheckedFloat64ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedFloat64ToUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8f46(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_74d8(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedHoleyFloat64ToFloat64_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_c5b5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_84dd(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedHoleyFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3c0b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5b08(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_a8de(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_32bf(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_74a1(
        this: *mut Self,
        k: *mut *mut CheckedHoleyFloat64ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedHoleyFloat64ToUint32_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_fed9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_118a(
        this: *mut Self,
        k: *mut *mut CheckedInt32ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedInt32ToUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3ea1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0241(
        this: *mut Self,
        k: *mut *mut CheckedIntPtrToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedIntPtrToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_92cf(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0975(
        this: *mut Self,
        k: *mut *mut CheckedIntPtrToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedIntPtrToUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8446(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8df9(
        this: *mut Self,
        k: *mut *mut CheckedInternalizedString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedInternalizedString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ce7c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_da0b(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_8772(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_bf31(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_90fc(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_1f93(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8784(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_833c(
        this: *mut Self,
        k: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_6f4d(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ac3a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_67a9(
        this: *mut Self,
        k: *mut *mut CheckedNumberToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedNumberToFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f555(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b617(
        this: *mut Self,
        k: *mut *mut CheckedNumberToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedNumberToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9ac7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4f83(
        this: *mut Self,
        k: *mut *mut CheckedObjectToIndex,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedObjectToIndex_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f5ff(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a0ac(
        this: *mut Self,
        k: *mut *mut CheckedSmiDecrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiDecrement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c063(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0315(
        this: *mut Self,
        k: *mut *mut CheckedSmiIncrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiIncrement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ee28(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7865(
        this: *mut Self,
        k: *mut *mut CheckedSmiSizedInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiSizedInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_efbb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_23b2(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiTagFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_aa6b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3278(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiTagHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b42d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1009(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiTagInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_fadc(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_82fe(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagIntPtr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiTagIntPtr_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2212(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ea99(
        this: *mut Self,
        k: *mut *mut CheckedSmiTagUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiTagUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_19b7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6c51(
        this: *mut Self,
        k: *mut *mut CheckedSmiUntag,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedSmiUntag_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a50c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_bdb5(
        this: *mut Self,
        k: *mut *mut CheckedUint32ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckedUint32ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2fc1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d999(
        this: *mut Self,
        k: *mut *mut CheckpointedJump,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CheckpointedJump_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_030e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6028(
        this: *mut Self,
        k: *mut *mut ConsStringMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ConsStringMap_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_aaa6(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_cb7d(
        this: *mut Self,
        k: *mut *mut ConstantGapMove,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ConstantGapMove_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2060(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Construct_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Construct,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Construct_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Construct_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6630(
        this: *mut Self,
        k: *mut *mut ConstructForwardVarargs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ConstructForwardVarargs_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8ada(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1f9b(
        this: *mut Self,
        k: *mut *mut ConstructWithSpread,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ConstructWithSpread_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b9ef(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0403(
        this: *mut Self,
        k: *mut *mut ConvertHoleToUndefined,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ConvertHoleToUndefined_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ed91(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d20c(
        this: *mut Self,
        k: *mut *mut ConvertReceiver,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ConvertReceiver_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5445(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dc17(
        this: *mut Self,
        k: *mut *mut CreateArrayLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CreateArrayLiteral_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_30b1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1f9f(
        this: *mut Self,
        k: *mut *mut CreateClosure,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CreateClosure_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1c39(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b004(
        this: *mut Self,
        k: *mut *mut CreateFastArrayElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CreateFastArrayElements_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_bba9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8326(
        this: *mut Self,
        k: *mut *mut CreateFunctionContext,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CreateFunctionContext_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2747(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_def8(
        this: *mut Self,
        k: *mut *mut CreateObjectLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CreateObjectLiteral_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b056(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f7af(
        this: *mut Self,
        k: *mut *mut CreateRegExpLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_CreateRegExpLiteral_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_94bf(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ae91(
        this: *mut Self,
        k: *mut *mut CreateShallowArrayLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CreateShallowArrayLiteral_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_fbdd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3feb(
        this: *mut Self,
        k: *mut *mut CreateShallowObjectLiteral,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_CreateShallowObjectLiteral_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_83fe(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Dead_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Dead,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Dead_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Dead_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_DeadValue_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut DeadValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_DeadValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_DeadValue_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_DebugBreak_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut DebugBreak,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_DebugBreak_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_DebugBreak_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_eb0e(
        this: *mut Self,
        k: *mut *mut DefineKeyedOwnGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_DefineKeyedOwnGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_630e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8318(
        this: *mut Self,
        k: *mut *mut DefineNamedOwnGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_DefineNamedOwnGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_496e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_fac2(
        this: *mut Self,
        k: *mut *mut DeleteProperty,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_DeleteProperty_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b48d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Deopt_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Deopt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Deopt_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Deopt_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_81e5(
        this: *mut Self,
        k: *mut *mut EnsureWritableFastElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_EnsureWritableFastElements_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_39aa(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_482f(
        this: *mut Self,
        k: *mut *mut ExtendPropertiesBackingStore,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ExtendPropertiesBackingStore_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_7db2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d2bd(
        this: *mut Self,
        k: *mut *mut FastCreateClosure,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_FastCreateClosure_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5d5b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Float64Abs_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Float64Abs,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Abs_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Float64Abs_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Float64Add_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Float64Add,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Add_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Float64Add_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dc52(
        this: *mut Self,
        k: *mut *mut Float64Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Compare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4aaa(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_765f(
        this: *mut Self,
        k: *mut *mut Float64Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Constant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b42b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_92be(
        this: *mut Self,
        k: *mut *mut Float64CountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Float64CountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d6d4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_015e(
        this: *mut Self,
        k: *mut *mut Float64Divide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Divide_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_20ae(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c9ba(
        this: *mut Self,
        k: *mut *mut Float64Exponentiate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Exponentiate_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c25d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f46e(
        this: *mut Self,
        k: *mut *mut Float64Ieee754Binary,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Ieee754Binary_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_38b6(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8ef5(
        this: *mut Self,
        k: *mut *mut Float64Ieee754Unary,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Ieee754Unary_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f6d5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Float64Max_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Float64Max,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Max_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Float64Max_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Float64Min_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Float64Min,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Min_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Float64Min_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e1b5(
        this: *mut Self,
        k: *mut *mut Float64Modulus,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Modulus_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_00b2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e92f(
        this: *mut Self,
        k: *mut *mut Float64Multiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Multiply_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9569(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1458(
        this: *mut Self,
        k: *mut *mut Float64Negate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Negate_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_fa97(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5fcd(
        this: *mut Self,
        k: *mut *mut Float64Round,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Round_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ee51(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_391f(
        this: *mut Self,
        k: *mut *mut Float64RoundToFloat32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Float64RoundToFloat32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7a33(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0577(
        this: *mut Self,
        k: *mut *mut Float64SameValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64SameValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7a90(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b765(
        this: *mut Self,
        k: *mut *mut Float64SpeculateSafeAdd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Float64SpeculateSafeAdd_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d661(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Float64Sqrt_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Float64Sqrt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Sqrt_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Float64Sqrt_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_47cb(
        this: *mut Self,
        k: *mut *mut Float64Subtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64Subtract_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e231(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5cfc(
        this: *mut Self,
        k: *mut *mut Float64ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64ToBoolean_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6e00(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3b2d(
        this: *mut Self,
        k: *mut *mut Float64ToSilencedFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Float64ToSilencedFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_01fd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e035(
        this: *mut Self,
        k: *mut *mut Float64ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64ToString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b6bb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_63c0(
        this: *mut Self,
        k: *mut *mut Float64ToTagged,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Float64ToTagged_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2641(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_379e(
        this: *mut Self,
        k: *mut *mut Float64ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Float64ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ba89(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ForInNext_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut ForInNext,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ForInNext_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ForInNext_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_eb9f(
        this: *mut Self,
        k: *mut *mut ForInPrepare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ForInPrepare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cac9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3cbf(
        this: *mut Self,
        k: *mut *mut FulfillPromise,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_FulfillPromise_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cfe7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5e67(
        this: *mut Self,
        k: *mut *mut FunctionEntryStackCheck,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_FunctionEntryStackCheck_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b936(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_GapMove_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut GapMove,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GapMove_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_GapMove_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8e71(
        this: *mut Self,
        k: *mut *mut GeneratorRestoreRegister,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_GeneratorRestoreRegister_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5cc3(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8fa7(
        this: *mut Self,
        k: *mut *mut GeneratorStore,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GeneratorStore_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3535(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_GenericAdd_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut GenericAdd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericAdd_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_GenericAdd_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3c31(
        this: *mut Self,
        k: *mut *mut GenericBitwiseAnd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericBitwiseAnd_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4118(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5666(
        this: *mut Self,
        k: *mut *mut GenericBitwiseNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericBitwiseNot_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3625(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_225d(
        this: *mut Self,
        k: *mut *mut GenericBitwiseOr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericBitwiseOr_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8c1f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_623f(
        this: *mut Self,
        k: *mut *mut GenericBitwiseXor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericBitwiseXor_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d67a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0b7b(
        this: *mut Self,
        k: *mut *mut GenericDecrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericDecrement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d913(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d63d(
        this: *mut Self,
        k: *mut *mut GenericDivide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericDivide_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3896(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c34f(
        this: *mut Self,
        k: *mut *mut GenericEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_69cd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9252(
        this: *mut Self,
        k: *mut *mut GenericExponentiate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericExponentiate_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d8b7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4789(
        this: *mut Self,
        k: *mut *mut GenericGreaterThan,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericGreaterThan_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ea3c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f325(
        this: *mut Self,
        k: *mut *mut GenericGreaterThanOrEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_GenericGreaterThanOrEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_fc97(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f2bf(
        this: *mut Self,
        k: *mut *mut GenericIncrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericIncrement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ea57(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4209(
        this: *mut Self,
        k: *mut *mut GenericLessThan,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericLessThan_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a6ef(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ee5e(
        this: *mut Self,
        k: *mut *mut GenericLessThanOrEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_GenericLessThanOrEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9438(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_cdac(
        this: *mut Self,
        k: *mut *mut GenericModulus,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericModulus_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8f6a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_72f9(
        this: *mut Self,
        k: *mut *mut GenericMultiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericMultiply_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6da0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b12c(
        this: *mut Self,
        k: *mut *mut GenericNegate,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericNegate_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ca33(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5888(
        this: *mut Self,
        k: *mut *mut GenericShiftLeft,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericShiftLeft_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ed44(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a7c4(
        this: *mut Self,
        k: *mut *mut GenericShiftRight,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericShiftRight_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_fde9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6a27(
        this: *mut Self,
        k: *mut *mut GenericShiftRightLogical,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_GenericShiftRightLogical_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_bd56(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_88b2(
        this: *mut Self,
        k: *mut *mut GenericStrictEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericStrictEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5e86(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_261f(
        this: *mut Self,
        k: *mut *mut GenericSubtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GenericSubtract_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1923(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b822(
        this: *mut Self,
        k: *mut *mut GetContinuationPreservedEmbedderData,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_e1e9(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a347(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_GetIterator_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut GetIterator,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GetIterator_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_GetIterator_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b93f(
        this: *mut Self,
        k: *mut *mut GetKeyedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GetKeyedGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_eb19(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c446(
        this: *mut Self,
        k: *mut *mut GetSecondReturnedValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_GetSecondReturnedValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3999(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9737(
        this: *mut Self,
        k: *mut *mut GetTemplateObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_GetTemplateObject_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1682(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8838(
        this: *mut Self,
        k: *mut *mut HandleNoHeapWritesInterrupt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_HandleNoHeapWritesInterrupt_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_fd6b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_97d3(
        this: *mut Self,
        k: *mut *mut HasInPrototypeChain,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_HasInPrototypeChain_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_20b0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_fd33(
        this: *mut Self,
        k: *mut *mut HeapConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_HeapConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_28b2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_adf1(
        this: *mut Self,
        k: *mut *mut HoleyFloat64Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_HoleyFloat64Constant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_dd5b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4d6e(
        this: *mut Self,
        k: *mut *mut HoleyFloat64IsUndefinedOrHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_4e10(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5178(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c76b(
        this: *mut Self,
        k: *mut *mut HoleyFloat64ToTagged,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_HoleyFloat64ToTagged_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0b3c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Identity_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Identity,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Identity_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Identity_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2c23(
        this: *mut Self,
        k: *mut *mut InitialValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_InitialValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4dbd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a4f7(
        this: *mut Self,
        k: *mut *mut Int32AbsWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32AbsWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0713(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Int32Add_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Int32Add,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Add_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Int32Add_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e058(
        this: *mut Self,
        k: *mut *mut Int32AddWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32AddWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_072a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a6fd(
        this: *mut Self,
        k: *mut *mut Int32BitwiseAnd,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32BitwiseAnd_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2091(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ed70(
        this: *mut Self,
        k: *mut *mut Int32BitwiseNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32BitwiseNot_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_05c7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_f666(
        this: *mut Self,
        k: *mut *mut Int32BitwiseOr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32BitwiseOr_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3af8(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dbcd(
        this: *mut Self,
        k: *mut *mut Int32BitwiseXor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32BitwiseXor_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_95e9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3c33(
        this: *mut Self,
        k: *mut *mut Int32Compare,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Compare_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8f4e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_88c0(
        this: *mut Self,
        k: *mut *mut Int32Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Constant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f28f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_06b7(
        this: *mut Self,
        k: *mut *mut Int32CountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32CountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_211c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2864(
        this: *mut Self,
        k: *mut *mut Int32Decrement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Decrement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b807(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9e25(
        this: *mut Self,
        k: *mut *mut Int32DecrementWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32DecrementWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cd10(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Int32Divide_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Int32Divide,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Divide_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Int32Divide_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dcda(
        this: *mut Self,
        k: *mut *mut Int32DivideWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32DivideWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e9af(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8782(
        this: *mut Self,
        k: *mut *mut Int32Increment,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Increment_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_605a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_565a(
        this: *mut Self,
        k: *mut *mut Int32IncrementWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32IncrementWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cc0c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0770(
        this: *mut Self,
        k: *mut *mut Int32ModulusWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32ModulusWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b1d2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_36a4(
        this: *mut Self,
        k: *mut *mut Int32Multiply,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Multiply_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d3ad(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9206(
        this: *mut Self,
        k: *mut *mut Int32MultiplyOverflownBits,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32MultiplyOverflownBits_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ade2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2b4b(
        this: *mut Self,
        k: *mut *mut Int32MultiplyWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32MultiplyWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6944(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8ae6(
        this: *mut Self,
        k: *mut *mut Int32NegateWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32NegateWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0273(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1972(
        this: *mut Self,
        k: *mut *mut Int32ShiftLeft,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ShiftLeft_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1899(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_518b(
        this: *mut Self,
        k: *mut *mut Int32ShiftRight,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ShiftRight_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_026d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5cb0(
        this: *mut Self,
        k: *mut *mut Int32ShiftRightLogical,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32ShiftRightLogical_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1a92(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e8f3(
        this: *mut Self,
        k: *mut *mut Int32Subtract,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32Subtract_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5962(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c4db(
        this: *mut Self,
        k: *mut *mut Int32SubtractWithOverflow,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_Int32SubtractWithOverflow_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e3b9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_da76(
        this: *mut Self,
        k: *mut *mut Int32ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ToBoolean_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5b0f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6118(
        this: *mut Self,
        k: *mut *mut Int32ToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ToNumber_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f330(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ecd4(
        this: *mut Self,
        k: *mut *mut Int32ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ToString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d040(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_41d4(
        this: *mut Self,
        k: *mut *mut Int32ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Int32ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_14de(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c1e4(
        this: *mut Self,
        k: *mut *mut IntPtrConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_IntPtrConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ec8a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2423(
        this: *mut Self,
        k: *mut *mut IntPtrToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_IntPtrToBoolean_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e683(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_25de(
        this: *mut Self,
        k: *mut *mut IntPtrToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_IntPtrToNumber_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7626(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Jump_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Jump,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Jump_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Jump_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_JumpLoop_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut JumpLoop,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_JumpLoop_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_JumpLoop_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c0dd(
        this: *mut Self,
        k: *mut *mut LoadContextSlot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadContextSlot_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_678f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_da60(
        this: *mut Self,
        k: *mut *mut LoadContextSlotNoCells,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadContextSlotNoCells_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2146(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a418(
        this: *mut Self,
        k: *mut *mut LoadDataViewByteLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadDataViewByteLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_dce3(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_bf7b(
        this: *mut Self,
        k: *mut *mut LoadDataViewDataPointer,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadDataViewDataPointer_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_a7d5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6da3(
        this: *mut Self,
        k: *mut *mut LoadDictionaryField,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadDictionaryField_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8662(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3ef3(
        this: *mut Self,
        k: *mut *mut LoadDoubleConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_84fa(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_08dc(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b1a4(
        this: *mut Self,
        k: *mut *mut LoadDoubleDataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadDoubleDataViewElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2a2f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b228(
        this: *mut Self,
        k: *mut *mut LoadDoubleTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadDoubleTypedArrayElement_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_73a2(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9069(
        this: *mut Self,
        k: *mut *mut LoadEnumCacheLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadEnumCacheLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8bad(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2276(
        this: *mut Self,
        k: *mut *mut LoadFixedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadFixedArrayElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2f4e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dae7(
        this: *mut Self,
        k: *mut *mut LoadFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadFixedDoubleArrayElement_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_4591(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_LoadFloat64_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut LoadFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_LoadFloat64_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_LoadGlobal_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut LoadGlobal,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadGlobal_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_LoadGlobal_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6f1a(
        this: *mut Self,
        k: *mut *mut LoadHoleyFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_bcff(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e5fe(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_LoadInt32_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut LoadInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_LoadInt32_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6df3(
        this: *mut Self,
        k: *mut *mut LoadInt32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadInt32DataViewElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e6f0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b306(
        this: *mut Self,
        k: *mut *mut LoadNamedFromSuperGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadNamedFromSuperGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8d46(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4f11(
        this: *mut Self,
        k: *mut *mut LoadNamedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadNamedGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ea50(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8dc1(
        this: *mut Self,
        k: *mut *mut LoadSignedIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ef4b(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_11ae(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_43cd(
        this: *mut Self,
        k: *mut *mut LoadSignedIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_cbf1(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b08e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_736b(
        this: *mut Self,
        k: *mut *mut LoadTaggedField,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::container_internal_find_or_prepare_insert_LoadTaggedField_ptr_LoadTaggedField_ptr_ref_4048_8986d(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_94f5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6b60(
        this: *mut Self,
        k: *mut *mut LoadTaggedFieldByFieldIndex,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadTaggedFieldByFieldIndex_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_0f37(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5718(
        this: *mut Self,
        k: *mut *mut LoadTypedArrayLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LoadTypedArrayLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_aa40(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1f5f(
        this: *mut Self,
        k: *mut *mut LoadUint32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_LoadUint32DataViewElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7b3a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3a26(
        this: *mut Self,
        k: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_1d9e(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_10dd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6094(
        this: *mut Self,
        k: *mut *mut LoadUnsignedIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_793b(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_109f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_LogicalNot_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut LogicalNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_LogicalNot_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_LogicalNot_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_79e3(
        this: *mut Self,
        k: *mut *mut MajorGCForCompilerTesting,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_MajorGCForCompilerTesting_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5727(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e096(
        this: *mut Self,
        k: *mut *mut MapPrototypeGet,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_MapPrototypeGet_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5895(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_518a(
        this: *mut Self,
        k: *mut *mut MapPrototypeGetInt32Key,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_MapPrototypeGetInt32Key_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_39d7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_688b(
        this: *mut Self,
        k: *mut *mut MaybeGrowFastElements,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_MaybeGrowFastElements_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c8dc(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4506(
        this: *mut Self,
        k: *mut *mut MigrateMapIfNeeded,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_MigrateMapIfNeeded_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0543(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4f6a(
        this: *mut Self,
        k: *mut *mut NewConsString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_NewConsString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0dcb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d486(
        this: *mut Self,
        k: *mut *mut NumberToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_NumberToString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3480(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6d05(
        this: *mut Self,
        k: *mut *mut ObjectIsArray,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ObjectIsArray_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3e9d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7e69(
        this: *mut Self,
        k: *mut *mut ProcessWasmArgument,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ProcessWasmArgument_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_21a8(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9683(
        this: *mut Self,
        k: *mut *mut ReduceInterruptBudgetForLoop,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ReduceInterruptBudgetForLoop_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_b749(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4aa9(
        this: *mut Self,
        k: *mut *mut ReduceInterruptBudgetForReturn,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_58f4(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4da5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_aa81(
        this: *mut Self,
        k: *mut *mut RegisterInput,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_RegisterInput_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d381(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_RestLength_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut RestLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_RestLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_RestLength_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Retain_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Retain,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Retain_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Retain_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Return_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Return,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Return_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Return_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_52ed(
        this: *mut Self,
        k: *mut *mut ReturnedValue,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ReturnedValue_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8738(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_40ff(
        this: *mut Self,
        k: *mut *mut RootConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_RootConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c901(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c44b(
        this: *mut Self,
        k: *mut *mut SetContinuationPreservedEmbedderData,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ebb0(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_505a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_454e(
        this: *mut Self,
        k: *mut *mut SetKeyedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SetKeyedGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_19d0(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6423(
        this: *mut Self,
        k: *mut *mut SetNamedGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SetNamedGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8c8b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9d1b(
        this: *mut Self,
        k: *mut *mut SetPendingMessage,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SetPendingMessage_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d319(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_3f0d(
        this: *mut Self,
        k: *mut *mut SetPrototypeHas,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SetPrototypeHas_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7253(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_SmiConstant_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut SmiConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SmiConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_SmiConstant_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_SmiToString_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut SmiToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_SmiToString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_SmiToString_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ba98(
        this: *mut Self,
        k: *mut *mut StoreContextSlotWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_6a0a(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_be97(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_575c(
        this: *mut Self,
        k: *mut *mut StoreDoubleConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_d953(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2f9a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1234(
        this: *mut Self,
        k: *mut *mut StoreDoubleDataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreDoubleDataViewElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2c76(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ee65(
        this: *mut Self,
        k: *mut *mut StoreDoubleTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreDoubleTypedArrayElement_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_393b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5cef(
        this: *mut Self,
        k: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_a139(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_477c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_d5db(
        this: *mut Self,
        k: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_1b99(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6c96(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_19ea(
        this: *mut Self,
        k: *mut *mut StoreFixedDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreFixedDoubleArrayElement_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_8425(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_edb5(
        this: *mut Self,
        k: *mut *mut StoreFixedDoubleArrayHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreFixedDoubleArrayHole_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f3ee(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c40e(
        this: *mut Self,
        k: *mut *mut StoreFixedHoleyDoubleArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_2665(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c363(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_59a9(
        this: *mut Self,
        k: *mut *mut StoreFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_12b7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9013(
        this: *mut Self,
        k: *mut *mut StoreFloat64ContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreFloat64ContextCell_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d864(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StoreGlobal_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StoreGlobal,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreGlobal_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StoreGlobal_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6209(
        this: *mut Self,
        k: *mut *mut StoreInArrayLiteralGeneric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreInArrayLiteralGeneric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7c29(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StoreInt32_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StoreInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StoreInt32_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c893(
        this: *mut Self,
        k: *mut *mut StoreInt32ContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreInt32ContextCell_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7bcb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4f03(
        this: *mut Self,
        k: *mut *mut StoreInt32DataViewElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreInt32DataViewElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_9dbc(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_cc3a(
        this: *mut Self,
        k: *mut *mut StoreIntConstantTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_9466(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8e0b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c6bb(
        this: *mut Self,
        k: *mut *mut StoreIntTypedArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StoreIntTypedArrayElement_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4d79(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StoreMap_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StoreMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreMap_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StoreMap_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b0f5(
        this: *mut Self,
        k: *mut *mut StoreSmiContextCell,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StoreSmiContextCell_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f8bf(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dbb8(
        this: *mut Self,
        k: *mut *mut StoreTaggedFieldNoWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_7fec(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7826(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e9bb(
        this: *mut Self,
        k: *mut *mut StoreTaggedFieldWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_af93(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_663b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1816(
        this: *mut Self,
        k: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_5a3f(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_45c4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StringAt_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StringAt,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringAt_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StringAt_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c9ce(
        this: *mut Self,
        k: *mut *mut StringConcat,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringConcat_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3ff5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StringEqual_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StringEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StringEqual_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c705(
        this: *mut Self,
        k: *mut *mut StringIndexOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringIndexOf_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_17d9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9d42(
        this: *mut Self,
        k: *mut *mut StringLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0d2c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_65d0(
        this: *mut Self,
        k: *mut *mut StringLocaleCompareIntl,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_StringLocaleCompareIntl_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b40a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_StringSlice_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut StringSlice,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringSlice_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_StringSlice_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_35de(
        this: *mut Self,
        k: *mut *mut StringSubstring,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_StringSubstring_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_0964(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Switch_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Switch,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Switch_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Switch_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4eb8(
        this: *mut Self,
        k: *mut *mut TaggedCountLeadingZeros,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_TaggedCountLeadingZeros_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ec9d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_TaggedEqual_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut TaggedEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TaggedEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_TaggedEqual_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8802(
        this: *mut Self,
        k: *mut *mut TaggedIndexConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TaggedIndexConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_84f5(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_efa4(
        this: *mut Self,
        k: *mut *mut TaggedNotEqual,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TaggedNotEqual_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f650(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5ee3(
        this: *mut Self,
        k: *mut *mut TestInstanceOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TestInstanceOf_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c49e(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_TestTypeOf_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut TestTypeOf,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TestTypeOf_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_TestTypeOf_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b38d(
        this: *mut Self,
        k: *mut *mut TestUndetectable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TestUndetectable_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6fff(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Throw_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Throw,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Throw_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Throw_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ee9a(
        this: *mut Self,
        k: *mut *mut ThrowIfNotCallable,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ThrowIfNotCallable_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ac69(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_a46a(
        this: *mut Self,
        k: *mut *mut ThrowIfNotSuperConstructor,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_ThrowIfNotSuperConstructor_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_41bb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_409a(
        this: *mut Self,
        k: *mut *mut ThrowReferenceErrorIfTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ThrowReferenceErrorIfTdzHole_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_dd29(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_dd39(
        this: *mut Self,
        k: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_035c(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7dce(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_1fc2(
        this: *mut Self,
        k: *mut *mut ThrowSuperNotCalledIfTdzHole,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ThrowSuperNotCalledIfTdzHole_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_bc59(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ToBoolean_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut ToBoolean,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToBoolean_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ToBoolean_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2e06(
        this: *mut Self,
        k: *mut *mut ToBooleanLogicalNot,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToBooleanLogicalNot_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_58dd(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ToName_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut ToName,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToName_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ToName_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_896d(
        this: *mut Self,
        k: *mut *mut ToNumberOrNumeric,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToNumberOrNumeric_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_3ee7(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ToObject_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut ToObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToObject_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ToObject_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ToString_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut ToString,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_ToString_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ToString_ptr_ref_Snapshot_ref(
                this as *mut raw_hash_set_34eb,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_92ac(
        this: *mut Self,
        k: *mut *mut TransitionAndStoreArrayElement,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_f8d8(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b3ba(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9062(
        this: *mut Self,
        k: *mut *mut TransitionElementsKind,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_TransitionElementsKind_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_33f3(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2754(
        this: *mut Self,
        k: *mut *mut TransitionElementsKindOrCheckMap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_8d47(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d8aa(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_Trap_ptr_ref_Snapshot_ref(
        this: *mut Self,
        k: *mut *mut Trap,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Trap_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_Trap_ptr_ref_Snapshot_ref(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_36a5(
        this: *mut Self,
        k: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_d8c8(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_cd55(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6f32(
        this: *mut Self,
        k: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_2b2d(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_172d(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c50d(
        this: *mut Self,
        k: *mut *mut TruncateFloat64AsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_680c(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_ee2c(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5ef0(
        this: *mut Self,
        k: *mut *mut TruncateFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_TruncateFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b338(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0ac7(
        this: *mut Self,
        k: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_d413(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_8f39(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_0f0d(
        this: *mut Self,
        k: *mut *mut TruncateHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TruncateHoleyFloat64ToInt32_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_8fa9(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b891(
        this: *mut Self,
        k: *mut *mut TruncateUint32ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_TruncateUint32ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_771f(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_6efc(
        this: *mut Self,
        k: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_7b7a(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_05d4(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9ac5(
        this: *mut Self,
        k: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_4771(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_aa27(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_87d5(
        this: *mut Self,
        k: *mut *mut TrustedConstant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TrustedConstant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1e30(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_e13b(
        this: *mut Self,
        k: *mut *mut TurbofanStaticAssert,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_TurbofanStaticAssert_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b789(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_ec43(
        this: *mut Self,
        k: *mut *mut Uint32Constant,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Uint32Constant_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_2e77(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_56e6(
        this: *mut Self,
        k: *mut *mut Uint32ToNumber,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Uint32ToNumber_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_09ca(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_47c4(
        this: *mut Self,
        k: *mut *mut Uint32ToUint8Clamped,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_Uint32ToUint8Clamped_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e663(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_42d9(
        this: *mut Self,
        k: *mut *mut UnsafeFloat64ToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeFloat64ToHoleyFloat64_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_400b(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c598(
        this: *mut Self,
        k: *mut *mut UnsafeFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_4249(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_b841(
        this: *mut Self,
        k: *mut *mut UnsafeHoleyFloat64ToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeHoleyFloat64ToFloat64_ptr(
            this as *mut raw_hash_set_34eb,
            k,
        );
        if res.second {
            raw_hash_set_34eb::emplace_at_82ad(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4b4c(
        this: *mut Self,
        k: *mut *mut UnsafeHoleyFloat64ToInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_UnsafeHoleyFloat64ToInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1eba(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_2fe5(
        this: *mut Self,
        k: *mut *mut UnsafeInt32ToUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeInt32ToUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1a18(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7fb9(
        this: *mut Self,
        k: *mut *mut UnsafeNumberOrOddballToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_07fc(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7227(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9d99(
        this: *mut Self,
        k: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_7342(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_75bb(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_9922(
        this: *mut Self,
        k: *mut *mut UnsafeNumberToFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_UnsafeNumberToFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_c5a1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5c2e(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiTagFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_5b43(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8ec4(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagHoleyFloat64,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res =
            raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiTagHoleyFloat64_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_7b85(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_7ba3(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagInt32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiTagInt32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_d762(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8eef(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagIntPtr,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiTagIntPtr_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_e036(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_c056(
        this: *mut Self,
        k: *mut *mut UnsafeSmiTagUint32,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiTagUint32_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_612a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_756b(
        this: *mut Self,
        k: *mut *mut UnsafeSmiUntag,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnsafeSmiUntag_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b091(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_41e4(
        this: *mut Self,
        k: *mut *mut UnwrapStringWrapper,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UnwrapStringWrapper_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_1da1(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_5d5b(
        this: *mut Self,
        k: *mut *mut UpdateJSArrayLength,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_UpdateJSArrayLength_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_6424(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_8059(
        this: *mut Self,
        k: *mut *mut VirtualObject,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_VirtualObject_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_f166(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl_4f4f(
        this: *mut Self,
        k: *mut *mut WeakMapPrototypeGet,
        v: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) -> pair<raw_hash_set_34eb_iterator, bool> {
        let res = raw_hash_set_34eb::find_or_prepare_insert_WeakMapPrototypeGet_ptr(this as *mut raw_hash_set_34eb, k);
        if res.second {
            raw_hash_set_34eb::emplace_at_b61a(this as *mut raw_hash_set_34eb, res.first, k, v);
        } else {
            *FlatHashMapPolicyBase::value::<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>(
                FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(res.first),
            ) = *v;
        }
        pair::<raw_hash_set_34eb_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_34eb::non_iterable_iterator_at_slot::<map_slot_type_NodeBase_ptr_Snapshot>(
                this as *mut raw_hash_set_34eb,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_9532 {
    #[inline]
    pub unsafe fn ctor_Hash_ObjectField_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<ObjectField>,
        p3: __Cr_equal_to_7c429<ObjectField>,
        p4: ZoneAllocator_pair_const_ObjectField_Key,
    ) {
        raw_hash_set_fabf::ctor_usize_Hash_ObjectField_ref_equal_to_ObjectField(
            this as *mut raw_hash_set_fabf,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_44fa4(this: *mut Self) {
        raw_hash_set_fabf::container_internal_dtor_2abb3(this as *mut raw_hash_set_fabf);
    }

    #[inline]
    pub unsafe fn at_ObjectField_838a(this: *mut Self, key: *const ObjectField) -> *mut Key {
        let it = raw_hash_set_fabf::find_ObjectField(this as *mut raw_hash_set_fabf, key);
        if raw_hash_set_fabf::unchecked_equals(
            it,
            raw_hash_set_fabf::end::<map_slot_type<ObjectField, Key>>(this as *mut raw_hash_set_fabf),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<ObjectField, Key>(raw_hash_set_fabf::unchecked_deref(it))
    }
}

impl raw_hash_map_408a {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_f68d_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Phi>,
        p3: HashEq_Eq<*mut Phi>,
        p4: ZoneAllocator<pair_Phi_ptr_13cd>,
    ) {
        raw_hash_set_9085::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_f68d_ref(
            this as *mut raw_hash_set_9085,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_19569(this: *mut Self) {
        raw_hash_set_9085::container_internal_dtor_47e08(this as *mut raw_hash_set_9085);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_1ad38(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_9085_iterator, bool> {
        Self::container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_b5964(this, k)
    }

    #[inline]
    pub unsafe fn at_Phi_ptr_7722(
        this: *const Self,
        key: *const *mut Phi,
    ) -> *const SnapshotTableKey<*mut ValueNode, NoKeyData> {
        let it = raw_hash_set_9085::container_internal_find_T_const_3522_104d1(this as *const raw_hash_set_9085, key);
        if raw_hash_set_9085::unchecked_equals_const_iterator(
            it,
            raw_hash_set_9085::end_const::<map_slot_type_Phi_ptr_2336>(this as *const raw_hash_set_9085),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_673::<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>(
            raw_hash_set_9085::unchecked_deref_const_iterator(it),
        )
    }

    #[inline]
    pub unsafe fn op_index_Phi_ptr_ref_d1db(
        this: *mut Self,
        key: *mut *mut Phi,
    ) -> *mut SnapshotTableKey<*mut ValueNode, NoKeyData> {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>(
            raw_hash_set_9085::unchecked_deref(
                Self::container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_1ad38(this, key).first,
            ),
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_b5964(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_9085_iterator, bool> {
        let res = raw_hash_set_9085::container_internal_find_or_prepare_insert_Phi_ptr_Phi_ptr_ref_4048_6f53f(
            this as *mut raw_hash_set_9085,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_9085::emplace_at_e452(
                this as *mut raw_hash_set_9085,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut Phi>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_9085_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_9085::non_iterable_iterator_at_slot::<map_slot_type_Phi_ptr_2336>(
                this as *mut raw_hash_set_9085,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_9039 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_Phi_ptr_Phi_ptr_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Phi>,
        p3: HashEq_Eq<*mut Phi>,
        p4: ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ) {
        raw_hash_set_20a8::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__51b36(
            this as *mut raw_hash_set_20a8,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_09eeb(this: *mut Self) {
        raw_hash_set_20a8::container_internal_dtor_91f3b(this as *mut raw_hash_set_20a8);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_c3edf(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_20a8_iterator, bool> {
        Self::container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_13925(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_Phi_ptr_0_0(
        this: *mut Self,
        k: *const *mut Phi,
    ) -> pair<raw_hash_set_20a8_iterator, bool> {
        Self::container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_fe002(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Phi_ptr_ref_0490(this: *mut Self, key: *mut *mut Phi) -> *mut *mut Phi {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Phi, *mut Phi>(raw_hash_set_20a8::unchecked_deref(
            Self::container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_c3edf(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn op_index_Phi_ptr_6e0c(this: *mut Self, key: *const *mut Phi) -> *mut *mut Phi {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut Phi, *mut Phi>(raw_hash_set_20a8::unchecked_deref(
            Self::try_emplace_Phi_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_13925(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_20a8_iterator, bool> {
        let res = raw_hash_set_20a8::container_internal_find_or_prepare_insert_Phi_ptr_Phi_ptr_ref_4048_03fbb(
            this as *mut raw_hash_set_20a8,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_20a8::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_20a8,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut Phi>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_20a8_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_20a8::non_iterable_iterator_at_slot::<map_slot_type<*mut Phi, *mut Phi>>(
                this as *mut raw_hash_set_20a8,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_fe002(
        this: *mut Self,
        k: *const *mut Phi,
    ) -> pair<raw_hash_set_20a8_iterator, bool> {
        let res = raw_hash_set_20a8::container_internal_find_or_prepare_insert_Phi_ptr_Phi_ptr_ref_4048_03fbb(
            this as *mut raw_hash_set_20a8,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_20a8::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_ce0d7(
                this as *mut raw_hash_set_20a8,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Phi>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_20a8_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_20a8::non_iterable_iterator_at_slot::<map_slot_type<*mut Phi, *mut Phi>>(
                this as *mut raw_hash_set_20a8,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_2057 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_ValueNode_ptr_isize_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_pair_const_ValueNode_ptr_isize,
    ) {
        raw_hash_set_f401::container_internal_ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_pair_const__c8bfd(
            this as *mut raw_hash_set_f401,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_0b34f(this: *mut Self) {
        raw_hash_set_f401::container_internal_dtor_962b3(this as *mut raw_hash_set_f401);
    }
}

impl raw_hash_map_b25f {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_40c4_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_40c4,
    ) {
        raw_hash_set_b329::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_40c4_ref(
            this as *mut raw_hash_set_b329,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_64079(this: *mut Self) {
        raw_hash_set_b329::container_internal_dtor_b4160(this as *mut raw_hash_set_b329);
    }
}

impl raw_hash_map_d3fc {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_3672_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_3672,
    ) {
        raw_hash_set_8b9b::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_3672_ref(
            this as *mut raw_hash_set_8b9b,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn container_internal_dtor_42f03(this: *mut Self) {
        raw_hash_set_8b9b::container_internal_dtor_9f65b(this as *mut raw_hash_set_8b9b);
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_45ade(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        Self::container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_85e76(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_ref_0_0(
        this: *mut Self,
        k: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        Self::try_emplace_impl_ValueNode_ptr_ref(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_ValueNode_ptr_0_0(
        this: *mut Self,
        k: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        Self::try_emplace_impl_ValueNode_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_Phi_ptr_ref_8bae(this: *mut Self, key: *mut *mut Phi) -> *mut *mut ValueNode {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut ValueNode, *mut ValueNode>(raw_hash_set_8b9b::unchecked_deref(
            Self::container_internal_try_emplace_Phi_ptr_ref_0_0_Phi_ptr_ref_236_45ade(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn op_index_3149(this: *mut Self, key: *mut *mut ValueNode) -> *mut *mut ValueNode {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut ValueNode, *mut ValueNode>(raw_hash_set_8b9b::unchecked_deref(
            Self::try_emplace_ValueNode_ptr_ref_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn op_index_ValueNode_ptr_2e69(this: *mut Self, key: *mut *mut ValueNode) -> *mut *mut ValueNode {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*mut ValueNode, *mut ValueNode>(raw_hash_set_8b9b::unchecked_deref(
            Self::try_emplace_ValueNode_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_Phi_ptr_ref_Phi_ptr_ref_378_85e76(
        this: *mut Self,
        k: *mut *mut Phi,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        let res = raw_hash_set_8b9b::container_internal_find_or_prepare_insert_Phi_ptr_Phi_ptr_ref_4048_2a098(
            this as *mut raw_hash_set_8b9b,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_8b9b::emplace_at_07f5(
                this as *mut raw_hash_set_8b9b,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut Phi>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_8b9b_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_8b9b::non_iterable_iterator_at_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(
                this as *mut raw_hash_set_8b9b,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_ValueNode_ptr_ref(
        this: *mut Self,
        k: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        let res =
            raw_hash_set_8b9b::container_internal_find_or_prepare_insert_ValueNode_ptr_ValueNode_ptr_ref_4048_c74af(
                this as *mut raw_hash_set_8b9b,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_8b9b::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_8b9b,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut *mut ValueNode>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_8b9b_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_8b9b::non_iterable_iterator_at_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(
                this as *mut raw_hash_set_8b9b,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_ValueNode_ptr(
        this: *mut Self,
        k: *mut *mut ValueNode,
    ) -> pair<raw_hash_set_8b9b_iterator, bool> {
        let res =
            raw_hash_set_8b9b::container_internal_find_or_prepare_insert_ValueNode_ptr_ValueNode_ptr_ref_4048_c74af(
                this as *mut raw_hash_set_8b9b,
                k,
            );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            raw_hash_set_8b9b::container_internal_emplace_at_T_piecewise_construct_t_ref_T_tuple_ref_4063_62897(
                this as *mut raw_hash_set_8b9b,
                res.first,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut ValueNode>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::<raw_hash_set_8b9b_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_8b9b::non_iterable_iterator_at_slot::<map_slot_type<*mut ValueNode, *mut ValueNode>>(
                this as *mut raw_hash_set_8b9b,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_869e {
    #[inline]
    pub unsafe fn try_emplace_const_HeapObjectHeader_ptr_0_0(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<raw_hash_set_4bd7_iterator, bool> {
        Self::try_emplace_impl_const_HeapObjectHeader_ptr(this, k)
    }

    #[inline]
    pub unsafe fn op_index_9e60(this: *mut Self, key: *mut *const HeapObjectHeader) -> *mut *mut HeapEntry {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<*const HeapObjectHeader, *mut HeapEntry>(raw_hash_set_4bd7::unchecked_deref(
            Self::try_emplace_const_HeapObjectHeader_ptr_0_0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl_const_HeapObjectHeader_ptr(
        this: *mut Self,
        k: *mut *const HeapObjectHeader,
    ) -> pair<raw_hash_set_4bd7_iterator, bool> {
        let res = raw_hash_set_4bd7::container_internal_find_or_prepare_insert_const_HeapObjectHeader_ptr_HeapObjectHeader_ptr_ref_4048_2011d(this as *mut raw_hash_set_4bd7, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_4bd7::container_internal_emplace_at_T_T_T_4063_5a73b(
                this as *mut raw_hash_set_4bd7,
                res.first,
                k,
                &mut std::ptr::null_mut::<HeapEntry>(),
            );
        }
        pair::<raw_hash_set_4bd7_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_4bd7::non_iterable_iterator_at_slot::<map_slot_type<*const HeapObjectHeader, *mut HeapEntry>>(
                this as *mut raw_hash_set_4bd7,
                res.first,
            ),
            res.second,
        )
    }
}

impl raw_hash_map_34be {
    #[inline]
    pub unsafe fn container_internal_try_emplace_i32_0_0_i32_ref_257_7ace0(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_3816_iterator, bool> {
        Self::container_internal_try_emplace_impl_i32_ref_i32_ref_378_65c6e(this, k)
    }

    #[inline]
    pub unsafe fn op_index_i32_a538(this: *mut Self, key: *const i32) -> *mut *mut HeapEntry {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value::<i32, *mut HeapEntry>(raw_hash_set_3816::unchecked_deref(
            Self::container_internal_try_emplace_i32_0_0_i32_ref_257_7ace0(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn container_internal_try_emplace_impl_i32_ref_i32_ref_378_65c6e(
        this: *mut Self,
        k: *const i32,
    ) -> pair<raw_hash_set_3816_iterator, bool> {
        let res = raw_hash_set_3816::container_internal_find_or_prepare_insert_i32_i32_ref_4048_ee841(
            this as *mut raw_hash_set_3816,
            k,
        );
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_3816::container_internal_emplace_at_T_T_T_4063_619b5(
                this as *mut raw_hash_set_3816,
                res.first,
                k,
                &mut std::ptr::null_mut::<HeapEntry>(),
            );
        }
        pair::<raw_hash_set_3816_iterator, bool>::__Cr_new_T_T_155_a811d(
            raw_hash_set_3816::non_iterable_iterator_at_slot::<map_slot_type<i32, *mut HeapEntry>>(
                this as *mut raw_hash_set_3816,
                res.first,
            ),
            res.second,
        )
    }
}

impl container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_u32_Snapshot> {
    #[inline]
    pub unsafe fn at_u32_7f64(this: *mut Self, key: *const u32) -> *mut SnapshotTable_Snapshot<*mut ValueNode> {
        let it = container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::find_u32_ref(
            this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_u32_Snapshot>,
            key,
        );
        if container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::unchecked_equals(
            it,
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::end::<map_slot_type_u32_Snapshot>(
                this as *mut container_internal_raw_hash_set_60269<FlatHashMapPolicy_u32_Snapshot>,
            ),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<u32, SnapshotTable_Snapshot<*mut ValueNode>>(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::unchecked_deref(it),
        )
    }
}

impl raw_hash_map_991b {
    #[inline]
    pub unsafe fn at_WasmCodePointer_7cda(this: *const Self, key: *const WasmCodePointer) -> *const u32 {
        let it = raw_hash_set_acbb::find_WasmCodePointer_const(this as *const raw_hash_set_acbb, key);
        if raw_hash_set_acbb::unchecked_equals_const_iterator(
            it,
            raw_hash_set_acbb::end_const::<map_slot_type<WasmCodePointer, u32>>(this as *const raw_hash_set_acbb),
        ) {
            ThrowStdOutOfRange(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_673::<WasmCodePointer, u32>(raw_hash_set_acbb::unchecked_deref_const_iterator(it))
    }
}
