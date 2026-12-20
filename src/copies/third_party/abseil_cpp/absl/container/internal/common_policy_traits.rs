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

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList_ed9f;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_None_, V_String_};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, MemoryAddress};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_Snapshot, Key, SnapshotTableKey_0019, SnapshotTableKey_MapMaskAndOr_NoKeyData,
    SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData, SnapshotTable_ValueNode_ptr_Snapshot,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_NormalPage_ptr_7e188, __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
    __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2, __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
    allocator_1d69, allocator_1ef3, allocator_4abe, allocator_5983, allocator_684c, allocator_8e21, allocator_9bdd,
    allocator_HeapObjectHeader_ptr, allocator_Isolate_ptr, allocator_Tagged_String_, allocator_VirtualObject_ptr,
    allocator_bcf2, allocator_const_AstRawString_ptr, allocator_const_HeapObjectHeader_ptr,
    allocator_const_PackNode_ptr, allocator_d3c4, allocator_i32, allocator_pair_const_BasePage_ptr_isize,
    allocator_pair_const_NodeBase_ptr_NodeInfo, allocator_pair_const_WasmCodePointer_u32,
    allocator_pair_const_i32_HeapEntry_ptr, allocator_pair_const_string_HeapEntry_ptr,
    allocator_pair_const_u32_HeapEntry_ptr, allocator_pair_const_u32_RegallocLoopInfo,
    allocator_pair_const_u32_SmallVector_u8_8, allocator_pair_const_u32_Snapshot,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::src::copies::lib::__new::launder::{
    launder_4f2e, launder_BasicBlock_ptr, launder_DeoptFrame_ptr, launder_HeapObjectHeader_ptr, launder_Isolate_ptr,
    launder_NormalPage_ptr, launder_Phi_ptr, launder_Tagged_String_, launder_V_None_, launder_ValueNode_ptr,
    launder_VirtualObject_ptr, launder_const_AstRawString_ptr, launder_const_HeapObjectHeader_ptr,
    launder_const_PackNode_ptr, launder_i32, launder_u32,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_AllocateOp_ptr_u32_4874b, __Cr_pair_const_AstRawString_ptr_i32_f9723,
    __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca, __Cr_pair_const_OpIndex_BaseData_24360,
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_4f041,
    __Cr_pair_const_i32_GapMoveTargets_a75c9, pair_1028, pair_1880, pair_30cd, pair_36f9, pair_3fd4, pair_43c8,
    pair_48b0, pair_4984, pair_49fb, pair_61f4, pair_6e77, pair_71a7, pair_8932, pair_895c, pair_ElidedStringPart_2c67,
    pair_OpIndex_i32, pair_Register_i32, pair_a287, pair_a4f4, pair_af3d, pair_b2d4, pair_b972,
    pair_const_BasePage_ptr_isize, pair_const_BlockIndex_035c, pair_const_Block_ptr_BlockPhis,
    pair_const_NodeBase_ptr_Snapshot, pair_const_ObjectField_Key, pair_const_OpIndex_0ba2, pair_const_OpIndex_22af,
    pair_const_OpIndex_54da, pair_const_OpIndex_BlockIndex, pair_const_OpIndex_Deduplicator_ptr,
    pair_const_OpIndex_ZoneVector_OpIndex, pair_const_Phi_ptr_0bc8, pair_const_Phi_ptr_Phi_ptr,
    pair_const_V_String__c781, pair_const_ValueNode_ptr_isize, pair_const_WasmCodePointer_u32, pair_const_i32_9ae8,
    pair_const_i32_HeapEntry_ptr, pair_const_string_HeapEntry_ptr, pair_const_u32_HeapEntry_ptr,
    pair_const_u32_RegallocLoopInfo, pair_const_u32_SmallVector_u8_8, pair_const_u32_Snapshot, pair_const_u32_u32,
    pair_const_usize_Handle_HeapNumber, pair_d024, pair_e08c,
};
use crate::src::copies::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
use crate::src::copies::lib::tuple::{
    __Cr_tuple_AllocateOp_ptr_ref_28f9e, __Cr_tuple_AllocateOp_ptr_ref_95c9f, __Cr_tuple_BasicBlock_ptr_ref_6e816,
    __Cr_tuple_BasicBlock_ptr_ref_f136f, __Cr_tuple_BasicBlock_ptr_ref_feb13,
    __Cr_tuple_InlinedAllocation_ptr_ref_59b71, __Cr_tuple_Isolate_ptr_ref_f22b8, __Cr_tuple_OpIndex_ref_edc3d,
    __Cr_tuple_Phi_ptr_ref_a99c0, __Cr_tuple_Phi_ptr_ref_dabd2, __Cr_tuple_ValueNode_ptr_ref_a0eaa,
    __Cr_tuple_ValueNode_ptr_ref_f9667, __Cr_tuple_i32_ref_42602, __Cr_tuple_u32_ref_08377, __Cr_tuple_u32_ref_e6c8d,
    tuple_BlockIndex_ref, tuple_NodeBase_ptr_ref, tuple_Tagged_HeapObject_ref,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    container_internal_map_slot_type_i32_GapMoveTargets_701de,
    container_internal_map_slot_type_i32_GapMoveTargets_d166b, map_slot_policy_u32_SmallVector_u8_8,
    map_slot_type_1216, map_slot_type_2485, map_slot_type_4a2a, map_slot_type_8f8b, map_slot_type_97c2,
    map_slot_type_BasePage_ptr_isize, map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
    map_slot_type_BasicBlock_ptr_MaybeSnapshot, map_slot_type_BasicBlock_ptr_f0bc, map_slot_type_BlockIndex_f6c8,
    map_slot_type_Block_ptr_BlockPhis, map_slot_type_DeoptFrame_ptr_pair_Register_i32, map_slot_type_Isolate_ptr_e1d7,
    map_slot_type_Isolate_ptr_vector_PooledPage, map_slot_type_MemoryAddress_ece3, map_slot_type_MutablePage_ptr_9767,
    map_slot_type_NodeBase_ptr_Snapshot, map_slot_type_ObjectField_Key, map_slot_type_OpIndex_10c9,
    map_slot_type_OpIndex_167a, map_slot_type_OpIndex_BaseData, map_slot_type_OpIndex_BlockIndex,
    map_slot_type_OpIndex_Deduplicator_ptr, map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_OpIndex_ca8e,
    map_slot_type_Phi_ptr_2336, map_slot_type_Phi_ptr_Phi_ptr, map_slot_type_V_String__7626,
    map_slot_type_ValueNode_ptr_BasicBlock_ptr, map_slot_type_ValueNode_ptr_ValueNode_ptr,
    map_slot_type_ValueNode_ptr_isize, map_slot_type_WasmCodePointer_u32, map_slot_type_a6d8, map_slot_type_c75d,
    map_slot_type_const_AllocateOp_ptr_u32, map_slot_type_const_AstRawString_ptr_i32,
    map_slot_type_const_NodeBase_ptr_NodeInfo, map_slot_type_d038, map_slot_type_ea21, map_slot_type_f3c9,
    map_slot_type_i32_HeapEntry_ptr, map_slot_type_i32_ec83, map_slot_type_pair_OpIndex_i32_36c9,
    map_slot_type_string_HeapEntry_ptr, map_slot_type_u32_HeapEntry_ptr, map_slot_type_u32_RegallocLoopInfo,
    map_slot_type_u32_SmallVector_u8_8, map_slot_type_u32_Snapshot, map_slot_type_u32_u32,
    map_slot_type_usize_Handle_HeapNumber,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_HeapNumber;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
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
use crate::src::objects::tagged::{
    Tagged_CppGCManagedBase, Tagged_CppHeapExternalObject, Tagged_ExternalString, Tagged_JSObject, Tagged_String_,
    Tagged_ea67,
};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_2b35, ZoneAllocator_3338, ZoneAllocator_3628,
    ZoneAllocator_3672, ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_5449, ZoneAllocator_5e4d,
    ZoneAllocator_6244, ZoneAllocator_6557, ZoneAllocator_6e76, ZoneAllocator_7189, ZoneAllocator_7e77,
    ZoneAllocator_9377, ZoneAllocator_93c7, ZoneAllocator_941c, ZoneAllocator_9cbb, ZoneAllocator_DeoptFrame_ptr,
    ZoneAllocator_Phi_ptr, ZoneAllocator_V_None_, ZoneAllocator_ValueNode_ptr, ZoneAllocator_de54, ZoneAllocator_e75c,
    ZoneAllocator_eebc, ZoneAllocator_f68d, ZoneAllocator_i8, ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    ZoneAllocator_pair_const_AstRawString_ptr_i32, ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ZoneAllocator_pair_const_NodeBase_ptr_Snapshot, ZoneAllocator_pair_const_ObjectField_Key,
    ZoneAllocator_pair_const_OpIndex_BlockIndex, ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ZoneAllocator_pair_const_ValueNode_ptr_isize, ZoneAllocator_pair_const_u32_u32, ZoneAllocator_u32,
    internal_ZoneAllocator_BasicBlock_ptr_34ff7, internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_076b, FlatHashMapPolicy_2488, FlatHashMapPolicy_3027, FlatHashMapPolicy_3f27,
    FlatHashMapPolicy_41c9, FlatHashMapPolicy_4b81, FlatHashMapPolicy_52c1, FlatHashMapPolicy_5feb,
    FlatHashMapPolicy_70ff, FlatHashMapPolicy_BasePage_ptr_isize, FlatHashMapPolicy_BasicBlock_ptr_2bac,
    FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr, FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot,
    FlatHashMapPolicy_BlockIndex_6995, FlatHashMapPolicy_Block_ptr_BlockPhis,
    FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32, FlatHashMapPolicy_Isolate_ptr_6324,
    FlatHashMapPolicy_Isolate_ptr_vector_PooledPage, FlatHashMapPolicy_MemoryAddress_f479,
    FlatHashMapPolicy_MutablePage_ptr_50d0, FlatHashMapPolicy_NodeBase_ptr_Snapshot, FlatHashMapPolicy_ObjectField_Key,
    FlatHashMapPolicy_OpIndex_2593, FlatHashMapPolicy_OpIndex_259d, FlatHashMapPolicy_OpIndex_6535,
    FlatHashMapPolicy_OpIndex_BaseData, FlatHashMapPolicy_OpIndex_BlockIndex,
    FlatHashMapPolicy_OpIndex_Deduplicator_ptr, FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
    FlatHashMapPolicy_Phi_ptr_04f0, FlatHashMapPolicy_Phi_ptr_Phi_ptr, FlatHashMapPolicy_V_String__6c52,
    FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr, FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr,
    FlatHashMapPolicy_ValueNode_ptr_isize, FlatHashMapPolicy_WasmCodePointer_u32,
    FlatHashMapPolicy_const_AllocateOp_ptr_u32, FlatHashMapPolicy_const_AstRawString_ptr_i32,
    FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo, FlatHashMapPolicy_d221, FlatHashMapPolicy_i32_2a0c,
    FlatHashMapPolicy_i32_HeapEntry_ptr, FlatHashMapPolicy_pair_OpIndex_i32_b5c0,
    FlatHashMapPolicy_string_HeapEntry_ptr, FlatHashMapPolicy_u32_HeapEntry_ptr,
    FlatHashMapPolicy_u32_RegallocLoopInfo, FlatHashMapPolicy_u32_Snapshot, FlatHashMapPolicy_u32_u32,
    FlatHashMapPolicy_usize_Handle_HeapNumber, container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4,
    container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_BasicBlock_ptr, FlatHashSetPolicy_DeoptFrame_ptr, FlatHashSetPolicy_HeapObjectHeader_ptr,
    FlatHashSetPolicy_Isolate_ptr, FlatHashSetPolicy_NormalPage_ptr, FlatHashSetPolicy_Phi_ptr,
    FlatHashSetPolicy_Tagged_String_, FlatHashSetPolicy_V_None_, FlatHashSetPolicy_ValueNode_ptr,
    FlatHashSetPolicy_VirtualObject_ptr, FlatHashSetPolicy_const_AstRawString_ptr,
    FlatHashSetPolicy_const_HeapObjectHeader_ptr, FlatHashSetPolicy_const_PackNode_ptr, FlatHashSetPolicy_f50e,
    FlatHashSetPolicy_i32, FlatHashSetPolicy_u32,
};

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_a935 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d023 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_34a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3251 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_c855 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_488b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_709a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_7196 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9ab1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_526c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8dfa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_94c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_afba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8e66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1742 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_03ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fcfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1ae7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_4f21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5079 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9ac8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_322b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_cfd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fffa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5b46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2708 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d2a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_08f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_85b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fbd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_36c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3ffd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_482f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_6ec9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_44a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8aae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d0e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_ab43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_c5ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_b4a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9679 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_641a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_57a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_56b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_313e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e84d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_4c55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5e14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3486 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_a8bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9032 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d9b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_70d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2f96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_V_None_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_12d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e33d {
    pub _empty: u8,
}

impl common_policy_traits_a935 {
    // PRECONDITION: `slot` is UNINITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_d472(
        alloc_: *mut allocator_8e21,
        slot: *mut map_slot_type_ea21,
        args: *mut *const HeapObjectHeader,
        args_4: *mut TraceDescriptor,
    ) {
        FlatHashMapPolicy_076b::construct_57a7(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_d023 {
    #[inline]
    pub unsafe fn construct_0014(
        alloc_: *mut allocator_1ef3,
        slot: *mut map_slot_type_f3c9,
        args: *mut *const HeapObjectHeader,
        args_4: *mut CppGraphBuilderImpl_WrapperInfo,
    ) {
        FlatHashMapPolicy_52c1::construct_946a(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_34a5 {
    #[inline]
    pub unsafe fn construct_1674(
        alloc_: *mut allocator_d3c4,
        slot: *mut map_slot_type_8f8b,
        args: *mut *const HeapObjectHeader,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy_70ff::construct_be12(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_3251 {
    #[inline]
    pub unsafe fn construct_8ef9(
        alloc_: *mut ZoneAllocator_pair_const_AstRawString_ptr_i32,
        slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        args: *mut *const AstRawString,
        args_4: *mut i32,
    ) {
        FlatHashMapPolicy_const_AstRawString_ptr_i32::construct_5937(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_9f56 {
    #[inline]
    pub unsafe fn construct_c0e3(
        alloc_: *mut ZoneAllocator_3628,
        slot: *mut map_slot_type_d038,
        args: *mut *const Instruction,
        args_4: *mut SourcePosition,
    ) {
        FlatHashMapPolicy_5feb::construct_cee0(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_c855 {
    #[inline]
    pub unsafe fn construct_e5c1(
        alloc_: *mut ZoneAllocator_6e76,
        slot: *mut map_slot_type_97c2,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_AllocateOp_ptr_ref_28f9e,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_d221::construct_1643(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_488b {
    #[inline]
    pub unsafe fn construct_95db(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_AllocateOp_ptr_ref_95c9f,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_const_AllocateOp_ptr_u32::construct_1ee0(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_709a {
    #[inline]
    pub unsafe fn construct_c4ff(
        alloc_: *mut ZoneAllocator_4cc7,
        slot: *mut map_slot_type_1216,
        args: *mut *const BasicBlock,
        args_4: *mut *const BasicBlock,
    ) {
        FlatHashMapPolicy_41c9::construct_8bd1(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_7196 {
    #[inline]
    pub unsafe fn construct_f76d(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_NodeBase_ptr_ref,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo::construct_22ed(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_f4ae(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        args: *mut *const NodeBase,
        args_4: *mut MaglevGraphLabeller_NodeInfo,
    ) {
        FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo::construct_b42b(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_9ab1 {
    #[inline]
    pub unsafe fn construct_e45b(
        alloc_: *mut allocator_pair_const_BasePage_ptr_isize,
        slot: *mut map_slot_type_BasePage_ptr_isize,
        args: *const *mut BasePage,
        args_4: *mut isize,
    ) {
        FlatHashMapPolicy_BasePage_ptr_isize::construct_2b9d(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_526c {
    #[inline]
    pub unsafe fn construct_25f4(
        alloc_: *mut ZoneAllocator_7e77,
        slot: *mut map_slot_type_i32_ec83,
        args: *mut i32,
        args_4: *mut DoublyThreadedList_ed9f,
    ) {
        FlatHashMapPolicy_i32_2a0c::construct_7ad8(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_8dfa {
    #[inline]
    pub unsafe fn construct_1036(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        slot: *mut map_slot_type_i32_HeapEntry_ptr,
        args: *const i32,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy_i32_HeapEntry_ptr::construct_c823(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8ea4(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        slot: *mut map_slot_type_i32_HeapEntry_ptr,
        args: *mut i32,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy_i32_HeapEntry_ptr::construct_f9c1(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_94c2 {
    #[inline]
    pub unsafe fn construct_cde0(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d::construct_93bd(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn construct_6896(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d::construct_f69f(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits_8e66 {
    #[inline]
    pub unsafe fn construct_8135(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_i32_ref_42602,
        args_5: *mut tuple,
    ) {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4::construct_3874(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl common_policy_traits_1742 {
    #[inline]
    pub unsafe fn construct_d735(
        alloc_: *mut ZoneAllocator_6557,
        slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        args: *mut pair_OpIndex_i32,
        args_4: *mut SnapshotTableKey_0019,
    ) {
        FlatHashMapPolicy_pair_OpIndex_i32_b5c0::construct_25f7(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn construct_1199(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
        args: *const *const i8,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy_string_HeapEntry_ptr::construct_a91d(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn construct_3014(
        alloc_: *mut ZoneAllocator_pair_const_u32_u32,
        slot: *mut map_slot_type_u32_u32,
        args: *mut u32,
        args_4: *mut u32,
    ) {
        FlatHashMapPolicy_u32_u32::construct_fd66(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_fcfe {
    #[inline]
    pub unsafe fn construct_2af4(
        alloc_: *mut allocator_pair_const_u32_HeapEntry_ptr,
        slot: *mut map_slot_type_u32_HeapEntry_ptr,
        args: *mut u32,
        args_4: *mut *mut HeapEntry,
    ) {
        FlatHashMapPolicy_u32_HeapEntry_ptr::construct_5598(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn construct_c78c(
        alloc_: *mut allocator_pair_const_u32_Snapshot,
        slot: *mut map_slot_type_u32_Snapshot,
        args: *mut u32,
        args_4: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    ) {
        FlatHashMapPolicy_u32_Snapshot::construct_364b(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_1ae7 {
    #[inline]
    pub unsafe fn construct_50c5(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        slot: *mut map_slot_type_u32_RegallocLoopInfo,
        args: *mut u32,
        args_4: *mut *mut Zone,
    ) {
        FlatHashMapPolicy_u32_RegallocLoopInfo::construct_b25b(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_4f21 {
    #[inline]
    pub unsafe fn construct_7881(
        alloc_: *mut allocator_684c,
        slot: *mut map_slot_type_usize_Handle_HeapNumber,
        args: *mut usize,
        args_4: *mut Handle_HeapNumber,
    ) {
        FlatHashMapPolicy_usize_Handle_HeapNumber::construct_4fef(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn construct_5c4a(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type_Isolate_ptr_e1d7,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Isolate_ptr_ref_f22b8,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Isolate_ptr_6324::construct_bba9(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_1dc6(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type_Isolate_ptr_e1d7,
        args: *const *mut Isolate,
        args_4: *mut vector_PooledVirtualMemory,
    ) {
        FlatHashMapPolicy_Isolate_ptr_6324::construct_9172(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn construct_e552(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Isolate_ptr_ref_f22b8,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::construct_3b41(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_7d33(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        args: *const *mut Isolate,
        args_4: *mut vector_PooledPage,
    ) {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::construct_595b(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn construct_139c(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type_MutablePage_ptr_9767,
        args: *const *mut MutablePage,
        args_4: *mut unique_ptr_TypedSlots,
    ) {
        FlatHashMapPolicy_MutablePage_ptr_50d0::construct_cf91(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn construct_45ab(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type_2485,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_Tagged_HeapObject_ref,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_2488::construct_c747(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_fffa {
    #[inline]
    pub unsafe fn construct_59d3(
        alloc_: *mut allocator_pair_const_WasmCodePointer_u32,
        slot: *mut map_slot_type_WasmCodePointer_u32,
        args: *mut WasmCodePointer,
        args_4: *mut u32,
    ) {
        FlatHashMapPolicy_WasmCodePointer_u32::construct_67b2(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_5b46 {
    #[inline]
    pub unsafe fn construct_8b18(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        slot: *mut map_slot_type_Block_ptr_BlockPhis,
        args: *mut *mut Block,
        args_4: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        FlatHashMapPolicy_Block_ptr_BlockPhis::construct_4fd6(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_2708 {
    #[inline]
    pub unsafe fn construct_bd08(
        alloc_: *mut ZoneAllocator_2b35,
        slot: *mut map_slot_type_BlockIndex_f6c8,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_BlockIndex_ref,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_BlockIndex_6995::construct_cdc9(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_d2a3 {
    #[inline]
    pub unsafe fn construct_5445(
        alloc_: *mut ZoneAllocator_93c7,
        slot: *mut map_slot_type_MemoryAddress_ece3,
        args: *mut MemoryAddress,
        args_4: *mut turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
        FlatHashMapPolicy_MemoryAddress_f479::construct_70dc(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_08f1 {
    #[inline]
    pub unsafe fn construct_d9dc(
        alloc_: *mut ZoneAllocator_9377,
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        args: *const OpIndex,
        args_4: *mut *mut Zone,
    ) {
        FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex::construct_9d75(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_85b7 {
    #[inline]
    pub unsafe fn construct_ea95(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        slot: *mut map_slot_type_OpIndex_BaseData,
        args: *mut OpIndex,
        args_4: *mut BaseData,
    ) {
        FlatHashMapPolicy_OpIndex_BaseData::construct_92f5(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn construct_29c9(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type_OpIndex_BlockIndex,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_OpIndex_ref_edc3d,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_OpIndex_BlockIndex::construct_19e3(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_7480(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type_OpIndex_BlockIndex,
        args: *const OpIndex,
        args_4: *mut BlockIndex,
    ) {
        FlatHashMapPolicy_OpIndex_BlockIndex::construct_a960(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_36c2 {
    #[inline]
    pub unsafe fn construct_fe75(
        alloc_: *mut ZoneAllocator_5e4d,
        slot: *mut map_slot_type_OpIndex_ca8e,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_bool_NoKeyData,
    ) {
        FlatHashMapPolicy_OpIndex_259d::construct_3274(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_3ffd {
    #[inline]
    pub unsafe fn construct_4068(
        alloc_: *mut ZoneAllocator_9cbb,
        slot: *mut map_slot_type_OpIndex_10c9,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_MapMaskAndOr_NoKeyData,
    ) {
        FlatHashMapPolicy_OpIndex_2593::construct_34b9(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_482f {
    #[inline]
    pub unsafe fn construct_c7e5(
        alloc_: *mut ZoneAllocator_6244,
        slot: *mut map_slot_type_OpIndex_167a,
        args: *mut OpIndex,
        args_4: *mut SnapshotTableKey_ValueType_NoKeyData,
    ) {
        FlatHashMapPolicy_OpIndex_6535::construct_3903(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_6ec9 {
    #[inline]
    pub unsafe fn construct_eea9(
        alloc_: *mut ZoneAllocator_3338,
        slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_OpIndex_ref_edc3d,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_OpIndex_Deduplicator_ptr::construct_356a(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_44a9 {
    #[inline]
    pub unsafe fn construct_0c8f(
        alloc_: *mut ZoneAllocator_e75c,
        slot: *mut map_slot_type_V_String__7626,
        args: *mut V_String_,
        args_4: *mut pair_ElidedStringPart_2c67,
    ) {
        FlatHashMapPolicy_V_String__6c52::construct_415e(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_8aae {
    #[inline]
    pub unsafe fn construct_611c(
        alloc_: *mut ZoneAllocator_7189,
        slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        args: *mut *mut BasicBlock,
        args_4: *mut *mut rt::c_void,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_2bac::construct_0b6b(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_d0e3 {
    #[inline]
    pub unsafe fn construct_0a68(
        alloc_: *mut ZoneAllocator_941c,
        slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_6e816,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot::construct_c577(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_ab43 {
    #[inline]
    pub unsafe fn construct_b837(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_f136f,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr::construct_4093(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_b19b(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_6e816,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr::construct_9054(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_3d2c(
        alloc_: *mut ZoneAllocator_5449,
        slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_BasicBlock_ptr_ref_feb13,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr::construct_c40c(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_c5ec {
    #[inline]
    pub unsafe fn construct_15c7(
        alloc_: *mut ZoneAllocator_de54,
        slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        args: *mut *mut DeoptFrame,
        args_4: *mut pair_Register_i32,
    ) {
        FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32::construct_181c(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_b4a0 {
    #[inline]
    pub unsafe fn construct_dd4d(
        alloc_: *mut ZoneAllocator_eebc,
        slot: *mut map_slot_type_4a2a,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_InlinedAllocation_ptr_ref_59b71,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_4b81::construct_ea95(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_9679 {
    #[inline]
    pub unsafe fn construct_0ca5(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_InlinedAllocation_ptr_ref_59b71,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_3027::construct_5819(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_2962(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *mut *mut InlinedAllocation,
        args_4: *mut CandidateStatus,
    ) {
        FlatHashMapPolicy_3027::construct_2936(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d598(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type_c75d,
        args: *mut *mut InlinedAllocation,
        args_4: *mut CandidateStatus,
    ) {
        FlatHashMapPolicy_3027::construct_aaf9(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_641a {
    #[inline]
    pub unsafe fn construct_8ed1(
        alloc_: *mut ZoneAllocator_2516,
        slot: *mut map_slot_type_a6d8,
        args: *mut *mut LoadTaggedField,
        args_4: *mut *mut ValueNode,
    ) {
        FlatHashMapPolicy_3f27::construct_cb48(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_57a1 {
    #[inline]
    pub unsafe fn construct_797b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Abort,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c21(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_960f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocateElementsArray,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b472(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ffb4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocationBlock,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0b7c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3023(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4f13(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aff8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1664(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1153(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_800c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_71f0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertPeeled,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3c39(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1124(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5f43(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f33f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84b8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_66b7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1682(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b14(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_25f0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_640a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntBinaryOperation,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5528(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0088(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntCompare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8f60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d45e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntNegate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8f8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70b5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0a26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f05(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0793(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7808(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fbac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a6a9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7b70(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_76e9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_01d8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d16(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32BitwiseAndNonZero,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_beb1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0434(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2788(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b1a7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32ToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e436(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bf4a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfIntPtrToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d846(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_839e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfJSReceiver,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c103(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_11bb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfReferenceEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2955(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8863(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfRootConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2a65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6cc8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_68fe(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2427(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfToBooleanTrue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea43(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_10d1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfTypedArrayBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1c4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUint32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2c1c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d824(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndefinedOrNull,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bda5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b2f1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndetectable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_eaf9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5fa2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringFromCharCode,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_679d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d092(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d277(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8b1e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Call,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b089(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f35(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallBuiltin,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f258(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d8a2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallForwardVarargs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b9c0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c213(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownApiFunction,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9c91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b4b4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownBuiltin,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_88de(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3918(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownJSFunction,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7105(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6606(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallRuntime,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0b87(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_31b0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallSelf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a760(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_badb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithArrayLike,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1198(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf6b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithSpread,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7f8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_762c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeFloat64ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f8a5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a1d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9d33(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_35f6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3d66(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4063(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeIntPtrToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d6dc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cf08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f23(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b6c9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e55(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckCacheIndicesNotCleared,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c6a7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_53d3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckConstructResult,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_29e5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8704(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDerivedConstructResult,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7d8d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4dc4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDetectableCallable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bb44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b2a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDynamicValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1977(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0121(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1a52(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bf5f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64SameValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bde3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89c1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHeapObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b0df(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c4f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9a23(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4135(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a2a1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0571(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHomomorphicMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3907(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4420(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInstanceType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3923(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c83(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32Condition,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9530(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b9ab(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2dcd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckIntPtrIsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c102(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5e0f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSDataViewBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a922(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fa0c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSReceiverOrNullOrUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e038(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_764b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaglevType,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4dac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f08(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaps,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b2f7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a17(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithAlreadyLoadedMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d43b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3721(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigration,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9db5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8956(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigrationAndDeopt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d664(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_46cb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e35(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2d4c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0a41(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b1c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a1f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4fb3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4244(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc74(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3931(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2d19(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrOddball,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a19(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8dd8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrStringWrapper,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7455(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a932(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSymbol,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b780(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_640e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayBounds,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9c8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_696e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayValid,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3eab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_95f6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckUint32IsSmi,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a37(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fcd5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e05(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_352a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1713(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7edb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e9b3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7f0e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fc54(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ef7b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a430(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ff3c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b41e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19e6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d076(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15ab(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bd0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5749(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_35e9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c636(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ead9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInt32ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1151(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a31(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b710(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4728(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d8d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_987b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInternalizedString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_874f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_acba(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d2a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8fdc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_028a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a44f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e96(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e2c0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dd93(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9781(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1384(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5cd9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedObjectToIndex,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bdd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fe22(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiDecrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9592(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3aa3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiIncrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6b69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_00ae(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiSizedInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_74ae(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_248e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c322(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9caf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aba3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c762(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_74df(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_437e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagIntPtr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c4e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b634(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_440b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_63e2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiUntag,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea6a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_45c8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedUint32ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fd77(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1703(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckpointedJump,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2b98(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5d51(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConsStringMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1647(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_09d2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstantGapMove,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_311d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e72(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Construct,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4599(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e4ea(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructForwardVarargs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4c22(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3cb6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructWithSpread,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a1a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f550(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertHoleToUndefined,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cf91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_77a9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertReceiver,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bad7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_492b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateArrayLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1b1a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e474(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateClosure,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_319b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da64(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFastArrayElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_19af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a9b6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFunctionContext,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bbc7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7519(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateObjectLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5490(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb1b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateRegExpLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_408a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_69ee(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowArrayLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_10b1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c45(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowObjectLiteral,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_20ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5264(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Dead,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bac5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3672(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeadValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c26c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b991(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DebugBreak,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_547f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_acdc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineKeyedOwnGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c4f1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_831a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineNamedOwnGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a823(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df96(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeleteProperty,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c345(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b77f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Deopt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f002(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1cd8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut EnsureWritableFastElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_55b6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8cae(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ExtendPropertiesBackingStore,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e9c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_95d5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FastCreateClosure,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aec7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5294(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Abs,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84d5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0191(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Add,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8d32(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_24d3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f19(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d5c7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3911(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9f3a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64CountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2c1e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a292(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Divide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_288d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_017e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Exponentiate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac07(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_49d9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Binary,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_952c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_721c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Unary,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23ef(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d67(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Max,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0e1b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b37(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Min,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cd9c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7904(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Modulus,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_47fc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c95a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Multiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f00a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9265(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Negate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3af9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0605(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Round,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cc4d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_63fa(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64RoundToFloat32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a00(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2608(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SameValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1853(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2e11(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SpeculateSafeAdd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7107(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Sqrt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c476(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_96d4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Subtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_65f3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ad54(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3f56(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ba57(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToSilencedFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c108(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_46ce(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1302(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47ec(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToTagged,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_14db(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9ee4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a300(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a8d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInNext,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b125(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_825a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInPrepare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5b17(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60a8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FulfillPromise,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfa5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9b92(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FunctionEntryStackCheck,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a29e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_412e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GapMove,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c135(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_659e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorRestoreRegister,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_83b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3226(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorStore,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4d7c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_69c8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericAdd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6df1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1aaf(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseAnd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e755(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_58eb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_340b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9935(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseOr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_717d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_688b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseXor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0030(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2bc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDecrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a88(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f660(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDivide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dcc5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3166(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cad0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88ba(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericExponentiate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e992(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_80ed(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThan,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_30fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8d8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThanOrEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4db6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_203d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericIncrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b857(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1c10(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThan,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a39(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_adad(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThanOrEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_036a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e13(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericModulus,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_151e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericMultiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d86(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df99(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericNegate,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b90a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a7a9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftLeft,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac3b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ae55(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRight,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1450(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a546(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRightLogical,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_04da(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98df(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericStrictEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d12(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_476b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericSubtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2eaa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f791(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetContinuationPreservedEmbedderData,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f967(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_473d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetIterator,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4025(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f55f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetKeyedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2b4c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf82(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetSecondReturnedValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0076(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a83e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetTemplateObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b3bf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9388(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HandleNoHeapWritesInterrupt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_178d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fecb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HasInPrototypeChain,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f44c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e944(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HeapConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5898(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3bd3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3f25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1937(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64IsUndefinedOrHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e3bf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fcc0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64ToTagged,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ec7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8db8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Identity,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cb2f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94b5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut InitialValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6c8a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5e58(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AbsWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0307(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c854(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Add,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_94e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_87c3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AddWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9e8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_05c7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseAnd,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0371(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ef0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_138f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da07(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseOr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5fb2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_50ab(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseXor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5dd8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7908(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Compare,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_771d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8918(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a687(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_103e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32CountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ed2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4f63(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Decrement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1460(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c0c3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DecrementWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cef7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60b7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Divide,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ead7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_39bd(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DivideWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1165(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7720(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Increment,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_313c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70b6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32IncrementWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ea49(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a237(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ModulusWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c211(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f3cb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Multiply,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d905(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bcc6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyOverflownBits,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bacf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0d20(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_525f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4b29(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32NegateWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_532f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_de21(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftLeft,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_be92(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bdc8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRight,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_82e5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_81cc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRightLogical,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c1d5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f1f3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Subtract,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3cc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93d2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32SubtractWithOverflow,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2a82(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_476e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_54af(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_34d6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1fe9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1a03(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ebd0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b65(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d9c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2f7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_70e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_18da(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0bd6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f4d6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ecb8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6516(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Jump,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3245(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_41f7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut JumpLoop,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9a5d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c27(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_21e8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_050e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlotNoCells,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_928e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d3c7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewByteLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0df8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e1a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewDataPointer,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_381d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2166(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDictionaryField,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6c25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3be(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6162(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_03b4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleDataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0292(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_22c7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f255(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dff9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadEnumCacheLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f705(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88ed(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3857(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c93c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_767c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_78da(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a163(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dce1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadGlobal,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e8b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_547c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadHoleyFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b343(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3ee3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_021a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2e6(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f08c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_af4e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedFromSuperGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6b60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0646(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3a3e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_86ef(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bbc6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_36f2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c024(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e51f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedField,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8510(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_53a3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedFieldByFieldIndex,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d86a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b42f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTypedArrayLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_353c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3405(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUint32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_433f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f171(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_31bb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4d4f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0898(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d3b5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LogicalNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a19a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bc44(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MajorGCForCompilerTesting,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4ae6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e2ab(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGet,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5131(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0ae5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGetInt32Key,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1d01(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d356(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MaybeGrowFastElements,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e88c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2ec0(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MigrateMapIfNeeded,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_84e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9667(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NewConsString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7a8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d5d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NumberToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8603(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4b96(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ObjectIsArray,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_54b6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ed2c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ProcessWasmArgument,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bb3f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f403(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForLoop,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e6d9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_861b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForReturn,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7a62(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a14c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RegisterInput,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4253(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_572a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RestLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_47f1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_911b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Retain,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0fd3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e40(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Return,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fbb8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a11(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReturnedValue,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c62b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_06df(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RootConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_bfa7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5280(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetContinuationPreservedEmbedderData,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a6f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_02b8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetKeyedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1673(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93bb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetNamedGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3b9f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_df75(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPendingMessage,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8229(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d6b8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPrototypeHas,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b67a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9bc8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_98ba(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1759(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_66eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0c11(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreContextSlotWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8443(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c200(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4fa3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e7e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleDataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_163c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e72c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aa25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89a4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b748(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5cbc(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_90d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2815(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_23b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_89d5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7708(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c750(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedHoleyDoubleArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9e58(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d35f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_cc2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8a33(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64ContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fadd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a493(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreGlobal,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c4ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a600(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInArrayLiteralGeneric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_98f9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b32f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a9cf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6644(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32ContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f625(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4151(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32DataViewElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b3e8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0563(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntConstantTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4614(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c28a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntTypedArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2e8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_359b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5c25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c80(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreSmiContextCell,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9b02(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1976(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldNoWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f846(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f278(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8054(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e86a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_15c0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_20c5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringAt,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_26d6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_42a4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringConcat,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d539(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_875b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_aff3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c4b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringIndexOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ed7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fe6d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a126(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c3c8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLocaleCompareIntl,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8dd4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_82ac(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSlice,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a530(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a7b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSubstring,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4099(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e14a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Switch,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3c83(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c331(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedCountLeadingZeros,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_3e9f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_42b2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9743(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_500b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedIndexConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5294(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b9f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedNotEqual,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_4727(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b45d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestInstanceOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a849(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2efa(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestTypeOf,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_02cc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1aaa(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestUndetectable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0205(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_37b7(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Throw,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_9de6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4e36(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotCallable,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7dc6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7063(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotSuperConstructor,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e797(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_06b3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dc89(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_26a3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_5726(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d389(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b621(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c31(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBoolean,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2944(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4099(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBooleanLogicalNot,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6a9a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_627d(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToName,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a222(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c47c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToNumberOrNumeric,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6d6d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9171(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_422c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7568(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToString,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8be6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_57a1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionAndStoreArrayElement,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f36d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f7eb(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKind,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f4a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_194f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKindOrCheckMap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7955(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6839(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Trap,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d1e8(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_93d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f194(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_8c0b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_766f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64AsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e8d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_00ba(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ee42(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aae5(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ab47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5b99(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_7bc5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf7f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUint32ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_60c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8bb2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_0820(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ef83(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_b769(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2528(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TrustedConstant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_ac02(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7c64(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TurbofanStaticAssert,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_1ecc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_601a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32Constant,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c7a1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_223f(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToNumber,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_a2cd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f27(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToUint8Clamped,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_dc94(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_146b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_03aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ace3(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d5c5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4768(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_da36(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8574(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6822(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98a2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeInt32ToUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6f59(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d56c(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_94d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bd1e(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_19e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b09b(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberToFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_d069(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15b1(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_71ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_637a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagHoleyFloat64,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_fda4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3218(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagInt32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_608b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1e2(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagIntPtr,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_f232(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_eede(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagUint32,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_c3e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1834(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiUntag,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_722f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7f50(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnwrapStringWrapper,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_2870(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74b9(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UpdateJSArrayLength,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_45ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_705a(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut VirtualObject,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_e6a2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b778(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut WeakMapPrototypeGet,
        args_4: *mut FieldValuesTable_Snapshot,
    ) {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::construct_6037(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_56b5 {
    #[inline]
    pub unsafe fn construct_92b9(
        alloc_: *mut ZoneAllocator_pair_const_ObjectField_Key,
        slot: *mut map_slot_type_ObjectField_Key,
        args: *mut ObjectField,
        args_4: *mut Key,
    ) {
        FlatHashMapPolicy_ObjectField_Key::construct_59f9(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_313e {
    #[inline]
    pub unsafe fn construct_e0a5(
        alloc_: *mut ZoneAllocator_f68d,
        slot: *mut map_slot_type_Phi_ptr_2336,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Phi_ptr_04f0::construct_3caf(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_e84d {
    #[inline]
    pub unsafe fn construct_1ee5(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Phi_ptr_Phi_ptr::construct_0de7(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_e124(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_dabd2,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Phi_ptr_Phi_ptr::construct_b77c(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_4c55 {
    #[inline]
    pub unsafe fn construct_01c6(
        alloc_: *mut ZoneAllocator_pair_const_ValueNode_ptr_isize,
        slot: *mut map_slot_type_ValueNode_ptr_isize,
        args: *mut *mut ValueNode,
        args_4: *mut isize,
    ) {
        FlatHashMapPolicy_ValueNode_ptr_isize::construct_837a(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_5e14 {
    #[inline]
    pub unsafe fn construct_aaf6(
        alloc_: *mut ZoneAllocator_40c4,
        slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        args: *mut *mut ValueNode,
        args_4: *mut *mut BasicBlock,
    ) {
        FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr::construct_cb68(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_3486 {
    #[inline]
    pub unsafe fn construct_4dd1(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_Phi_ptr_ref_a99c0,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr::construct_4e8c(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_2cec(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_ValueNode_ptr_ref_a0eaa,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr::construct_ff6d(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_0c91(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_ValueNode_ptr_ref_f9667,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr::construct_6c56(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_a8bb {
    #[inline]
    pub unsafe fn construct_c2c7(
        alloc_: *mut allocator_const_HeapObjectHeader_ptr,
        slot: *mut *const HeapObjectHeader,
        args: *const HeapObjectHeader,
    ) {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::construct_647c(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_9fc2(
        alloc_: *mut allocator_const_HeapObjectHeader_ptr,
        slot: *mut *const HeapObjectHeader,
        args: *mut HeapObjectHeader,
    ) {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::construct_14c7(alloc_, slot, args);
    }
}

impl common_policy_traits_9032 {
    #[inline]
    pub unsafe fn construct_5c34(
        alloc_: *mut allocator_const_AstRawString_ptr,
        slot: *mut *const AstRawString,
        args: *const AstRawString,
    ) {
        FlatHashSetPolicy_const_AstRawString_ptr::construct_3068(alloc_, slot, args);
    }
}

impl common_policy_traits_d9b6 {
    #[inline]
    pub unsafe fn construct_65d8(
        alloc_: *mut allocator_const_PackNode_ptr,
        slot: *mut *const PackNode,
        args: *const PackNode,
    ) {
        FlatHashSetPolicy_const_PackNode_ptr::construct_2842(alloc_, slot, args);
    }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn construct_5206(
        alloc_: *mut allocator_HeapObjectHeader_ptr,
        slot: *mut *mut HeapObjectHeader,
        args: *mut HeapObjectHeader,
    ) {
        FlatHashSetPolicy_HeapObjectHeader_ptr::construct_e691(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn construct_allocator_i32_i32_ref(alloc_: *mut allocator_i32, slot: *mut i32, args: i32) {
        FlatHashSetPolicy_i32::construct_allocator_i32_i32_ref(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_allocator_i32_i32(alloc_: *mut allocator_i32, slot: *mut i32, args: i32) {
        FlatHashSetPolicy_i32::construct_allocator_i32_i32(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn construct_ZoneAllocator_u32_u32(alloc_: *mut ZoneAllocator_u32, slot: *mut u32, args: u32) {
        FlatHashSetPolicy_u32::construct_ZoneAllocator_u32_u32(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn construct_2d75(alloc_: *mut allocator_Isolate_ptr, slot: *mut *mut Isolate, args: *mut Isolate) {
        FlatHashSetPolicy_Isolate_ptr::construct_83b9(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn construct_b9da(
        alloc_: *mut __Cr_allocator_NormalPage_ptr_7e188,
        slot: *mut *mut NormalPage,
        args: *mut NormalPage,
    ) {
        FlatHashSetPolicy_NormalPage_ptr::construct_d772(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn construct_acb5(
        alloc_: *mut allocator_Tagged_String_,
        slot: *mut Tagged_String_,
        args: Tagged_String_,
    ) {
        FlatHashSetPolicy_Tagged_String_::construct_b5e4(alloc_, slot, args);
    }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn construct_079f(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_CppGCManagedBase) {
        FlatHashSetPolicy_f50e::construct_190f(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_844e(
        alloc_: *mut allocator_9bdd,
        slot: *mut Tagged_ea67,
        args: Tagged_CppHeapExternalObject,
    ) {
        FlatHashSetPolicy_f50e::construct_afd6(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_c5ed(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_ExternalString) {
        FlatHashSetPolicy_f50e::construct_7390(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_fc0d(alloc_: *mut allocator_9bdd, slot: *mut Tagged_ea67, args: Tagged_JSObject) {
        FlatHashSetPolicy_f50e::construct_60e6(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn construct_4871(alloc_: *mut ZoneAllocator_V_None_, slot: *mut V_None_, args: V_None_) {
        FlatHashSetPolicy_V_None_::construct_d006(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn construct_81b3(
        alloc_: *mut internal_ZoneAllocator_BasicBlock_ptr_34ff7,
        slot: *mut *mut BasicBlock,
        args: *mut BasicBlock,
    ) {
        FlatHashSetPolicy_BasicBlock_ptr::construct_7455(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn construct_89da(
        alloc_: *mut ZoneAllocator_DeoptFrame_ptr,
        slot: *mut *mut DeoptFrame,
        args: *mut DeoptFrame,
    ) {
        FlatHashSetPolicy_DeoptFrame_ptr::construct_cc75(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn construct_902f(alloc_: *mut ZoneAllocator_Phi_ptr, slot: *mut *mut Phi, args: *mut Phi) {
        FlatHashSetPolicy_Phi_ptr::construct_4334(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn construct_610b(alloc_: *mut ZoneAllocator_ValueNode_ptr, slot: *mut *mut ValueNode, args: *mut Phi) {
        FlatHashSetPolicy_ValueNode_ptr::construct_08da(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_23a0(
        alloc_: *mut ZoneAllocator_ValueNode_ptr,
        slot: *mut *mut ValueNode,
        args: *mut ValueNode,
    ) {
        FlatHashSetPolicy_ValueNode_ptr::construct_aa95(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_e03a(
        alloc_: *mut ZoneAllocator_ValueNode_ptr,
        slot: *mut *mut ValueNode,
        args: *mut ValueNode,
    ) {
        FlatHashSetPolicy_ValueNode_ptr::construct_8363(alloc_, slot, args);
    }
}

impl common_policy_traits_12d0 {
    #[inline]
    pub unsafe fn construct_f157(
        alloc_: *mut allocator_VirtualObject_ptr,
        slot: *mut *mut VirtualObject,
        args: *mut VirtualObject,
    ) {
        FlatHashSetPolicy_VirtualObject_ptr::construct_3878(alloc_, slot, args);
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn construct_f71a(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type_u32_SmallVector_u8_8,
        args: *mut map_slot_type_u32_SmallVector_u8_8,
    ) {
        map_slot_policy_u32_SmallVector_u8_8::construct_e12d(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_109f(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type_u32_SmallVector_u8_8,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_u32_ref_08377,
        args_5: *mut tuple,
    ) {
        map_slot_policy_u32_SmallVector_u8_8::construct_6b30(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_efd3(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type_u32_SmallVector_u8_8,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_u32_ref_e6c8d,
        args_5: *mut tuple,
    ) {
        map_slot_policy_u32_SmallVector_u8_8::construct_decf(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_94c2 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is UNINITIALIZED
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_782f(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d::destroy_25cf(alloc_, slot)
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn destroy_a99e(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d::destroy_2a37(alloc_, slot)
    }
}

impl common_policy_traits_8e66 {
    #[inline]
    pub unsafe fn destroy_69a0(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4::destroy_9548(alloc_, slot)
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn destroy_2b41(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
    ) -> false_type {
        FlatHashMapPolicy_string_HeapEntry_ptr::destroy_3ea2(alloc_, slot)
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn destroy_42b2(alloc_: *mut allocator_1d69, slot: *mut map_slot_type_Isolate_ptr_e1d7) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_6324::destroy_2bd9(alloc_, slot)
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn destroy_b91e(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::destroy_4796(alloc_, slot)
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn destroy_5c2c(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type_MutablePage_ptr_9767,
    ) -> false_type {
        FlatHashMapPolicy_MutablePage_ptr_50d0::destroy_27f7(alloc_, slot)
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn destroy_9afc(alloc_: *mut allocator_5983, slot: *mut map_slot_type_2485) -> false_type {
        FlatHashMapPolicy_2488::destroy_20ff(alloc_, slot)
    }
}

impl common_policy_traits_2708 {
    #[inline]
    pub unsafe fn destroy_f271(
        alloc_: *mut ZoneAllocator_2b35,
        slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> false_type {
        FlatHashMapPolicy_BlockIndex_6995::destroy_bf9c(alloc_, slot)
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn destroy_af13(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        slot: *mut map_slot_type_u32_SmallVector_u8_8,
    ) -> false_type {
        map_slot_policy_u32_SmallVector_u8_8::destroy_4f95(alloc_, slot)
    }
}

impl common_policy_traits_a935 {
    // Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    // allocator inside `old_slot` to `new_slot` can be transferred.
    //
    // OPTIONAL: defaults to:
    //
    //     clone(new_slot, std::move(*old_slot));
    //     destroy(old_slot);
    //
    // PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    // POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    //                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_f592(
        alloc_: *mut allocator_8e21,
        new_slot: *mut map_slot_type_ea21,
        old_slot: *mut map_slot_type_ea21,
    ) {
        Self::transfer_impl_3965(alloc_, new_slot, old_slot, common_policy_traits_a935_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_d023 {
    #[inline]
    pub unsafe fn transfer_b135(
        alloc_: *mut allocator_1ef3,
        new_slot: *mut map_slot_type_f3c9,
        old_slot: *mut map_slot_type_f3c9,
    ) {
        Self::transfer_impl_2335(alloc_, new_slot, old_slot, common_policy_traits_d023_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_34a5 {
    #[inline]
    pub unsafe fn transfer_1818(
        alloc_: *mut allocator_d3c4,
        new_slot: *mut map_slot_type_8f8b,
        old_slot: *mut map_slot_type_8f8b,
    ) {
        Self::transfer_impl_d3b3(alloc_, new_slot, old_slot, common_policy_traits_34a5_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_3251 {
    #[inline]
    pub unsafe fn transfer_bd80(
        alloc_: *mut ZoneAllocator_pair_const_AstRawString_ptr_i32,
        new_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        old_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
    ) {
        Self::transfer_impl_b988(alloc_, new_slot, old_slot, common_policy_traits_3251_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_9f56 {
    #[inline]
    pub unsafe fn transfer_97ec(
        alloc_: *mut ZoneAllocator_3628,
        new_slot: *mut map_slot_type_d038,
        old_slot: *mut map_slot_type_d038,
    ) {
        Self::transfer_impl_d7e0(alloc_, new_slot, old_slot, common_policy_traits_9f56_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_c855 {
    #[inline]
    pub unsafe fn transfer_ffeb(
        alloc_: *mut ZoneAllocator_6e76,
        new_slot: *mut map_slot_type_97c2,
        old_slot: *mut map_slot_type_97c2,
    ) {
        Self::transfer_impl_a0e7(alloc_, new_slot, old_slot, common_policy_traits_c855_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_488b {
    #[inline]
    pub unsafe fn transfer_d5c5(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        new_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        old_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
    ) {
        Self::transfer_impl_fcc4(alloc_, new_slot, old_slot, common_policy_traits_488b_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_709a {
    #[inline]
    pub unsafe fn transfer_0200(
        alloc_: *mut ZoneAllocator_4cc7,
        new_slot: *mut map_slot_type_1216,
        old_slot: *mut map_slot_type_1216,
    ) {
        Self::transfer_impl_aec1(alloc_, new_slot, old_slot, common_policy_traits_709a_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_7196 {
    #[inline]
    pub unsafe fn transfer_a5eb(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        new_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        old_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
    ) {
        Self::transfer_impl_a038(alloc_, new_slot, old_slot, common_policy_traits_7196_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_9ab1 {
    #[inline]
    pub unsafe fn transfer_edbe(
        alloc_: *mut allocator_pair_const_BasePage_ptr_isize,
        new_slot: *mut map_slot_type_BasePage_ptr_isize,
        old_slot: *mut map_slot_type_BasePage_ptr_isize,
    ) {
        Self::transfer_impl_867e(alloc_, new_slot, old_slot, common_policy_traits_9ab1_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_526c {
    #[inline]
    pub unsafe fn transfer_9faf(
        alloc_: *mut ZoneAllocator_7e77,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
    ) {
        Self::transfer_impl_3d17(alloc_, new_slot, old_slot, common_policy_traits_526c_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_8dfa {
    #[inline]
    pub unsafe fn transfer_7b09(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_i32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_i32_HeapEntry_ptr,
    ) {
        Self::transfer_impl_182f(alloc_, new_slot, old_slot, common_policy_traits_8dfa_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_94c2 {
    #[inline]
    pub unsafe fn transfer_cb7e(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) {
        Self::transfer_impl_b3c1(alloc_, new_slot, old_slot, common_policy_traits_94c2_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn transfer_4c95(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) {
        Self::transfer_impl_4581(alloc_, new_slot, old_slot, common_policy_traits_afba_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_8e66 {
    #[inline]
    pub unsafe fn transfer_ad57(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) {
        Self::transfer_impl_cbcd(alloc_, new_slot, old_slot, common_policy_traits_8e66_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_1742 {
    #[inline]
    pub unsafe fn transfer_e326(
        alloc_: *mut ZoneAllocator_6557,
        new_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        old_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
    ) {
        Self::transfer_impl_f159(alloc_, new_slot, old_slot, common_policy_traits_1742_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn transfer_9523(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        new_slot: *mut map_slot_type_string_HeapEntry_ptr,
        old_slot: *mut map_slot_type_string_HeapEntry_ptr,
    ) {
        Self::transfer_impl_3ae5(alloc_, new_slot, old_slot, common_policy_traits_03ea_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_pair_const_u32_u32(
        alloc_: *mut ZoneAllocator_pair_const_u32_u32,
        new_slot: *mut map_slot_type_u32_u32,
        old_slot: *mut map_slot_type_u32_u32,
    ) {
        Self::transfer_impl_02c6(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_u32_u32_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_fcfe {
    #[inline]
    pub unsafe fn transfer_63e4(
        alloc_: *mut allocator_pair_const_u32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_u32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_u32_HeapEntry_ptr,
    ) {
        Self::transfer_impl_6f56(alloc_, new_slot, old_slot, common_policy_traits_fcfe_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn transfer_2fca(
        alloc_: *mut allocator_pair_const_u32_Snapshot,
        new_slot: *mut map_slot_type_u32_Snapshot,
        old_slot: *mut map_slot_type_u32_Snapshot,
    ) {
        Self::transfer_impl_63c2(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_FlatHashMapPolicy_u32_Snapshot_Rank2 { _empty: 0 },
        );
    }
}

impl common_policy_traits_1ae7 {
    #[inline]
    pub unsafe fn transfer_4753(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type_u32_RegallocLoopInfo,
        old_slot: *mut map_slot_type_u32_RegallocLoopInfo,
    ) {
        Self::transfer_impl_6c4e(alloc_, new_slot, old_slot, common_policy_traits_1ae7_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_4f21 {
    #[inline]
    pub unsafe fn transfer_a1fb(
        alloc_: *mut allocator_684c,
        new_slot: *mut map_slot_type_usize_Handle_HeapNumber,
        old_slot: *mut map_slot_type_usize_Handle_HeapNumber,
    ) {
        Self::transfer_impl_ef37(alloc_, new_slot, old_slot, common_policy_traits_4f21_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn transfer_allocator_i8(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
    ) {
        Self::transfer_impl_allocator_i8_ec76(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_5079_Rank2 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn transfer_f1ac(
        alloc_: *mut allocator_1d69,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
    ) {
        Self::transfer_impl_d766(alloc_, new_slot, old_slot, common_policy_traits_5079_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn transfer_allocator_i8(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) {
        Self::transfer_impl_allocator_i8_821a(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_9ac8_Rank2 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn transfer_3f61(
        alloc_: *mut allocator_4abe,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
    ) {
        Self::transfer_impl_c252(alloc_, new_slot, old_slot, common_policy_traits_9ac8_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn transfer_c081(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type_MutablePage_ptr_9767,
        old_slot: *mut map_slot_type_MutablePage_ptr_9767,
    ) {
        Self::transfer_impl_1e80(alloc_, new_slot, old_slot, common_policy_traits_322b_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn transfer_b161(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type_2485,
        old_slot: *mut map_slot_type_2485,
    ) {
        Self::transfer_impl_928a(alloc_, new_slot, old_slot, common_policy_traits_cfd5_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_fffa {
    #[inline]
    pub unsafe fn transfer_2206(
        alloc_: *mut allocator_pair_const_WasmCodePointer_u32,
        new_slot: *mut map_slot_type_WasmCodePointer_u32,
        old_slot: *mut map_slot_type_WasmCodePointer_u32,
    ) {
        Self::transfer_impl_e9af(alloc_, new_slot, old_slot, common_policy_traits_fffa_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_5b46 {
    #[inline]
    pub unsafe fn transfer_dae7(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type_Block_ptr_BlockPhis,
        old_slot: *mut map_slot_type_Block_ptr_BlockPhis,
    ) {
        Self::transfer_impl_8104(alloc_, new_slot, old_slot, common_policy_traits_5b46_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_2708 {
    #[inline]
    pub unsafe fn transfer_38b6(
        alloc_: *mut ZoneAllocator_2b35,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
    ) {
        Self::transfer_impl_45cc(alloc_, new_slot, old_slot, common_policy_traits_2708_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_d2a3 {
    #[inline]
    pub unsafe fn transfer_c6dc(
        alloc_: *mut ZoneAllocator_93c7,
        new_slot: *mut map_slot_type_MemoryAddress_ece3,
        old_slot: *mut map_slot_type_MemoryAddress_ece3,
    ) {
        Self::transfer_impl_235d(alloc_, new_slot, old_slot, common_policy_traits_d2a3_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_08f1 {
    #[inline]
    pub unsafe fn transfer_a279(
        alloc_: *mut ZoneAllocator_9377,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) {
        Self::transfer_impl_9250(alloc_, new_slot, old_slot, common_policy_traits_08f1_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_85b7 {
    #[inline]
    pub unsafe fn transfer_9c2c(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type_OpIndex_BaseData,
        old_slot: *mut map_slot_type_OpIndex_BaseData,
    ) {
        Self::transfer_impl_1c96(alloc_, new_slot, old_slot, common_policy_traits_85b7_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_i8(
        alloc_: *mut ZoneAllocator_i8,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
    ) {
        Self::transfer_impl_ZoneAllocator_i8_8300(
            alloc_,
            new_slot,
            old_slot,
            common_policy_traits_fbd0_Rank2 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn transfer_05ef(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
    ) {
        Self::transfer_impl_9efd(alloc_, new_slot, old_slot, common_policy_traits_fbd0_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_36c2 {
    #[inline]
    pub unsafe fn transfer_ab91(
        alloc_: *mut ZoneAllocator_5e4d,
        new_slot: *mut map_slot_type_OpIndex_ca8e,
        old_slot: *mut map_slot_type_OpIndex_ca8e,
    ) {
        Self::transfer_impl_d3d1(alloc_, new_slot, old_slot, common_policy_traits_36c2_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_3ffd {
    #[inline]
    pub unsafe fn transfer_73bd(
        alloc_: *mut ZoneAllocator_9cbb,
        new_slot: *mut map_slot_type_OpIndex_10c9,
        old_slot: *mut map_slot_type_OpIndex_10c9,
    ) {
        Self::transfer_impl_998a(alloc_, new_slot, old_slot, common_policy_traits_3ffd_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_482f {
    #[inline]
    pub unsafe fn transfer_34dc(
        alloc_: *mut ZoneAllocator_6244,
        new_slot: *mut map_slot_type_OpIndex_167a,
        old_slot: *mut map_slot_type_OpIndex_167a,
    ) {
        Self::transfer_impl_5fbe(alloc_, new_slot, old_slot, common_policy_traits_482f_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_6ec9 {
    #[inline]
    pub unsafe fn transfer_a571(
        alloc_: *mut ZoneAllocator_3338,
        new_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        old_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
    ) {
        Self::transfer_impl_1ec2(alloc_, new_slot, old_slot, common_policy_traits_6ec9_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_44a9 {
    #[inline]
    pub unsafe fn transfer_39ca(
        alloc_: *mut ZoneAllocator_e75c,
        new_slot: *mut map_slot_type_V_String__7626,
        old_slot: *mut map_slot_type_V_String__7626,
    ) {
        Self::transfer_impl_1a93(alloc_, new_slot, old_slot, common_policy_traits_44a9_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_8aae {
    #[inline]
    pub unsafe fn transfer_9730(
        alloc_: *mut ZoneAllocator_7189,
        new_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        old_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
    ) {
        Self::transfer_impl_80c0(alloc_, new_slot, old_slot, common_policy_traits_8aae_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_d0e3 {
    #[inline]
    pub unsafe fn transfer_b651(
        alloc_: *mut ZoneAllocator_941c,
        new_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        old_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
    ) {
        Self::transfer_impl_841d(alloc_, new_slot, old_slot, common_policy_traits_d0e3_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_ab43 {
    #[inline]
    pub unsafe fn transfer_441d(
        alloc_: *mut ZoneAllocator_5449,
        new_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
    ) {
        Self::transfer_impl_7779(alloc_, new_slot, old_slot, common_policy_traits_ab43_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_c5ec {
    #[inline]
    pub unsafe fn transfer_14b7(
        alloc_: *mut ZoneAllocator_de54,
        new_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        old_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
    ) {
        Self::transfer_impl_3e9c(alloc_, new_slot, old_slot, common_policy_traits_c5ec_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_b4a0 {
    #[inline]
    pub unsafe fn transfer_8809(
        alloc_: *mut ZoneAllocator_eebc,
        new_slot: *mut map_slot_type_4a2a,
        old_slot: *mut map_slot_type_4a2a,
    ) {
        Self::transfer_impl_6122(alloc_, new_slot, old_slot, common_policy_traits_b4a0_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_9679 {
    #[inline]
    pub unsafe fn transfer_c453(
        alloc_: *mut ZoneAllocator_1b93,
        new_slot: *mut map_slot_type_c75d,
        old_slot: *mut map_slot_type_c75d,
    ) {
        Self::transfer_impl_73fe(alloc_, new_slot, old_slot, common_policy_traits_9679_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_641a {
    #[inline]
    pub unsafe fn transfer_bb41(
        alloc_: *mut ZoneAllocator_2516,
        new_slot: *mut map_slot_type_a6d8,
        old_slot: *mut map_slot_type_a6d8,
    ) {
        Self::transfer_impl_927e(alloc_, new_slot, old_slot, common_policy_traits_641a_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_57a1 {
    #[inline]
    pub unsafe fn transfer_ada4(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        new_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        old_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
    ) {
        Self::transfer_impl_d199(alloc_, new_slot, old_slot, common_policy_traits_57a1_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_56b5 {
    #[inline]
    pub unsafe fn transfer_43cf(
        alloc_: *mut ZoneAllocator_pair_const_ObjectField_Key,
        new_slot: *mut map_slot_type_ObjectField_Key,
        old_slot: *mut map_slot_type_ObjectField_Key,
    ) {
        Self::transfer_impl_3466(alloc_, new_slot, old_slot, common_policy_traits_56b5_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_313e {
    #[inline]
    pub unsafe fn transfer_5df6(
        alloc_: *mut ZoneAllocator_f68d,
        new_slot: *mut map_slot_type_Phi_ptr_2336,
        old_slot: *mut map_slot_type_Phi_ptr_2336,
    ) {
        Self::transfer_impl_49f6(alloc_, new_slot, old_slot, common_policy_traits_313e_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_e84d {
    #[inline]
    pub unsafe fn transfer_92d9(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        new_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        old_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
    ) {
        Self::transfer_impl_6917(alloc_, new_slot, old_slot, common_policy_traits_e84d_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_4c55 {
    #[inline]
    pub unsafe fn transfer_e4f3(
        alloc_: *mut ZoneAllocator_pair_const_ValueNode_ptr_isize,
        new_slot: *mut map_slot_type_ValueNode_ptr_isize,
        old_slot: *mut map_slot_type_ValueNode_ptr_isize,
    ) {
        Self::transfer_impl_9043(alloc_, new_slot, old_slot, common_policy_traits_4c55_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_5e14 {
    #[inline]
    pub unsafe fn transfer_499b(
        alloc_: *mut ZoneAllocator_40c4,
        new_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
    ) {
        Self::transfer_impl_b47d(alloc_, new_slot, old_slot, common_policy_traits_5e14_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_3486 {
    #[inline]
    pub unsafe fn transfer_a2fb(
        alloc_: *mut ZoneAllocator_3672,
        new_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
    ) {
        Self::transfer_impl_091f(alloc_, new_slot, old_slot, common_policy_traits_3486_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_a8bb {
    #[inline]
    pub unsafe fn transfer_13c5(
        alloc_: *mut allocator_const_HeapObjectHeader_ptr,
        new_slot: *mut *const HeapObjectHeader,
        old_slot: *mut *const HeapObjectHeader,
    ) {
        Self::transfer_impl_30ca(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_a8bb_Rank2 { _empty: 0 } as *mut common_policy_traits_a8bb_Rank2
                as *mut common_policy_traits_a8bb_Rank1),
        );
    }
}

impl common_policy_traits_9032 {
    #[inline]
    pub unsafe fn transfer_allocator_const_AstRawString_ptr(
        alloc_: *mut allocator_const_AstRawString_ptr,
        new_slot: *mut *const AstRawString,
        old_slot: *mut *const AstRawString,
    ) {
        Self::transfer_impl_42e1(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_9032_Rank2 { _empty: 0 } as *mut common_policy_traits_9032_Rank2
                as *mut common_policy_traits_9032_Rank1),
        );
    }
}

impl common_policy_traits_d9b6 {
    #[inline]
    pub unsafe fn transfer_allocator_const_PackNode_ptr(
        alloc_: *mut allocator_const_PackNode_ptr,
        new_slot: *mut *const PackNode,
        old_slot: *mut *const PackNode,
    ) {
        Self::transfer_impl_9177(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_d9b6_Rank2 { _empty: 0 } as *mut common_policy_traits_d9b6_Rank2
                as *mut common_policy_traits_d9b6_Rank1),
        );
    }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn transfer_allocator_i8(
        alloc_: *mut allocator_i8,
        new_slot: *mut *mut HeapObjectHeader,
        old_slot: *mut *mut HeapObjectHeader,
    ) {
        Self::transfer_impl_allocator_i8_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_70d2_Rank2 { _empty: 0 } as *mut common_policy_traits_70d2_Rank2
                as *mut common_policy_traits_70d2_Rank1),
        );
    }

    #[inline]
    pub unsafe fn transfer_allocator_HeapObjectHeader_ptr(
        alloc_: *mut allocator_HeapObjectHeader_ptr,
        new_slot: *mut *mut HeapObjectHeader,
        old_slot: *mut *mut HeapObjectHeader,
    ) {
        Self::transfer_impl_a98e(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_70d2_Rank2 { _empty: 0 } as *mut common_policy_traits_70d2_Rank2
                as *mut common_policy_traits_70d2_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn transfer_allocator_i32(alloc_: *mut allocator_i32, new_slot: *mut i32, old_slot: *mut i32) {
        Self::transfer_impl_allocator_i32_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_i32_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_i32_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_i32_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_u32(alloc_: *mut ZoneAllocator_u32, new_slot: *mut u32, old_slot: *mut u32) {
        Self::transfer_impl_ZoneAllocator_u32_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_u32_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_u32_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_u32_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_Isolate_ptr(
        alloc_: *mut allocator_Isolate_ptr,
        new_slot: *mut *mut Isolate,
        old_slot: *mut *mut Isolate,
    ) {
        Self::transfer_impl_allocator_Isolate_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_NormalPage_ptr(
        alloc_: *mut __Cr_allocator_NormalPage_ptr_7e188,
        new_slot: *mut *mut NormalPage,
        old_slot: *mut *mut NormalPage,
    ) {
        Self::transfer_impl_allocator_NormalPage_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn transfer_allocator_Tagged_String_(
        alloc_: *mut allocator_Tagged_String_,
        new_slot: *mut Tagged_String_,
        old_slot: *mut Tagged_String_,
    ) {
        Self::transfer_impl_allocator_Tagged_String__void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank1),
        );
    }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn transfer_73c5(alloc_: *mut allocator_9bdd, new_slot: *mut Tagged_ea67, old_slot: *mut Tagged_ea67) {
        Self::transfer_impl_5a00(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_2f96_Rank2 { _empty: 0 } as *mut common_policy_traits_2f96_Rank2
                as *mut common_policy_traits_2f96_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_V_None_(
        alloc_: *mut ZoneAllocator_V_None_,
        new_slot: *mut V_None_,
        old_slot: *mut V_None_,
    ) {
        Self::transfer_impl_ZoneAllocator_V_None__void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_V_None__Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_V_None__Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_V_None__Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_BasicBlock_ptr(
        alloc_: *mut internal_ZoneAllocator_BasicBlock_ptr_34ff7,
        new_slot: *mut *mut BasicBlock,
        old_slot: *mut *mut BasicBlock,
    ) {
        Self::transfer_impl_a99e(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_DeoptFrame_ptr(
        alloc_: *mut ZoneAllocator_DeoptFrame_ptr,
        new_slot: *mut *mut DeoptFrame,
        old_slot: *mut *mut DeoptFrame,
    ) {
        Self::transfer_impl_7713(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_Phi_ptr(
        alloc_: *mut ZoneAllocator_Phi_ptr,
        new_slot: *mut *mut Phi,
        old_slot: *mut *mut Phi,
    ) {
        Self::transfer_impl_ZoneAllocator_Phi_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn transfer_ZoneAllocator_ValueNode_ptr(
        alloc_: *mut ZoneAllocator_ValueNode_ptr,
        new_slot: *mut *mut ValueNode,
        old_slot: *mut *mut ValueNode,
    ) {
        Self::transfer_impl_ZoneAllocator_ValueNode_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank1),
        );
    }
}

impl common_policy_traits_12d0 {
    #[inline]
    pub unsafe fn transfer_allocator_VirtualObject_ptr(
        alloc_: *mut allocator_VirtualObject_ptr,
        new_slot: *mut *mut VirtualObject,
        old_slot: *mut *mut VirtualObject,
    ) {
        Self::transfer_impl_allocator_VirtualObject_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_12d0_Rank2 { _empty: 0 } as *mut common_policy_traits_12d0_Rank2
                as *mut common_policy_traits_12d0_Rank1),
        );
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn transfer_834a(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        new_slot: *mut map_slot_type_u32_SmallVector_u8_8,
        old_slot: *mut map_slot_type_u32_SmallVector_u8_8,
    ) {
        Self::transfer_impl_ffcf(alloc_, new_slot, old_slot, common_policy_traits_e33d_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_a935 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    // Note: we use remove_const_t so that the two overloads have different args
    // in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element_0120(slot: *mut map_slot_type_ea21) -> *mut pair_b2d4 {
        FlatHashMapPolicy_076b::element(slot)
    }
}

impl common_policy_traits_d023 {
    #[inline]
    pub unsafe fn element_a79d(slot: *mut map_slot_type_f3c9) -> *mut pair_1880 {
        FlatHashMapPolicy_52c1::element(slot)
    }
}

impl common_policy_traits_34a5 {
    #[inline]
    pub unsafe fn element_e11a(slot: *mut map_slot_type_8f8b) -> *mut pair_e08c {
        FlatHashMapPolicy_70ff::element(slot)
    }
}

impl common_policy_traits_3251 {
    #[inline]
    pub unsafe fn element_d9a7(
        slot: *mut map_slot_type_const_AstRawString_ptr_i32,
    ) -> *mut __Cr_pair_const_AstRawString_ptr_i32_f9723 {
        FlatHashMapPolicy_const_AstRawString_ptr_i32::element(slot)
    }
}

impl common_policy_traits_9f56 {
    #[inline]
    pub unsafe fn element_c4c7(slot: *mut map_slot_type_d038) -> *mut pair_895c {
        FlatHashMapPolicy_5feb::element(slot)
    }
}

impl common_policy_traits_c855 {
    #[inline]
    pub unsafe fn element_c125(slot: *mut map_slot_type_97c2) -> *mut pair_48b0 {
        FlatHashMapPolicy_d221::element(slot)
    }
}

impl common_policy_traits_488b {
    #[inline]
    pub unsafe fn element_9028(
        slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
    ) -> *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b {
        FlatHashMapPolicy_const_AllocateOp_ptr_u32::element(slot)
    }
}

impl common_policy_traits_709a {
    #[inline]
    pub unsafe fn element_bcd7(slot: *mut map_slot_type_1216) -> *mut pair_3fd4 {
        FlatHashMapPolicy_41c9::element(slot)
    }
}

impl common_policy_traits_7196 {
    #[inline]
    pub unsafe fn element_1194(
        slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
    ) -> *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca {
        FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo::element(slot)
    }
}

impl common_policy_traits_9ab1 {
    #[inline]
    pub unsafe fn element_db74(slot: *mut map_slot_type_BasePage_ptr_isize) -> *mut pair_const_BasePage_ptr_isize {
        FlatHashMapPolicy_BasePage_ptr_isize::element(slot)
    }
}

impl common_policy_traits_526c {
    #[inline]
    pub unsafe fn element_17ed(slot: *mut map_slot_type_i32_ec83) -> *mut pair_const_i32_9ae8 {
        FlatHashMapPolicy_i32_2a0c::element(slot)
    }
}

impl common_policy_traits_8dfa {
    #[inline]
    pub unsafe fn element_9d12(slot: *mut map_slot_type_i32_HeapEntry_ptr) -> *mut pair_const_i32_HeapEntry_ptr {
        FlatHashMapPolicy_i32_HeapEntry_ptr::element(slot)
    }
}

impl common_policy_traits_94c2 {
    #[inline]
    pub unsafe fn element_1f6a(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_a75c9 {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d::element(slot)
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn element_c7f6(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_4f041 {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d::element(slot)
    }
}

impl common_policy_traits_8e66 {
    #[inline]
    pub unsafe fn element_b839(
        slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
    ) -> *mut __Cr_pair_const_i32_GapMoveTargets_11e30 {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4::element(slot)
    }
}

impl common_policy_traits_1742 {
    #[inline]
    pub unsafe fn element_8533(slot: *mut map_slot_type_pair_OpIndex_i32_36c9) -> *mut pair_1028 {
        FlatHashMapPolicy_pair_OpIndex_i32_b5c0::element(slot)
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn element_3009(slot: *mut map_slot_type_string_HeapEntry_ptr) -> *mut pair_const_string_HeapEntry_ptr {
        FlatHashMapPolicy_string_HeapEntry_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_u32_u32(slot: *mut map_slot_type_u32_u32) -> *mut pair_const_u32_u32 {
        FlatHashMapPolicy_u32_u32::element(slot)
    }
}

impl common_policy_traits_fcfe {
    #[inline]
    pub unsafe fn element_415b(slot: *mut map_slot_type_u32_HeapEntry_ptr) -> *mut pair_const_u32_HeapEntry_ptr {
        FlatHashMapPolicy_u32_HeapEntry_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn element_FlatHashMapPolicy_u32_Snapshot(
        slot: *mut map_slot_type_u32_Snapshot,
    ) -> *mut pair_const_u32_Snapshot {
        FlatHashMapPolicy_u32_Snapshot::element(slot)
    }
}

impl common_policy_traits_1ae7 {
    #[inline]
    pub unsafe fn element_c26b(slot: *mut map_slot_type_u32_RegallocLoopInfo) -> *mut pair_const_u32_RegallocLoopInfo {
        FlatHashMapPolicy_u32_RegallocLoopInfo::element(slot)
    }
}

impl common_policy_traits_4f21 {
    #[inline]
    pub unsafe fn element_3549(
        slot: *mut map_slot_type_usize_Handle_HeapNumber,
    ) -> *mut pair_const_usize_Handle_HeapNumber {
        FlatHashMapPolicy_usize_Handle_HeapNumber::element(slot)
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn element_8674(slot: *mut map_slot_type_Isolate_ptr_e1d7) -> *mut pair_49fb {
        FlatHashMapPolicy_Isolate_ptr_6324::element(slot)
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn element_26dd(slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage) -> *mut pair_4984 {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::element(slot)
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn element_15cd(slot: *mut map_slot_type_MutablePage_ptr_9767) -> *mut pair_71a7 {
        FlatHashMapPolicy_MutablePage_ptr_50d0::element(slot)
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn element_9e4f(slot: *mut map_slot_type_2485) -> *mut pair_30cd {
        FlatHashMapPolicy_2488::element(slot)
    }
}

impl common_policy_traits_fffa {
    #[inline]
    pub unsafe fn element_5eb0(slot: *mut map_slot_type_WasmCodePointer_u32) -> *mut pair_const_WasmCodePointer_u32 {
        FlatHashMapPolicy_WasmCodePointer_u32::element(slot)
    }
}

impl common_policy_traits_5b46 {
    #[inline]
    pub unsafe fn element_4311(slot: *mut map_slot_type_Block_ptr_BlockPhis) -> *mut pair_const_Block_ptr_BlockPhis {
        FlatHashMapPolicy_Block_ptr_BlockPhis::element(slot)
    }
}

impl common_policy_traits_2708 {
    #[inline]
    pub unsafe fn element_1e9b(slot: *mut map_slot_type_BlockIndex_f6c8) -> *mut pair_const_BlockIndex_035c {
        FlatHashMapPolicy_BlockIndex_6995::element(slot)
    }
}

impl common_policy_traits_d2a3 {
    #[inline]
    pub unsafe fn element_be60(slot: *mut map_slot_type_MemoryAddress_ece3) -> *mut pair_af3d {
        FlatHashMapPolicy_MemoryAddress_f479::element(slot)
    }
}

impl common_policy_traits_08f1 {
    #[inline]
    pub unsafe fn element_70e9(
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) -> *mut pair_const_OpIndex_ZoneVector_OpIndex {
        FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex::element(slot)
    }
}

impl common_policy_traits_85b7 {
    #[inline]
    pub unsafe fn element_90b3(
        slot: *mut map_slot_type_OpIndex_BaseData,
    ) -> *mut __Cr_pair_const_OpIndex_BaseData_24360 {
        FlatHashMapPolicy_OpIndex_BaseData::element(slot)
    }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn element_2571(slot: *mut map_slot_type_OpIndex_BlockIndex) -> *mut pair_const_OpIndex_BlockIndex {
        FlatHashMapPolicy_OpIndex_BlockIndex::element(slot)
    }
}

impl common_policy_traits_36c2 {
    #[inline]
    pub unsafe fn element_1000(slot: *mut map_slot_type_OpIndex_ca8e) -> *mut pair_const_OpIndex_22af {
        FlatHashMapPolicy_OpIndex_259d::element(slot)
    }
}

impl common_policy_traits_3ffd {
    #[inline]
    pub unsafe fn element_eb45(slot: *mut map_slot_type_OpIndex_10c9) -> *mut pair_const_OpIndex_0ba2 {
        FlatHashMapPolicy_OpIndex_2593::element(slot)
    }
}

impl common_policy_traits_482f {
    #[inline]
    pub unsafe fn element_7b59(slot: *mut map_slot_type_OpIndex_167a) -> *mut pair_const_OpIndex_54da {
        FlatHashMapPolicy_OpIndex_6535::element(slot)
    }
}

impl common_policy_traits_6ec9 {
    #[inline]
    pub unsafe fn element_1d67(
        slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
    ) -> *mut pair_const_OpIndex_Deduplicator_ptr {
        FlatHashMapPolicy_OpIndex_Deduplicator_ptr::element(slot)
    }
}

impl common_policy_traits_44a9 {
    #[inline]
    pub unsafe fn element_67a8(slot: *mut map_slot_type_V_String__7626) -> *mut pair_const_V_String__c781 {
        FlatHashMapPolicy_V_String__6c52::element(slot)
    }
}

impl common_policy_traits_8aae {
    #[inline]
    pub unsafe fn element_96c7(slot: *mut map_slot_type_BasicBlock_ptr_f0bc) -> *mut pair_b972 {
        FlatHashMapPolicy_BasicBlock_ptr_2bac::element(slot)
    }
}

impl common_policy_traits_d0e3 {
    #[inline]
    pub unsafe fn element_f43b(slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot) -> *mut pair_6e77 {
        FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot::element(slot)
    }
}

impl common_policy_traits_ab43 {
    #[inline]
    pub unsafe fn element_4555(slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr) -> *mut pair_61f4 {
        FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr::element(slot)
    }
}

impl common_policy_traits_c5ec {
    #[inline]
    pub unsafe fn element_7804(slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32) -> *mut pair_43c8 {
        FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32::element(slot)
    }
}

impl common_policy_traits_b4a0 {
    #[inline]
    pub unsafe fn element_9aaf(slot: *mut map_slot_type_4a2a) -> *mut pair_8932 {
        FlatHashMapPolicy_4b81::element(slot)
    }
}

impl common_policy_traits_9679 {
    #[inline]
    pub unsafe fn element_9d38(slot: *mut map_slot_type_c75d) -> *mut pair_a287 {
        FlatHashMapPolicy_3027::element(slot)
    }
}

impl common_policy_traits_641a {
    #[inline]
    pub unsafe fn element_8050(slot: *mut map_slot_type_a6d8) -> *mut pair_d024 {
        FlatHashMapPolicy_3f27::element(slot)
    }
}

impl common_policy_traits_57a1 {
    #[inline]
    pub unsafe fn element_e9cb(
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
    ) -> *mut pair_const_NodeBase_ptr_Snapshot {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::element(slot)
    }
}

impl common_policy_traits_56b5 {
    #[inline]
    pub unsafe fn element_225a(slot: *mut map_slot_type_ObjectField_Key) -> *mut pair_const_ObjectField_Key {
        FlatHashMapPolicy_ObjectField_Key::element(slot)
    }
}

impl common_policy_traits_313e {
    #[inline]
    pub unsafe fn element_8785(slot: *mut map_slot_type_Phi_ptr_2336) -> *mut pair_const_Phi_ptr_0bc8 {
        FlatHashMapPolicy_Phi_ptr_04f0::element(slot)
    }
}

impl common_policy_traits_e84d {
    #[inline]
    pub unsafe fn element_5175(slot: *mut map_slot_type_Phi_ptr_Phi_ptr) -> *mut pair_const_Phi_ptr_Phi_ptr {
        FlatHashMapPolicy_Phi_ptr_Phi_ptr::element(slot)
    }
}

impl common_policy_traits_4c55 {
    #[inline]
    pub unsafe fn element_6963(slot: *mut map_slot_type_ValueNode_ptr_isize) -> *mut pair_const_ValueNode_ptr_isize {
        FlatHashMapPolicy_ValueNode_ptr_isize::element(slot)
    }
}

impl common_policy_traits_5e14 {
    #[inline]
    pub unsafe fn element_31e8(slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr) -> *mut pair_36f9 {
        FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr::element(slot)
    }
}

impl common_policy_traits_3486 {
    #[inline]
    pub unsafe fn element_2161(slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr) -> *mut pair_a4f4 {
        FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr::element(slot)
    }
}

impl common_policy_traits_a8bb {
    #[inline]
    pub unsafe fn element_a9b5(slot: *mut *const HeapObjectHeader) -> *mut *const HeapObjectHeader {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::element(slot)
    }
}

impl common_policy_traits_9032 {
    #[inline]
    pub unsafe fn element_24d9(slot: *mut *const AstRawString) -> *mut *const AstRawString {
        FlatHashSetPolicy_const_AstRawString_ptr::element(slot)
    }
}

impl common_policy_traits_d9b6 {
    #[inline]
    pub unsafe fn element_9067(slot: *mut *const PackNode) -> *mut *const PackNode {
        FlatHashSetPolicy_const_PackNode_ptr::element(slot)
    }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn element_a3e5(slot: *mut *mut HeapObjectHeader) -> *mut *mut HeapObjectHeader {
        FlatHashSetPolicy_HeapObjectHeader_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_i32(slot: *mut i32) -> *mut i32 { FlatHashSetPolicy_i32::element(slot) }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_u32(slot: *mut u32) -> *mut u32 { FlatHashSetPolicy_u32::element(slot) }
}

impl common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_Isolate_ptr(slot: *mut *mut Isolate) -> *mut *mut Isolate {
        FlatHashSetPolicy_Isolate_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_NormalPage_ptr(slot: *mut *mut NormalPage) -> *mut *mut NormalPage {
        FlatHashSetPolicy_NormalPage_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_Tagged_String_(slot: *mut Tagged_String_) -> *mut Tagged_String_ {
        FlatHashSetPolicy_Tagged_String_::element(slot)
    }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn element_c374(slot: *mut Tagged_ea67) -> *mut Tagged_ea67 { FlatHashSetPolicy_f50e::element(slot) }
}

impl common_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_V_None_(slot: *mut V_None_) -> *mut V_None_ {
        FlatHashSetPolicy_V_None_::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_BasicBlock_ptr(slot: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
        FlatHashSetPolicy_BasicBlock_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_DeoptFrame_ptr(slot: *mut *mut DeoptFrame) -> *mut *mut DeoptFrame {
        FlatHashSetPolicy_DeoptFrame_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_Phi_ptr(slot: *mut *mut Phi) -> *mut *mut Phi {
        FlatHashSetPolicy_Phi_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_ValueNode_ptr(slot: *mut *mut ValueNode) -> *mut *mut ValueNode {
        FlatHashSetPolicy_ValueNode_ptr::element(slot)
    }
}

impl common_policy_traits_12d0 {
    #[inline]
    pub unsafe fn element_0ff1(slot: *mut *mut VirtualObject) -> *mut *mut VirtualObject {
        FlatHashSetPolicy_VirtualObject_ptr::element(slot)
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn element_5a2f(slot: *mut map_slot_type_u32_SmallVector_u8_8) -> *mut pair_const_u32_SmallVector_u8_8 {
        map_slot_policy_u32_SmallVector_u8_8::container_internal_element_map_slot_type_u32_SmallVector_u8_8_ptr_94531(
            slot,
        )
    }

    #[inline]
    pub unsafe fn element_a8e9(
        slot: *const map_slot_type_u32_SmallVector_u8_8,
    ) -> *const pair_const_u32_SmallVector_u8_8 {
        map_slot_policy_u32_SmallVector_u8_8::container_internal_element_map_slot_type_u32_SmallVector_u8_8_ptr_ba5f7(
            slot,
        )
    }
}

impl common_policy_traits_9ab1 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { false }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { false }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_9ab1 {
    // Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_48d7() -> bool { true }
}

impl common_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_pair_const_u32_u32() -> bool { false }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn destroy_is_trivial_4530() -> bool { false }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn destroy_is_trivial_42dd() -> bool { false }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn destroy_is_trivial_8c2a() -> bool { false }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn destroy_is_trivial_12ef() -> bool { false }
}

impl common_policy_traits_fffa {
    #[inline]
    pub unsafe fn destroy_is_trivial_bf05() -> bool { true }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn destroy_is_trivial_435d() -> bool { false }
}

impl common_policy_traits_c5ec {
    #[inline]
    pub unsafe fn destroy_is_trivial_bc7e() -> bool { false }
}

impl common_policy_traits_a8bb {
    #[inline]
    pub unsafe fn destroy_is_trivial_51ed() -> bool { true }
}

impl common_policy_traits_9032 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_const_AstRawString_ptr() -> bool { true }
}

impl common_policy_traits_d9b6 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_const_PackNode_ptr() -> bool { true }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_HeapObjectHeader_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_i32() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_u32() -> bool { false }
}

impl common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_Isolate_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_NormalPage_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_Tagged_String_() -> bool { true }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn destroy_is_trivial_6610() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_V_None_() -> bool { false }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_BasicBlock_ptr() -> bool { false }
}

impl common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_DeoptFrame_ptr() -> bool { false }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_Phi_ptr() -> bool { false }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_ZoneAllocator_ValueNode_ptr() -> bool { false }
}

impl common_policy_traits_12d0 {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_VirtualObject_ptr() -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_a8bb_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9032_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d9b6_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_70d2_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_i32_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u32_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2f96_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_V_None__Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_12d0_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_a935_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d023_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_34a5_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3251_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9f56_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_c855_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_488b_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_709a_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_7196_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9ab1_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_526c_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8dfa_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_94c2_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_afba_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8e66_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1742_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_03ea_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_u32_u32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fcfe_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashMapPolicy_u32_Snapshot_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1ae7_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_4f21_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5079_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9ac8_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_322b_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_cfd5_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fffa_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5b46_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2708_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d2a3_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_08f1_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_85b7_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_fbd0_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_36c2_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3ffd_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_482f_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_6ec9_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_44a9_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_8aae_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d0e3_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_ab43_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_c5ec_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_b4a0_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9679_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_641a_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_57a1_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_56b5_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_313e_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e84d_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_4c55_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_5e14_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_3486_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_a8bb_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_9032_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_d9b6_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_70d2_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_i32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_u32_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_2f96_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_V_None__Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_12d0_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_e33d_Rank2 {
    pub _empty: u8,
}

impl common_policy_traits_a935 {
    // Use auto -> decltype as an enabler.
    // P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    // node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_3965(
        alloc_: *mut allocator_8e21,
        new_slot: *mut map_slot_type_ea21,
        old_slot: *mut map_slot_type_ea21,
        p4: common_policy_traits_a935_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_076b::transfer_7547(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_d023 {
    #[inline]
    pub unsafe fn transfer_impl_2335(
        alloc_: *mut allocator_1ef3,
        new_slot: *mut map_slot_type_f3c9,
        old_slot: *mut map_slot_type_f3c9,
        p4: common_policy_traits_d023_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_52c1::transfer_c5ec(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_34a5 {
    #[inline]
    pub unsafe fn transfer_impl_d3b3(
        alloc_: *mut allocator_d3c4,
        new_slot: *mut map_slot_type_8f8b,
        old_slot: *mut map_slot_type_8f8b,
        p4: common_policy_traits_34a5_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_70ff::transfer_554c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_3251 {
    #[inline]
    pub unsafe fn transfer_impl_b988(
        alloc_: *mut ZoneAllocator_pair_const_AstRawString_ptr_i32,
        new_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        old_slot: *mut map_slot_type_const_AstRawString_ptr_i32,
        p4: common_policy_traits_3251_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_const_AstRawString_ptr_i32::transfer_add0(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_9f56 {
    #[inline]
    pub unsafe fn transfer_impl_d7e0(
        alloc_: *mut ZoneAllocator_3628,
        new_slot: *mut map_slot_type_d038,
        old_slot: *mut map_slot_type_d038,
        p4: common_policy_traits_9f56_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_5feb::transfer_929d(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_c855 {
    #[inline]
    pub unsafe fn transfer_impl_a0e7(
        alloc_: *mut ZoneAllocator_6e76,
        new_slot: *mut map_slot_type_97c2,
        old_slot: *mut map_slot_type_97c2,
        p4: common_policy_traits_c855_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_d221::transfer_9344(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_488b {
    #[inline]
    pub unsafe fn transfer_impl_fcc4(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        new_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        old_slot: *mut map_slot_type_const_AllocateOp_ptr_u32,
        p4: common_policy_traits_488b_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_const_AllocateOp_ptr_u32::transfer_2bab(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_709a {
    #[inline]
    pub unsafe fn transfer_impl_aec1(
        alloc_: *mut ZoneAllocator_4cc7,
        new_slot: *mut map_slot_type_1216,
        old_slot: *mut map_slot_type_1216,
        p4: common_policy_traits_709a_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_41c9::transfer_ea9b(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_7196 {
    #[inline]
    pub unsafe fn transfer_impl_a038(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        new_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        old_slot: *mut map_slot_type_const_NodeBase_ptr_NodeInfo,
        p4: common_policy_traits_7196_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_const_NodeBase_ptr_NodeInfo::transfer_98a7(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_9ab1 {
    #[inline]
    pub unsafe fn transfer_impl_867e(
        alloc_: *mut allocator_pair_const_BasePage_ptr_isize,
        new_slot: *mut map_slot_type_BasePage_ptr_isize,
        old_slot: *mut map_slot_type_BasePage_ptr_isize,
        p4: common_policy_traits_9ab1_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_BasePage_ptr_isize::transfer_74a0(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_526c {
    #[inline]
    pub unsafe fn transfer_impl_3d17(
        alloc_: *mut ZoneAllocator_7e77,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
        p4: common_policy_traits_526c_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_i32_2a0c::transfer_79c4(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_8dfa {
    #[inline]
    pub unsafe fn transfer_impl_182f(
        alloc_: *mut allocator_pair_const_i32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_i32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_i32_HeapEntry_ptr,
        p4: common_policy_traits_8dfa_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_i32_HeapEntry_ptr::transfer_b494(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_94c2 {
    #[inline]
    pub unsafe fn transfer_impl_b3c1(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2589d,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_701de,
        p4: common_policy_traits_94c2_Rank2,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d::transfer_b845(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_afba {
    #[inline]
    pub unsafe fn transfer_impl_4581(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_2d0f2,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_d166b,
        p4: common_policy_traits_afba_Rank2,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_3901d::transfer_97c8(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_8e66 {
    #[inline]
    pub unsafe fn transfer_impl_cbcd(
        alloc_: *mut __Cr_allocator_pair_const_i32_GapMoveTargets_3669b,
        new_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        old_slot: *mut container_internal_map_slot_type_i32_GapMoveTargets_5722a,
        p4: common_policy_traits_8e66_Rank2,
    ) -> false_type {
        container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4::transfer_88db(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_1742 {
    #[inline]
    pub unsafe fn transfer_impl_f159(
        alloc_: *mut ZoneAllocator_6557,
        new_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        old_slot: *mut map_slot_type_pair_OpIndex_i32_36c9,
        p4: common_policy_traits_1742_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_pair_OpIndex_i32_b5c0::transfer_e5df(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_03ea {
    #[inline]
    pub unsafe fn transfer_impl_3ae5(
        alloc_: *mut allocator_pair_const_string_HeapEntry_ptr,
        new_slot: *mut map_slot_type_string_HeapEntry_ptr,
        old_slot: *mut map_slot_type_string_HeapEntry_ptr,
        p4: common_policy_traits_03ea_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_string_HeapEntry_ptr::transfer_1ab8(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn transfer_impl_02c6(
        alloc_: *mut ZoneAllocator_pair_const_u32_u32,
        new_slot: *mut map_slot_type_u32_u32,
        old_slot: *mut map_slot_type_u32_u32,
        p4: common_policy_traits_FlatHashMapPolicy_u32_u32_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_u32_u32::transfer_ZoneAllocator_pair_const_u32_u32(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_fcfe {
    #[inline]
    pub unsafe fn transfer_impl_6f56(
        alloc_: *mut allocator_pair_const_u32_HeapEntry_ptr,
        new_slot: *mut map_slot_type_u32_HeapEntry_ptr,
        old_slot: *mut map_slot_type_u32_HeapEntry_ptr,
        p4: common_policy_traits_fcfe_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_u32_HeapEntry_ptr::transfer_5459(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn transfer_impl_63c2(
        alloc_: *mut allocator_pair_const_u32_Snapshot,
        new_slot: *mut map_slot_type_u32_Snapshot,
        old_slot: *mut map_slot_type_u32_Snapshot,
        p4: common_policy_traits_FlatHashMapPolicy_u32_Snapshot_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_u32_Snapshot::transfer_470c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_1ae7 {
    #[inline]
    pub unsafe fn transfer_impl_6c4e(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type_u32_RegallocLoopInfo,
        old_slot: *mut map_slot_type_u32_RegallocLoopInfo,
        p4: common_policy_traits_1ae7_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_u32_RegallocLoopInfo::transfer_f263(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_4f21 {
    #[inline]
    pub unsafe fn transfer_impl_ef37(
        alloc_: *mut allocator_684c,
        new_slot: *mut map_slot_type_usize_Handle_HeapNumber,
        old_slot: *mut map_slot_type_usize_Handle_HeapNumber,
        p4: common_policy_traits_4f21_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_usize_Handle_HeapNumber::transfer_0fd7(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_5079 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_i8_ec76(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        p4: common_policy_traits_5079_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_6324::transfer_allocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_impl_d766(
        alloc_: *mut allocator_1d69,
        new_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        old_slot: *mut map_slot_type_Isolate_ptr_e1d7,
        p4: common_policy_traits_5079_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_6324::transfer_e274(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_9ac8 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_i8_821a(
        alloc_: *mut allocator_i8,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        p4: common_policy_traits_9ac8_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::transfer_allocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_impl_c252(
        alloc_: *mut allocator_4abe,
        new_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        old_slot: *mut map_slot_type_Isolate_ptr_vector_PooledPage,
        p4: common_policy_traits_9ac8_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Isolate_ptr_vector_PooledPage::transfer_b11b(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_322b {
    #[inline]
    pub unsafe fn transfer_impl_1e80(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type_MutablePage_ptr_9767,
        old_slot: *mut map_slot_type_MutablePage_ptr_9767,
        p4: common_policy_traits_322b_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_MutablePage_ptr_50d0::transfer_506f(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_cfd5 {
    #[inline]
    pub unsafe fn transfer_impl_928a(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type_2485,
        old_slot: *mut map_slot_type_2485,
        p4: common_policy_traits_cfd5_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_2488::transfer_53b0(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_fffa {
    #[inline]
    pub unsafe fn transfer_impl_e9af(
        alloc_: *mut allocator_pair_const_WasmCodePointer_u32,
        new_slot: *mut map_slot_type_WasmCodePointer_u32,
        old_slot: *mut map_slot_type_WasmCodePointer_u32,
        p4: common_policy_traits_fffa_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_WasmCodePointer_u32::transfer_28c9(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_5b46 {
    #[inline]
    pub unsafe fn transfer_impl_8104(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type_Block_ptr_BlockPhis,
        old_slot: *mut map_slot_type_Block_ptr_BlockPhis,
        p4: common_policy_traits_5b46_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Block_ptr_BlockPhis::transfer_723f(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_2708 {
    #[inline]
    pub unsafe fn transfer_impl_45cc(
        alloc_: *mut ZoneAllocator_2b35,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
        p4: common_policy_traits_2708_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_BlockIndex_6995::transfer_4f4a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_d2a3 {
    #[inline]
    pub unsafe fn transfer_impl_235d(
        alloc_: *mut ZoneAllocator_93c7,
        new_slot: *mut map_slot_type_MemoryAddress_ece3,
        old_slot: *mut map_slot_type_MemoryAddress_ece3,
        p4: common_policy_traits_d2a3_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_MemoryAddress_f479::transfer_01de(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_08f1 {
    #[inline]
    pub unsafe fn transfer_impl_9250(
        alloc_: *mut ZoneAllocator_9377,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        p4: common_policy_traits_08f1_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex::transfer_0097(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_85b7 {
    #[inline]
    pub unsafe fn transfer_impl_1c96(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type_OpIndex_BaseData,
        old_slot: *mut map_slot_type_OpIndex_BaseData,
        p4: common_policy_traits_85b7_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_OpIndex_BaseData::transfer_64bb(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_fbd0 {
    #[inline]
    pub unsafe fn transfer_impl_ZoneAllocator_i8_8300(
        alloc_: *mut ZoneAllocator_i8,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
        p4: common_policy_traits_fbd0_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_BlockIndex::transfer_ZoneAllocator_i8(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn transfer_impl_9efd(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        new_slot: *mut map_slot_type_OpIndex_BlockIndex,
        old_slot: *mut map_slot_type_OpIndex_BlockIndex,
        p4: common_policy_traits_fbd0_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_BlockIndex::transfer_68c5(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_36c2 {
    #[inline]
    pub unsafe fn transfer_impl_d3d1(
        alloc_: *mut ZoneAllocator_5e4d,
        new_slot: *mut map_slot_type_OpIndex_ca8e,
        old_slot: *mut map_slot_type_OpIndex_ca8e,
        p4: common_policy_traits_36c2_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_259d::transfer_825b(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_3ffd {
    #[inline]
    pub unsafe fn transfer_impl_998a(
        alloc_: *mut ZoneAllocator_9cbb,
        new_slot: *mut map_slot_type_OpIndex_10c9,
        old_slot: *mut map_slot_type_OpIndex_10c9,
        p4: common_policy_traits_3ffd_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_2593::transfer_c60c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_482f {
    #[inline]
    pub unsafe fn transfer_impl_5fbe(
        alloc_: *mut ZoneAllocator_6244,
        new_slot: *mut map_slot_type_OpIndex_167a,
        old_slot: *mut map_slot_type_OpIndex_167a,
        p4: common_policy_traits_482f_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_6535::transfer_f5cb(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_6ec9 {
    #[inline]
    pub unsafe fn transfer_impl_1ec2(
        alloc_: *mut ZoneAllocator_3338,
        new_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        old_slot: *mut map_slot_type_OpIndex_Deduplicator_ptr,
        p4: common_policy_traits_6ec9_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_OpIndex_Deduplicator_ptr::transfer_733a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_44a9 {
    #[inline]
    pub unsafe fn transfer_impl_1a93(
        alloc_: *mut ZoneAllocator_e75c,
        new_slot: *mut map_slot_type_V_String__7626,
        old_slot: *mut map_slot_type_V_String__7626,
        p4: common_policy_traits_44a9_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_V_String__6c52::transfer_4094(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_8aae {
    #[inline]
    pub unsafe fn transfer_impl_80c0(
        alloc_: *mut ZoneAllocator_7189,
        new_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        old_slot: *mut map_slot_type_BasicBlock_ptr_f0bc,
        p4: common_policy_traits_8aae_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_BasicBlock_ptr_2bac::transfer_1da2(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_d0e3 {
    #[inline]
    pub unsafe fn transfer_impl_841d(
        alloc_: *mut ZoneAllocator_941c,
        new_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        old_slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        p4: common_policy_traits_d0e3_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot::transfer_0bf9(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_ab43 {
    #[inline]
    pub unsafe fn transfer_impl_7779(
        alloc_: *mut ZoneAllocator_5449,
        new_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_BasicBlock_ptr_BasicBlock_ptr,
        p4: common_policy_traits_ab43_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_BasicBlock_ptr_BasicBlock_ptr::transfer_fb5b(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_c5ec {
    #[inline]
    pub unsafe fn transfer_impl_3e9c(
        alloc_: *mut ZoneAllocator_de54,
        new_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        old_slot: *mut map_slot_type_DeoptFrame_ptr_pair_Register_i32,
        p4: common_policy_traits_c5ec_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32::transfer_5e2c(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_b4a0 {
    #[inline]
    pub unsafe fn transfer_impl_6122(
        alloc_: *mut ZoneAllocator_eebc,
        new_slot: *mut map_slot_type_4a2a,
        old_slot: *mut map_slot_type_4a2a,
        p4: common_policy_traits_b4a0_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_4b81::transfer_7357(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_9679 {
    #[inline]
    pub unsafe fn transfer_impl_73fe(
        alloc_: *mut ZoneAllocator_1b93,
        new_slot: *mut map_slot_type_c75d,
        old_slot: *mut map_slot_type_c75d,
        p4: common_policy_traits_9679_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_3027::transfer_6b0f(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_641a {
    #[inline]
    pub unsafe fn transfer_impl_927e(
        alloc_: *mut ZoneAllocator_2516,
        new_slot: *mut map_slot_type_a6d8,
        old_slot: *mut map_slot_type_a6d8,
        p4: common_policy_traits_641a_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_3f27::transfer_2051(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_57a1 {
    #[inline]
    pub unsafe fn transfer_impl_d199(
        alloc_: *mut ZoneAllocator_pair_const_NodeBase_ptr_Snapshot,
        new_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        old_slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        p4: common_policy_traits_57a1_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_NodeBase_ptr_Snapshot::transfer_63e5(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_56b5 {
    #[inline]
    pub unsafe fn transfer_impl_3466(
        alloc_: *mut ZoneAllocator_pair_const_ObjectField_Key,
        new_slot: *mut map_slot_type_ObjectField_Key,
        old_slot: *mut map_slot_type_ObjectField_Key,
        p4: common_policy_traits_56b5_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_ObjectField_Key::transfer_f951(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_313e {
    #[inline]
    pub unsafe fn transfer_impl_49f6(
        alloc_: *mut ZoneAllocator_f68d,
        new_slot: *mut map_slot_type_Phi_ptr_2336,
        old_slot: *mut map_slot_type_Phi_ptr_2336,
        p4: common_policy_traits_313e_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_Phi_ptr_04f0::transfer_2a0e(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_e84d {
    #[inline]
    pub unsafe fn transfer_impl_6917(
        alloc_: *mut ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
        new_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        old_slot: *mut map_slot_type_Phi_ptr_Phi_ptr,
        p4: common_policy_traits_e84d_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_Phi_ptr_Phi_ptr::transfer_6684(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_4c55 {
    #[inline]
    pub unsafe fn transfer_impl_9043(
        alloc_: *mut ZoneAllocator_pair_const_ValueNode_ptr_isize,
        new_slot: *mut map_slot_type_ValueNode_ptr_isize,
        old_slot: *mut map_slot_type_ValueNode_ptr_isize,
        p4: common_policy_traits_4c55_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_ValueNode_ptr_isize::transfer_1d1a(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_5e14 {
    #[inline]
    pub unsafe fn transfer_impl_b47d(
        alloc_: *mut ZoneAllocator_40c4,
        new_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_BasicBlock_ptr,
        p4: common_policy_traits_5e14_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_ValueNode_ptr_BasicBlock_ptr::transfer_9d7f(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_3486 {
    #[inline]
    pub unsafe fn transfer_impl_091f(
        alloc_: *mut ZoneAllocator_3672,
        new_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        old_slot: *mut map_slot_type_ValueNode_ptr_ValueNode_ptr,
        p4: common_policy_traits_3486_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_ValueNode_ptr_ValueNode_ptr::transfer_59bb(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_e33d {
    #[inline]
    pub unsafe fn transfer_impl_ffcf(
        alloc_: *mut allocator_pair_const_u32_SmallVector_u8_8,
        new_slot: *mut map_slot_type_u32_SmallVector_u8_8,
        old_slot: *mut map_slot_type_u32_SmallVector_u8_8,
        p4: common_policy_traits_e33d_Rank2,
    ) -> false_type {
        map_slot_policy_u32_SmallVector_u8_8::transfer_a957(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_a8bb {
    // This overload returns true_type for the trait below.
    // The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_30ca(
        p1: *mut allocator_const_HeapObjectHeader_ptr,
        new_slot: *mut *const HeapObjectHeader,
        old_slot: *mut *const HeapObjectHeader,
        p4: common_policy_traits_a8bb_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_const_HeapObjectHeader_ptr(Self::element_a9b5(new_slot)).write_unaligned(*Self::element_a9b5(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_9032 {
    #[inline]
    pub unsafe fn transfer_impl_42e1(
        p1: *mut allocator_const_AstRawString_ptr,
        new_slot: *mut *const AstRawString,
        old_slot: *mut *const AstRawString,
        p4: common_policy_traits_9032_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_const_AstRawString_ptr(Self::element_24d9(new_slot)).write_unaligned(*Self::element_24d9(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_d9b6 {
    #[inline]
    pub unsafe fn transfer_impl_9177(
        p1: *mut allocator_const_PackNode_ptr,
        new_slot: *mut *const PackNode,
        old_slot: *mut *const PackNode,
        p4: common_policy_traits_d9b6_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_const_PackNode_ptr(Self::element_9067(new_slot)).write_unaligned(*Self::element_9067(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_70d2 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_i8_void(
        p1: *mut allocator_i8,
        new_slot: *mut *mut HeapObjectHeader,
        old_slot: *mut *mut HeapObjectHeader,
        p4: common_policy_traits_70d2_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_HeapObjectHeader_ptr(Self::element_a3e5(new_slot)).write_unaligned(*Self::element_a3e5(old_slot));
        true_type { _empty: 0 }
    }

    #[inline]
    pub unsafe fn transfer_impl_a98e(
        p1: *mut allocator_HeapObjectHeader_ptr,
        new_slot: *mut *mut HeapObjectHeader,
        old_slot: *mut *mut HeapObjectHeader,
        p4: common_policy_traits_70d2_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_HeapObjectHeader_ptr(Self::element_a3e5(new_slot)).write_unaligned(*Self::element_a3e5(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_i32_void(
        p1: *mut allocator_i32,
        new_slot: *mut i32,
        old_slot: *mut i32,
        p4: common_policy_traits_FlatHashSetPolicy_i32_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_i32(Self::element_FlatHashSetPolicy_i32(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_i32(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn transfer_impl_ZoneAllocator_u32_void(
        p1: *mut ZoneAllocator_u32,
        new_slot: *mut u32,
        old_slot: *mut u32,
        p4: common_policy_traits_FlatHashSetPolicy_u32_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_u32(Self::element_FlatHashSetPolicy_u32(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_u32(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn transfer_impl_allocator_Isolate_ptr_void(
        p1: *mut allocator_Isolate_ptr,
        new_slot: *mut *mut Isolate,
        old_slot: *mut *mut Isolate,
        p4: common_policy_traits_FlatHashSetPolicy_Isolate_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_Isolate_ptr(Self::element_FlatHashSetPolicy_Isolate_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_Isolate_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn transfer_impl_allocator_NormalPage_ptr_void(
        p1: *mut __Cr_allocator_NormalPage_ptr_7e188,
        new_slot: *mut *mut NormalPage,
        old_slot: *mut *mut NormalPage,
        p4: common_policy_traits_FlatHashSetPolicy_NormalPage_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_NormalPage_ptr(Self::element_FlatHashSetPolicy_NormalPage_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_NormalPage_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn transfer_impl_allocator_Tagged_String__void(
        p1: *mut allocator_Tagged_String_,
        new_slot: *mut Tagged_String_,
        old_slot: *mut Tagged_String_,
        p4: common_policy_traits_FlatHashSetPolicy_Tagged_String__Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder_Tagged_String_(Self::element_FlatHashSetPolicy_Tagged_String_(new_slot)) as *mut rt::c_void,
            Self::element_FlatHashSetPolicy_Tagged_String_(old_slot) as *const rt::c_void,
            size_of::<Tagged_String_>(),
        );
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_2f96 {
    #[inline]
    pub unsafe fn transfer_impl_5a00(
        p1: *mut allocator_9bdd,
        new_slot: *mut Tagged_ea67,
        old_slot: *mut Tagged_ea67,
        p4: common_policy_traits_2f96_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder_4f2e(Self::element_c374(new_slot)) as *mut rt::c_void,
            Self::element_c374(old_slot) as *const rt::c_void,
            size_of::<Tagged_ea67>(),
        );
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn transfer_impl_ZoneAllocator_V_None__void(
        p1: *mut ZoneAllocator_V_None_,
        new_slot: *mut V_None_,
        old_slot: *mut V_None_,
        p4: common_policy_traits_FlatHashSetPolicy_V_None__Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder_V_None_(Self::element_FlatHashSetPolicy_V_None_(new_slot)) as *mut rt::c_void,
            Self::element_FlatHashSetPolicy_V_None_(old_slot) as *const rt::c_void,
            size_of::<V_None_>(),
        );
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn transfer_impl_a99e(
        p1: *mut internal_ZoneAllocator_BasicBlock_ptr_34ff7,
        new_slot: *mut *mut BasicBlock,
        old_slot: *mut *mut BasicBlock,
        p4: common_policy_traits_FlatHashSetPolicy_BasicBlock_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_BasicBlock_ptr(Self::element_FlatHashSetPolicy_BasicBlock_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_BasicBlock_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn transfer_impl_7713(
        p1: *mut ZoneAllocator_DeoptFrame_ptr,
        new_slot: *mut *mut DeoptFrame,
        old_slot: *mut *mut DeoptFrame,
        p4: common_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_DeoptFrame_ptr(Self::element_FlatHashSetPolicy_DeoptFrame_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_DeoptFrame_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn transfer_impl_ZoneAllocator_Phi_ptr_void(
        p1: *mut ZoneAllocator_Phi_ptr,
        new_slot: *mut *mut Phi,
        old_slot: *mut *mut Phi,
        p4: common_policy_traits_FlatHashSetPolicy_Phi_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_Phi_ptr(Self::element_FlatHashSetPolicy_Phi_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_Phi_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn transfer_impl_ZoneAllocator_ValueNode_ptr_void(
        p1: *mut ZoneAllocator_ValueNode_ptr,
        new_slot: *mut *mut ValueNode,
        old_slot: *mut *mut ValueNode,
        p4: common_policy_traits_FlatHashSetPolicy_ValueNode_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_ValueNode_ptr(Self::element_FlatHashSetPolicy_ValueNode_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_ValueNode_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_12d0 {
    #[inline]
    pub unsafe fn transfer_impl_allocator_VirtualObject_ptr_void(
        p1: *mut allocator_VirtualObject_ptr,
        new_slot: *mut *mut VirtualObject,
        old_slot: *mut *mut VirtualObject,
        p4: common_policy_traits_12d0_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_VirtualObject_ptr(Self::element_0ff1(new_slot)).write_unaligned(*Self::element_0ff1(old_slot));
        true_type { _empty: 0 }
    }
}
