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
// -----------------------------------------------------------------------------
// File: flat_hash_map.h
// -----------------------------------------------------------------------------
//
// An `absl::flat_hash_map<K, V>` is an unordered associative container of
// unique keys and associated values designed to be a more efficient replacement
// for `std::unordered_map`. Like `unordered_map`, search, insertion, and
// deletion of map elements can be done as an `O(1)` operation. However,
// `flat_hash_map` (and other unordered associative containers known as the
// collection of Abseil "Swiss tables") contain other optimizations that result
// in both memory and computation advantages.
//
// In most cases, your default choice for a hash map should be a map of type
// `flat_hash_map`.
//
// `flat_hash_map` is not exception-safe.
//
// From third_party/abseil-cpp/absl/container/flat_hash_map.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, equal_to_pair_OpIndex_i32};
use crate::lib::__memory::allocator::{
    allocator, allocator_1d69, allocator_1ef3, allocator_4abe, allocator_5983, allocator_8e21, allocator_bcf2,
    allocator_d3c4, allocator_pair_const_BasePage_ptr_isize, allocator_pair_const_NodeBase_ptr_NodeInfo,
    allocator_pair_const_WasmCodePointer_u32, allocator_pair_const_i32_GapMoveTargets,
    allocator_pair_const_i32_HeapEntry_ptr, allocator_pair_const_i32_i32, allocator_pair_const_u32_HeapEntry_ptr,
    allocator_pair_const_u32_RegallocLoopInfo, allocator_pair_const_usize_i32,
};
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_4c2e};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_a75c9, __Cr_pair_iterator_bool_030b1,
    __Cr_pair_iterator_bool_9debe, pair, pair_1028, pair_BasicBlock_ptr_MaybeSnapshot,
    pair_DeoptFrame_ptr_pair_Register_i32, pair_NodeBase_ptr_Snapshot, pair_Phi_ptr_13cd, pair_const_BlockIndex_035c,
    pair_const_OpIndex_0ba2, pair_const_OpIndex_22af, pair_const_OpIndex_54da, pair_const_OpIndex_ZoneVector_OpIndex,
    pair_const_V_String__c781, pair_const_i32_9ae8, pair_const_string_HeapEntry_ptr, pair_const_string_const_string,
    pair_const_string_pair_fn_fn, pair_const_u32_Snapshot, pair_const_usize_Handle_HeapNumber,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_PooledPage, vector_PooledVirtualMemory};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::hashing::hash;
use crate::src::base::small_vector::{SmallVector_Tagged_HeapObject_1, base_kInlineSize_d423a};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    BaseData, MapMaskAndOr, MemoryAddress, OffsetListTraits,
};
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, NoKeyData, SnapshotTableKey, SnapshotTableKey_0019, SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    StringEscapeAnalysisReducer_6c3f_Deduplicator, StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_004d, DecomposePair_004f, DecomposePair_0113, DecomposePair_02aa, DecomposePair_02d1,
    DecomposePair_03d7, DecomposePair_04bf, DecomposePair_053d, DecomposePair_0560, DecomposePair_05fe,
    DecomposePair_0814, DecomposePair_088f, DecomposePair_0894, DecomposePair_08c3, DecomposePair_0995,
    DecomposePair_09bd, DecomposePair_09e6, DecomposePair_0a1f, DecomposePair_0aa8, DecomposePair_0b9c,
    DecomposePair_0bec, DecomposePair_0bfe, DecomposePair_0c5d, DecomposePair_0c73, DecomposePair_0d27,
    DecomposePair_0d3f, DecomposePair_0ec4, DecomposePair_0fd1, DecomposePair_106b, DecomposePair_1172,
    DecomposePair_1223, DecomposePair_12e0, DecomposePair_1352, DecomposePair_1448, DecomposePair_1458,
    DecomposePair_14f5, DecomposePair_153c, DecomposePair_1580, DecomposePair_1669, DecomposePair_1689,
    DecomposePair_16c2, DecomposePair_16fb, DecomposePair_1756, DecomposePair_1793, DecomposePair_18aa,
    DecomposePair_18d9, DecomposePair_19d5, DecomposePair_1bd0, DecomposePair_1bdf, DecomposePair_1c20,
    DecomposePair_1c5d, DecomposePair_2000, DecomposePair_2085, DecomposePair_20a1, DecomposePair_20a4,
    DecomposePair_22ea, DecomposePair_230c, DecomposePair_237c, DecomposePair_23c9, DecomposePair_2590,
    DecomposePair_2594, DecomposePair_269d, DecomposePair_26b8, DecomposePair_2731,
    DecomposePair_2731_EqualElement_Int32ShiftRight_ptr_Eq_ref, DecomposePair_2791, DecomposePair_27df,
    DecomposePair_27e7, DecomposePair_2829, DecomposePair_28ca, DecomposePair_2913, DecomposePair_2921,
    DecomposePair_29e7, DecomposePair_2ab0, DecomposePair_2b59, DecomposePair_2c95, DecomposePair_2ccf,
    DecomposePair_2d1e, DecomposePair_2d54, DecomposePair_2e31, DecomposePair_2eec, DecomposePair_2ef0,
    DecomposePair_2f38, DecomposePair_2f8f, DecomposePair_30b8, DecomposePair_3199, DecomposePair_343d,
    DecomposePair_3469, DecomposePair_34c9, DecomposePair_34cf, DecomposePair_359c, DecomposePair_3711,
    DecomposePair_3747, DecomposePair_38e7, DecomposePair_3946, DecomposePair_397d, DecomposePair_3993,
    DecomposePair_3a14, DecomposePair_3ad2, DecomposePair_3b2a, DecomposePair_3b56, DecomposePair_3b5e,
    DecomposePair_3c8b, DecomposePair_3cd9, DecomposePair_3d35, DecomposePair_3ed4, DecomposePair_3edc,
    DecomposePair_3f2c, DecomposePair_3f9c, DecomposePair_401b, DecomposePair_4068, DecomposePair_4120,
    DecomposePair_4252, DecomposePair_43c2, DecomposePair_4611, DecomposePair_46b9, DecomposePair_46c3,
    DecomposePair_4736, DecomposePair_483e, DecomposePair_4880, DecomposePair_48c0, DecomposePair_48ca,
    DecomposePair_4946, DecomposePair_4a12, DecomposePair_4b99, DecomposePair_4be5, DecomposePair_4cd3,
    DecomposePair_4d1e, DecomposePair_4d49, DecomposePair_4d4d, DecomposePair_4d82, DecomposePair_4e29,
    DecomposePair_4ef2, DecomposePair_4f0b, DecomposePair_4f7b, DecomposePair_4fea, DecomposePair_5055,
    DecomposePair_5259, DecomposePair_53b0, DecomposePair_54d6, DecomposePair_550b, DecomposePair_5577,
    DecomposePair_5600, DecomposePair_565c, DecomposePair_5795, DecomposePair_5801, DecomposePair_5991,
    DecomposePair_59e5, DecomposePair_5a95, DecomposePair_5b34, DecomposePair_5b9a, DecomposePair_5bb1,
    DecomposePair_5c26, DecomposePair_5c2e, DecomposePair_5ced, DecomposePair_5d04, DecomposePair_5d4a,
    DecomposePair_5d71, DecomposePair_5dcd, DecomposePair_5dec, DecomposePair_5e34, DecomposePair_5e80,
    DecomposePair_5ee9, DecomposePair_5ef6, DecomposePair_61e8, DecomposePair_6202, DecomposePair_62a8,
    DecomposePair_635c, DecomposePair_63a9, DecomposePair_6515, DecomposePair_657f, DecomposePair_6603,
    DecomposePair_67ce, DecomposePair_6852, DecomposePair_687d, DecomposePair_6952, DecomposePair_69be,
    DecomposePair_6ab6, DecomposePair_6b49, DecomposePair_6b8f, DecomposePair_6bc5, DecomposePair_6c0a,
    DecomposePair_6c57, DecomposePair_6cd4, DecomposePair_6d1c, DecomposePair_6ed5, DecomposePair_6fd6,
    DecomposePair_70e9, DecomposePair_7114, DecomposePair_713e, DecomposePair_717d, DecomposePair_71ac,
    DecomposePair_7295, DecomposePair_7320, DecomposePair_741b, DecomposePair_74eb, DecomposePair_773c,
    DecomposePair_774b, DecomposePair_77af, DecomposePair_790f, DecomposePair_792f, DecomposePair_7933,
    DecomposePair_7a29, DecomposePair_7a3e, DecomposePair_7ac0, DecomposePair_7ac9, DecomposePair_7acc,
    DecomposePair_7c05, DecomposePair_7c20, DecomposePair_7c29, DecomposePair_7cb0, DecomposePair_7ece,
    DecomposePair_7ed5, DecomposePair_7f14, DecomposePair_7f84, DecomposePair_7fb0, DecomposePair_7fd5,
    DecomposePair_8042, DecomposePair_80b6, DecomposePair_8119, DecomposePair_8139, DecomposePair_81ba,
    DecomposePair_834a, DecomposePair_838a, DecomposePair_83c6, DecomposePair_83c8, DecomposePair_83e9,
    DecomposePair_83ec, DecomposePair_84be, DecomposePair_8718, DecomposePair_874f, DecomposePair_875a,
    DecomposePair_8771, DecomposePair_8815, DecomposePair_881b, DecomposePair_898a, DecomposePair_8a41,
    DecomposePair_8b48, DecomposePair_8c37, DecomposePair_8c5c, DecomposePair_8c86, DecomposePair_8cc7,
    DecomposePair_8d70, DecomposePair_8d80, DecomposePair_8d87, DecomposePair_8d89, DecomposePair_8df1,
    DecomposePair_8e10, DecomposePair_8e29, DecomposePair_8e31, DecomposePair_8fe0, DecomposePair_8feb,
    DecomposePair_907c, DecomposePair_90dd, DecomposePair_90e2, DecomposePair_9277, DecomposePair_93d9,
    DecomposePair_9424, DecomposePair_9435, DecomposePair_9465, DecomposePair_94b9, DecomposePair_94c5,
    DecomposePair_9534, DecomposePair_958e, DecomposePair_95f6, DecomposePair_968d, DecomposePair_9698,
    DecomposePair_9699, DecomposePair_9728, DecomposePair_9843, DecomposePair_988b, DecomposePair_98fd,
    DecomposePair_99ea, DecomposePair_9a87, DecomposePair_9b35, DecomposePair_9b3e, DecomposePair_9b4c,
    DecomposePair_9b77, DecomposePair_9b80, DecomposePair_9d76, DecomposePair_9e0d, DecomposePair_9e19,
    DecomposePair_EmplaceDecomposable_pair_u32_u32, DecomposePair_EmplaceDecomposable_u32_Snapshot,
    DecomposePair_EmplaceDecomposable_u32_Zone_ptr, DecomposePair_a04d, DecomposePair_a1f2, DecomposePair_a2cd,
    DecomposePair_a32f, DecomposePair_a464, DecomposePair_a4dd, DecomposePair_a56c, DecomposePair_a641,
    DecomposePair_a6fd, DecomposePair_a787, DecomposePair_a83a, DecomposePair_a910, DecomposePair_a94e,
    DecomposePair_aa50, DecomposePair_aaf4, DecomposePair_abf9, DecomposePair_ad32, DecomposePair_add5,
    DecomposePair_ae7d, DecomposePair_af05, DecomposePair_b004, DecomposePair_b019, DecomposePair_b032,
    DecomposePair_b1aa, DecomposePair_b1bc, DecomposePair_b1cf, DecomposePair_b35b, DecomposePair_b512,
    DecomposePair_b532, DecomposePair_b579, DecomposePair_b667, DecomposePair_b767, DecomposePair_b942,
    DecomposePair_b97e, DecomposePair_b9dc, DecomposePair_bb88, DecomposePair_bbbb, DecomposePair_bc46,
    DecomposePair_c040, DecomposePair_c147, DecomposePair_c2b6, DecomposePair_c2f6, DecomposePair_c4e8,
    DecomposePair_c64d, DecomposePair_c707, DecomposePair_c7ca, DecomposePair_c86e, DecomposePair_c935,
    DecomposePair_c9a4, DecomposePair_cb02, DecomposePair_cbd4, DecomposePair_cc2d, DecomposePair_cc5c,
    DecomposePair_cc7f, DecomposePair_cc99, DecomposePair_cd98, DecomposePair_cffb, DecomposePair_d027,
    DecomposePair_d0cc, DecomposePair_d1ac, DecomposePair_d299, DecomposePair_d348, DecomposePair_d3da,
    DecomposePair_d412, DecomposePair_d4e1, DecomposePair_d4f1, DecomposePair_d501, DecomposePair_d54b,
    DecomposePair_d5da, DecomposePair_d620, DecomposePair_d7e6, DecomposePair_d92d, DecomposePair_d939,
    DecomposePair_d988, DecomposePair_d9b0, DecomposePair_d9c3, DecomposePair_da21, DecomposePair_dab1,
    DecomposePair_dac1, DecomposePair_db71, DecomposePair_db7a, DecomposePair_dd2c, DecomposePair_dd3a,
    DecomposePair_dde8, DecomposePair_dea8, DecomposePair_dfca, DecomposePair_e0f0, DecomposePair_e19a,
    DecomposePair_e19e, DecomposePair_e1f9, DecomposePair_e20f, DecomposePair_e474, DecomposePair_e4df,
    DecomposePair_e4eb, DecomposePair_e55d, DecomposePair_e570, DecomposePair_e699, DecomposePair_e76c,
    DecomposePair_e7dc, DecomposePair_e83c, DecomposePair_e960, DecomposePair_ea16, DecomposePair_ea84,
    DecomposePair_ea8d, DecomposePair_ea8f, DecomposePair_eb56, DecomposePair_ebca, DecomposePair_ec5e,
    DecomposePair_ecdb, DecomposePair_ef10, DecomposePair_efb6, DecomposePair_efd2, DecomposePair_f069,
    DecomposePair_f0ec, DecomposePair_f100, DecomposePair_f1d0, DecomposePair_f227, DecomposePair_f2de,
    DecomposePair_f3bb, DecomposePair_f530, DecomposePair_f547, DecomposePair_f6a1, DecomposePair_f6b9,
    DecomposePair_f77f, DecomposePair_f815, DecomposePair_f8fb, DecomposePair_f997, DecomposePair_f99c,
    DecomposePair_fa35, DecomposePair_fa4e, DecomposePair_fb06, DecomposePair_fba1, DecomposePair_fbc3,
    DecomposePair_fc04, DecomposePair_fc58, DecomposePair_fcbc, DecomposePair_fd75, DecomposePair_fd97,
    DecomposePair_fdfe, DecomposePair_ff22, DecomposePair_ff44, DecomposePair_ff88, DecomposePair_ff94,
    DecomposePair_ffbc,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_d8b2;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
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
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo_RegallocLoopInfo;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::wasm::value_type::ValueType;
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    DecomposePair_EqualElement_OpIndex_equal_to_OpIndex_ref, DecomposePair_EqualElement_i32_equal_to_i32_ref,
    DecomposePair_EqualElement_mutrtcvoid_Eq_ref, DecomposePair_EqualElement_string_view_StringEq_ref,
    DecomposePair_EqualElement_u32_equal_to_u32_ref, DecomposePair_EqualElement_usize_equal_to_usize_ref,
    DecomposePair_HashElement_Hash_OpIndex_1_0_ref, DecomposePair_HashElement_Hash_i32_1_0_ref,
    DecomposePair_HashElement_Hash_u32_1_0_ref, DecomposePair_HashElement_Hash_usize_1_0_ref,
    DecomposePair_HashElement_StringHash_1_0_ref, EqualElement, EqualElement_02a9, EqualElement_036b,
    EqualElement_05e9, EqualElement_0b6c, EqualElement_0f82, EqualElement_148a, EqualElement_14aa, EqualElement_1edc,
    EqualElement_2019, EqualElement_22a5, EqualElement_22c8, EqualElement_2435, EqualElement_246a, EqualElement_2e17,
    EqualElement_2fa6, EqualElement_30f6, EqualElement_3645, EqualElement_378c, EqualElement_3ed3, EqualElement_407e,
    EqualElement_46c1, EqualElement_4786, EqualElement_4b9b, EqualElement_4dfc, EqualElement_4e33, EqualElement_4e3c,
    EqualElement_5428, EqualElement_579a, EqualElement_5a27, EqualElement_622d, EqualElement_6316, EqualElement_6eb7,
    EqualElement_70b4, EqualElement_75e6, EqualElement_77b5, EqualElement_78cc, EqualElement_7a71, EqualElement_7d3b,
    EqualElement_83ce, EqualElement_8811, EqualElement_8829, EqualElement_886e, EqualElement_8909, EqualElement_8bc1,
    EqualElement_9082, EqualElement_90c3, EqualElement_976c, EqualElement_99f6, EqualElement_9ae6, EqualElement_9cc8,
    EqualElement_Abort_ptr_Eq, EqualElement_AllocateElementsArray_ptr_Eq, EqualElement_AllocationBlock_ptr_Eq,
    EqualElement_ArgumentsElements_ptr_Eq, EqualElement_ArgumentsLength_ptr_Eq, EqualElement_AssertInt32_ptr_Eq,
    EqualElement_AssertPeeled_ptr_Eq, EqualElement_AssertRangeFloat64_ptr_Eq, EqualElement_AssertRangeInt32_ptr_Eq,
    EqualElement_AssumeMap_ptr_Eq, EqualElement_AssumeType_ptr_Eq, EqualElement_BigIntBinaryOperation_ptr_Eq,
    EqualElement_BigIntCompare_ptr_Eq, EqualElement_BigIntNegate_ptr_Eq, EqualElement_BlockIndex_equal_to_BlockIndex,
    EqualElement_BranchIfFloat64Compare_ptr_Eq, EqualElement_BranchIfFloat64IsHole_ptr_Eq,
    EqualElement_BranchIfInt32Compare_ptr_Eq, EqualElement_BranchIfJSReceiver_ptr_Eq,
    EqualElement_BranchIfReferenceEqual_ptr_Eq, EqualElement_BranchIfRootConstant_ptr_Eq,
    EqualElement_BranchIfSmi_ptr_Eq, EqualElement_BranchIfToBooleanTrue_ptr_Eq,
    EqualElement_BranchIfTypedArrayBounds_ptr_Eq, EqualElement_BranchIfUint32Compare_ptr_Eq,
    EqualElement_BranchIfUndefinedOrNull_ptr_Eq, EqualElement_BranchIfUndetectable_ptr_Eq,
    EqualElement_BuiltinStringFromCharCode_ptr_Eq, EqualElement_CallBuiltin_ptr_Eq,
    EqualElement_CallForwardVarargs_ptr_Eq, EqualElement_CallKnownApiFunction_ptr_Eq,
    EqualElement_CallKnownBuiltin_ptr_Eq, EqualElement_CallKnownJSFunction_ptr_Eq, EqualElement_CallRuntime_ptr_Eq,
    EqualElement_CallSelf_ptr_Eq, EqualElement_CallWithArrayLike_ptr_Eq, EqualElement_CallWithSpread_ptr_Eq,
    EqualElement_Call_ptr_Eq, EqualElement_ChangeInt32ToFloat64_ptr_Eq, EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
    EqualElement_ChangeIntPtrToFloat64_ptr_Eq, EqualElement_ChangeUint32ToFloat64_ptr_Eq,
    EqualElement_CheckConstructResult_ptr_Eq, EqualElement_CheckDetectableCallable_ptr_Eq,
    EqualElement_CheckDynamicValue_ptr_Eq, EqualElement_CheckFloat64IsSmi_ptr_Eq,
    EqualElement_CheckFloat64SameValue_ptr_Eq, EqualElement_CheckHeapObject_ptr_Eq,
    EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq, EqualElement_CheckHomomorphicMap_ptr_Eq,
    EqualElement_CheckInstanceType_ptr_Eq, EqualElement_CheckInt32Condition_ptr_Eq,
    EqualElement_CheckInt32IsSmi_ptr_Eq, EqualElement_CheckIntPtrIsSmi_ptr_Eq,
    EqualElement_CheckJSDataViewBounds_ptr_Eq, EqualElement_CheckMaglevType_ptr_Eq,
    EqualElement_CheckMapsWithMigration_ptr_Eq, EqualElement_CheckMaps_ptr_Eq, EqualElement_CheckNotHole_ptr_Eq,
    EqualElement_CheckNotUndefined_ptr_Eq, EqualElement_CheckNumber_ptr_Eq, EqualElement_CheckSmi_ptr_Eq,
    EqualElement_CheckStringOrOddball_ptr_Eq, EqualElement_CheckString_ptr_Eq, EqualElement_CheckSymbol_ptr_Eq,
    EqualElement_CheckTypedArrayBounds_ptr_Eq, EqualElement_CheckTypedArrayValid_ptr_Eq,
    EqualElement_CheckUint32IsSmi_ptr_Eq, EqualElement_CheckValueEqualsInt32_ptr_Eq,
    EqualElement_CheckValueEqualsString_ptr_Eq, EqualElement_CheckValue_ptr_Eq,
    EqualElement_CheckedFloat64ToInt32_ptr_Eq, EqualElement_CheckedFloat64ToUint32_ptr_Eq,
    EqualElement_CheckedInt32ToUint32_ptr_Eq, EqualElement_CheckedIntPtrToInt32_ptr_Eq,
    EqualElement_CheckedIntPtrToUint32_ptr_Eq, EqualElement_CheckedInternalizedString_ptr_Eq,
    EqualElement_CheckedNumberToFloat64_ptr_Eq, EqualElement_CheckedNumberToInt32_ptr_Eq,
    EqualElement_CheckedObjectToIndex_ptr_Eq, EqualElement_CheckedSmiDecrement_ptr_Eq,
    EqualElement_CheckedSmiIncrement_ptr_Eq, EqualElement_CheckedSmiSizedInt32_ptr_Eq,
    EqualElement_CheckedSmiTagFloat64_ptr_Eq, EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
    EqualElement_CheckedSmiTagInt32_ptr_Eq, EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
    EqualElement_CheckedSmiTagUint32_ptr_Eq, EqualElement_CheckedSmiUntag_ptr_Eq,
    EqualElement_CheckedUint32ToInt32_ptr_Eq, EqualElement_CheckpointedJump_ptr_Eq, EqualElement_ConsStringMap_ptr_Eq,
    EqualElement_ConstantGapMove_ptr_Eq, EqualElement_ConstructForwardVarargs_ptr_Eq,
    EqualElement_ConstructWithSpread_ptr_Eq, EqualElement_Construct_ptr_Eq, EqualElement_ConvertHoleToUndefined_ptr_Eq,
    EqualElement_ConvertReceiver_ptr_Eq, EqualElement_CreateArrayLiteral_ptr_Eq, EqualElement_CreateClosure_ptr_Eq,
    EqualElement_CreateFastArrayElements_ptr_Eq, EqualElement_CreateFunctionContext_ptr_Eq,
    EqualElement_CreateObjectLiteral_ptr_Eq, EqualElement_CreateRegExpLiteral_ptr_Eq,
    EqualElement_CreateShallowArrayLiteral_ptr_Eq, EqualElement_DeadValue_ptr_Eq, EqualElement_Dead_ptr_Eq,
    EqualElement_DebugBreak_ptr_Eq, EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
    EqualElement_DefineNamedOwnGeneric_ptr_Eq, EqualElement_DeleteProperty_ptr_Eq, EqualElement_Deopt_ptr_Eq,
    EqualElement_FastCreateClosure_ptr_Eq, EqualElement_Float64Abs_ptr_Eq, EqualElement_Float64Add_ptr_Eq,
    EqualElement_Float64Compare_ptr_Eq, EqualElement_Float64Constant_ptr_Eq,
    EqualElement_Float64CountLeadingZeros_ptr_Eq, EqualElement_Float64Divide_ptr_Eq,
    EqualElement_Float64Exponentiate_ptr_Eq, EqualElement_Float64Ieee754Binary_ptr_Eq,
    EqualElement_Float64Ieee754Unary_ptr_Eq, EqualElement_Float64Max_ptr_Eq, EqualElement_Float64Min_ptr_Eq,
    EqualElement_Float64Modulus_ptr_Eq, EqualElement_Float64Multiply_ptr_Eq, EqualElement_Float64Negate_ptr_Eq,
    EqualElement_Float64RoundToFloat32_ptr_Eq, EqualElement_Float64Round_ptr_Eq, EqualElement_Float64SameValue_ptr_Eq,
    EqualElement_Float64SpeculateSafeAdd_ptr_Eq, EqualElement_Float64Sqrt_ptr_Eq, EqualElement_Float64Subtract_ptr_Eq,
    EqualElement_Float64ToBoolean_ptr_Eq, EqualElement_Float64ToSilencedFloat64_ptr_Eq,
    EqualElement_Float64ToString_ptr_Eq, EqualElement_Float64ToTagged_ptr_Eq,
    EqualElement_Float64ToUint8Clamped_ptr_Eq, EqualElement_ForInNext_ptr_Eq, EqualElement_ForInPrepare_ptr_Eq,
    EqualElement_FulfillPromise_ptr_Eq, EqualElement_FunctionEntryStackCheck_ptr_Eq, EqualElement_GapMove_ptr_Eq,
    EqualElement_GeneratorRestoreRegister_ptr_Eq, EqualElement_GeneratorStore_ptr_Eq, EqualElement_GenericAdd_ptr_Eq,
    EqualElement_GenericBitwiseAnd_ptr_Eq, EqualElement_GenericBitwiseNot_ptr_Eq, EqualElement_GenericBitwiseOr_ptr_Eq,
    EqualElement_GenericBitwiseXor_ptr_Eq, EqualElement_GenericDecrement_ptr_Eq, EqualElement_GenericDivide_ptr_Eq,
    EqualElement_GenericEqual_ptr_Eq, EqualElement_GenericExponentiate_ptr_Eq,
    EqualElement_GenericGreaterThanOrEqual_ptr_Eq, EqualElement_GenericGreaterThan_ptr_Eq,
    EqualElement_GenericIncrement_ptr_Eq, EqualElement_GenericLessThanOrEqual_ptr_Eq,
    EqualElement_GenericLessThan_ptr_Eq, EqualElement_GenericModulus_ptr_Eq, EqualElement_GenericMultiply_ptr_Eq,
    EqualElement_GenericNegate_ptr_Eq, EqualElement_GenericShiftLeft_ptr_Eq,
    EqualElement_GenericShiftRightLogical_ptr_Eq, EqualElement_GenericShiftRight_ptr_Eq,
    EqualElement_GenericStrictEqual_ptr_Eq, EqualElement_GenericSubtract_ptr_Eq, EqualElement_GetIterator_ptr_Eq,
    EqualElement_GetKeyedGeneric_ptr_Eq, EqualElement_GetSecondReturnedValue_ptr_Eq,
    EqualElement_GetTemplateObject_ptr_Eq, EqualElement_HasInPrototypeChain_ptr_Eq, EqualElement_HeapConstant_ptr_Eq,
    EqualElement_HoleyFloat64Constant_ptr_Eq, EqualElement_HoleyFloat64ToTagged_ptr_Eq, EqualElement_Identity_ptr_Eq,
    EqualElement_InitialValue_ptr_Eq, EqualElement_Int32AbsWithOverflow_ptr_Eq,
    EqualElement_Int32AddWithOverflow_ptr_Eq, EqualElement_Int32Add_ptr_Eq, EqualElement_Int32BitwiseAnd_ptr_Eq,
    EqualElement_Int32BitwiseNot_ptr_Eq, EqualElement_Int32BitwiseOr_ptr_Eq, EqualElement_Int32BitwiseXor_ptr_Eq,
    EqualElement_Int32Compare_ptr_Eq, EqualElement_Int32Constant_ptr_Eq, EqualElement_Int32CountLeadingZeros_ptr_Eq,
    EqualElement_Int32Decrement_ptr_Eq, EqualElement_Int32DivideWithOverflow_ptr_Eq, EqualElement_Int32Divide_ptr_Eq,
    EqualElement_Int32Increment_ptr_Eq, EqualElement_Int32ModulusWithOverflow_ptr_Eq,
    EqualElement_Int32MultiplyWithOverflow_ptr_Eq, EqualElement_Int32Multiply_ptr_Eq,
    EqualElement_Int32NegateWithOverflow_ptr_Eq, EqualElement_Int32ShiftLeft_ptr_Eq,
    EqualElement_Int32ShiftRightLogical_ptr_Eq, EqualElement_Int32ShiftRight_ptr_Eq,
    EqualElement_Int32SubtractWithOverflow_ptr_Eq, EqualElement_Int32Subtract_ptr_Eq,
    EqualElement_Int32ToBoolean_ptr_Eq, EqualElement_Int32ToNumber_ptr_Eq, EqualElement_Int32ToString_ptr_Eq,
    EqualElement_Int32ToUint8Clamped_ptr_Eq, EqualElement_IntPtrConstant_ptr_Eq, EqualElement_IntPtrToBoolean_ptr_Eq,
    EqualElement_IntPtrToNumber_ptr_Eq, EqualElement_JumpLoop_ptr_Eq, EqualElement_Jump_ptr_Eq,
    EqualElement_LoadContextSlotNoCells_ptr_Eq, EqualElement_LoadContextSlot_ptr_Eq,
    EqualElement_LoadDataViewByteLength_ptr_Eq, EqualElement_LoadDataViewDataPointer_ptr_Eq,
    EqualElement_LoadDictionaryField_ptr_Eq, EqualElement_LoadDoubleDataViewElement_ptr_Eq,
    EqualElement_LoadEnumCacheLength_ptr_Eq, EqualElement_LoadFixedArrayElement_ptr_Eq,
    EqualElement_LoadFloat64_ptr_Eq, EqualElement_LoadGlobal_ptr_Eq, EqualElement_LoadInt32DataViewElement_ptr_Eq,
    EqualElement_LoadInt32_ptr_Eq, EqualElement_LoadNamedFromSuperGeneric_ptr_Eq, EqualElement_LoadNamedGeneric_ptr_Eq,
    EqualElement_LoadTypedArrayLength_ptr_Eq, EqualElement_LoadUint32DataViewElement_ptr_Eq,
    EqualElement_LogicalNot_ptr_Eq, EqualElement_MajorGCForCompilerTesting_ptr_Eq,
    EqualElement_MapPrototypeGetInt32Key_ptr_Eq, EqualElement_MapPrototypeGet_ptr_Eq,
    EqualElement_MaybeGrowFastElements_ptr_Eq, EqualElement_MemoryAddress_88ca, EqualElement_MigrateMapIfNeeded_ptr_Eq,
    EqualElement_NewConsString_ptr_Eq, EqualElement_NumberToString_ptr_Eq,
    EqualElement_ObjectField_equal_to_ObjectField, EqualElement_ObjectIsArray_ptr_Eq,
    EqualElement_OpIndex_equal_to_OpIndex, EqualElement_ProcessWasmArgument_ptr_Eq, EqualElement_RegisterInput_ptr_Eq,
    EqualElement_RestLength_ptr_Eq, EqualElement_Retain_ptr_Eq, EqualElement_Return_ptr_Eq,
    EqualElement_ReturnedValue_ptr_Eq, EqualElement_RootConstant_ptr_Eq, EqualElement_SetKeyedGeneric_ptr_Eq,
    EqualElement_SetNamedGeneric_ptr_Eq, EqualElement_SetPendingMessage_ptr_Eq, EqualElement_SetPrototypeHas_ptr_Eq,
    EqualElement_SmiConstant_ptr_Eq, EqualElement_SmiToString_ptr_Eq, EqualElement_StoreFixedDoubleArrayHole_ptr_Eq,
    EqualElement_StoreFloat64ContextCell_ptr_Eq, EqualElement_StoreFloat64_ptr_Eq, EqualElement_StoreGlobal_ptr_Eq,
    EqualElement_StoreInt32ContextCell_ptr_Eq, EqualElement_StoreInt32DataViewElement_ptr_Eq,
    EqualElement_StoreInt32_ptr_Eq, EqualElement_StoreIntTypedArrayElement_ptr_Eq, EqualElement_StoreMap_ptr_Eq,
    EqualElement_StoreSmiContextCell_ptr_Eq, EqualElement_StringAt_ptr_Eq, EqualElement_StringConcat_ptr_Eq,
    EqualElement_StringEqual_ptr_Eq, EqualElement_StringIndexOf_ptr_Eq, EqualElement_StringLength_ptr_Eq,
    EqualElement_StringLocaleCompareIntl_ptr_Eq, EqualElement_StringSlice_ptr_Eq, EqualElement_StringSubstring_ptr_Eq,
    EqualElement_Switch_ptr_Eq, EqualElement_TaggedCountLeadingZeros_ptr_Eq, EqualElement_TaggedEqual_ptr_Eq,
    EqualElement_TaggedIndexConstant_ptr_Eq, EqualElement_TaggedNotEqual_ptr_Eq, EqualElement_TestInstanceOf_ptr_Eq,
    EqualElement_TestTypeOf_ptr_Eq, EqualElement_TestUndetectable_ptr_Eq, EqualElement_ThrowIfNotCallable_ptr_Eq,
    EqualElement_Throw_ptr_Eq, EqualElement_ToBooleanLogicalNot_ptr_Eq, EqualElement_ToBoolean_ptr_Eq,
    EqualElement_ToName_ptr_Eq, EqualElement_ToNumberOrNumeric_ptr_Eq, EqualElement_ToObject_ptr_Eq,
    EqualElement_ToString_ptr_Eq, EqualElement_TransitionElementsKind_ptr_Eq, EqualElement_Trap_ptr_Eq,
    EqualElement_TruncateFloat64ToInt32_ptr_Eq, EqualElement_TruncateUint32ToInt32_ptr_Eq,
    EqualElement_TrustedConstant_ptr_Eq, EqualElement_TurbofanStaticAssert_ptr_Eq, EqualElement_Uint32Constant_ptr_Eq,
    EqualElement_Uint32ToNumber_ptr_Eq, EqualElement_Uint32ToUint8Clamped_ptr_Eq,
    EqualElement_UnsafeFloat64ToInt32_ptr_Eq, EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq,
    EqualElement_UnsafeInt32ToUint32_ptr_Eq, EqualElement_UnsafeNumberToFloat64_ptr_Eq,
    EqualElement_UnsafeSmiTagFloat64_ptr_Eq, EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq,
    EqualElement_UnsafeSmiTagInt32_ptr_Eq, EqualElement_UnsafeSmiTagIntPtr_ptr_Eq,
    EqualElement_UnsafeSmiTagUint32_ptr_Eq, EqualElement_UnsafeSmiUntag_ptr_Eq,
    EqualElement_UnwrapStringWrapper_ptr_Eq, EqualElement_UpdateJSArrayLength_ptr_Eq,
    EqualElement_V_String__equal_to_V_String_, EqualElement_WasmCodePointer_3eea,
    EqualElement_WeakMapPrototypeGet_ptr_Eq, EqualElement_a0c4, EqualElement_a345, EqualElement_a6a6,
    EqualElement_ac3c, EqualElement_ad00, EqualElement_ad71, EqualElement_b282, EqualElement_b641, EqualElement_baf7,
    EqualElement_bb39, EqualElement_bd11, EqualElement_c4bc, EqualElement_c711, EqualElement_c788, EqualElement_caad,
    EqualElement_cbc5, EqualElement_ce5f, EqualElement_d29e, EqualElement_d87d, EqualElement_dc20, EqualElement_dc96,
    EqualElement_e13a, EqualElement_e5e1, EqualElement_f41a, EqualElement_f5be, EqualElement_f956,
    EqualElement_i32_equal_to_i32, EqualElement_mutrtcvoid_Eq, EqualElement_pair_OpIndex_i32_c3a8,
    EqualElement_string_view_StringEq, EqualElement_u32_equal_to_u32, EqualElement_usize_equal_to_usize, HashElement,
    HashElement_Hash_BlockIndex_1_0, HashElement_Hash_MemoryAddress_1_0, HashElement_Hash_ObjectField_1_0,
    HashElement_Hash_OpIndex_1_0, HashElement_Hash_V_String__1_0, HashElement_Hash_WasmCodePointer_1_0,
    HashElement_Hash_i32_1_0, HashElement_Hash_pair_OpIndex_i32_1_0, HashElement_Hash_u32_1_0,
    HashElement_Hash_usize_1_0, HashElement_Hasher_0_8, HashElement_StringHash_1_0, HashElement_hash_BasePage_ptr_0_8,
    HashElement_hash_MutablePage_ptr_0_8, container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_42f6f,
    container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_7935b,
    container_internal_DecomposePair_T_T_266_6527f, container_internal_DecomposePair_T_T_266_bdf85,
    container_internal_DecomposePair_T_T_266_f14f5, container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
    container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e, container_internal_EqualElement_Phi_ptr_Eq_94f16,
    map_slot_policy, map_slot_policy_BasicBlock_ptr_MaybeSnapshot, map_slot_policy_BlockIndex_36d4,
    map_slot_policy_NodeBase_ptr_Snapshot, map_slot_policy_OpIndex_ZoneVector_OpIndex, map_slot_policy_Phi_ptr_1dad,
    map_slot_policy_i32_1556, map_slot_policy_string_HeapEntry_ptr, map_slot_type,
    map_slot_type_BasicBlock_ptr_MaybeSnapshot, map_slot_type_BlockIndex_f6c8, map_slot_type_NodeBase_ptr_Snapshot,
    map_slot_type_OpIndex_ZoneVector_OpIndex, map_slot_type_Phi_ptr_2336, map_slot_type_i32_ec83,
    map_slot_type_string_HeapEntry_ptr,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEq_Eq, HashEq_Hash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, container_internal_raw_hash_map_e1163, raw_hash_map_10df, raw_hash_map_171c,
    raw_hash_map_2057, raw_hash_map_23c6, raw_hash_map_29b4, raw_hash_map_2dff, raw_hash_map_34be, raw_hash_map_3545,
    raw_hash_map_408a, raw_hash_map_423c, raw_hash_map_53b4, raw_hash_map_5dd3, raw_hash_map_643d, raw_hash_map_6ad4,
    raw_hash_map_6d01, raw_hash_map_6d5e, raw_hash_map_75d1, raw_hash_map_7950, raw_hash_map_7b28, raw_hash_map_7ff4,
    raw_hash_map_81ac, raw_hash_map_869e, raw_hash_map_8a4b, raw_hash_map_9039, raw_hash_map_94c3, raw_hash_map_9532,
    raw_hash_map_9595, raw_hash_map_9858, raw_hash_map_991b, raw_hash_map_a29d, raw_hash_map_a461, raw_hash_map_a4d1,
    raw_hash_map_b25f, raw_hash_map_b5e4, raw_hash_map_be86, raw_hash_map_c881, raw_hash_map_cab4, raw_hash_map_cd73,
    raw_hash_map_d2b8, raw_hash_map_d3fc, raw_hash_map_dcfe, raw_hash_map_e356, raw_hash_map_e44a, raw_hash_map_e56d,
    raw_hash_map_f21a, raw_hash_map_f846,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_EmplaceDecomposable_fa565, raw_hash_set_026a_EmplaceDecomposable,
    raw_hash_set_026a_iterator, raw_hash_set_1302_EmplaceDecomposable, raw_hash_set_1302_iterator,
    raw_hash_set_1ad9_EmplaceDecomposable, raw_hash_set_1ad9_iterator, raw_hash_set_1bc9_EmplaceDecomposable,
    raw_hash_set_1bc9_iterator, raw_hash_set_2e8c_EmplaceDecomposable, raw_hash_set_2e8c_iterator,
    raw_hash_set_3816_EmplaceDecomposable, raw_hash_set_3816_iterator, raw_hash_set_3842_EmplaceDecomposable,
    raw_hash_set_3842_iterator, raw_hash_set_4d9d_EmplaceDecomposable, raw_hash_set_4d9d_iterator,
    raw_hash_set_5e65_EmplaceDecomposable, raw_hash_set_5e65_iterator, raw_hash_set_6103_EmplaceDecomposable,
    raw_hash_set_6103_iterator, raw_hash_set_66dd_EmplaceDecomposable, raw_hash_set_66dd_iterator,
    raw_hash_set_6822_EmplaceDecomposable, raw_hash_set_6822_iterator, raw_hash_set_687d_EmplaceDecomposable,
    raw_hash_set_687d_iterator, raw_hash_set_6dd8_EmplaceDecomposable, raw_hash_set_6dd8_iterator,
    raw_hash_set_78a6_EmplaceDecomposable, raw_hash_set_78a6_iterator, raw_hash_set_795e_EmplaceDecomposable,
    raw_hash_set_795e_iterator, raw_hash_set_84ce_EmplaceDecomposable, raw_hash_set_84ce_iterator,
    raw_hash_set_872d_EmplaceDecomposable, raw_hash_set_872d_iterator, raw_hash_set_8904_EmplaceDecomposable,
    raw_hash_set_8904_iterator, raw_hash_set_8a71_EmplaceDecomposable, raw_hash_set_8a71_iterator,
    raw_hash_set_8d60_EmplaceDecomposable, raw_hash_set_8d60_iterator, raw_hash_set_8f82_EmplaceDecomposable,
    raw_hash_set_8f82_iterator, raw_hash_set_acbb_EmplaceDecomposable, raw_hash_set_acbb_iterator,
    raw_hash_set_b329_EmplaceDecomposable, raw_hash_set_b329_iterator, raw_hash_set_c8d2_EmplaceDecomposable,
    raw_hash_set_c8d2_iterator, raw_hash_set_cc36_EmplaceDecomposable, raw_hash_set_cc36_iterator,
    raw_hash_set_f401_EmplaceDecomposable, raw_hash_set_f401_iterator, raw_hash_set_f65d_EmplaceDecomposable,
    raw_hash_set_f65d_iterator, raw_hash_set_fabf_EmplaceDecomposable, raw_hash_set_fabf_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, Hash_pair_OpIndex_i32};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Node;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, Scope};
#[cfg(feature = "redline")]
use crate::lib::__memory::allocator::{allocator_8b30, allocator_pair_const_Node_ptr_Node_ptr};
#[cfg(feature = "redline")]
use crate::lib::__utility::pair::pair_const_string_view_Binding_ptr;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{raw_hash_map_1f97, raw_hash_map_62c9};
#[cfg(feature = "unittests")]
use crate::lib::__memory::allocator::{
    allocator_2d65, allocator_84fc, allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32,
};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::__utility::pair::{pair_FastTypeIdType_fn, pair_const_string_f1fd};
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::vector_ASTNode_ptr;
#[cfg(feature = "unittests")]
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_5172, raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32, raw_hash_map_FlatHashMapPolicy_State_ptr_i32,
    raw_hash_map_FlatHashMapPolicy_i32_i32, raw_hash_map_FlatHashMapPolicy_usize_i32, raw_hash_map_a222,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFA_State;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;

/// -----------------------------------------------------------------------------
/// absl::flat_hash_map
/// -----------------------------------------------------------------------------
///
/// An `absl::flat_hash_map<K, V>` is an unordered associative container which
/// has been optimized for both speed and memory footprint in most common use
/// cases. Its interface is similar to that of `std::unordered_map<K, V>` with
/// the following notable differences:
///
/// * Requires keys that are CopyConstructible
/// * Requires values that are MoveConstructible
/// * Supports heterogeneous lookup, through `find()`, `operator[]()` and
///   `insert()`, provided that the map is provided a compatible heterogeneous
///   hashing function and equality operator. See below for details.
/// * Invalidates any references and pointers to elements within the table after
///   `rehash()` and when the table is moved.
/// * Contains a `capacity()` member function indicating the number of element
///   slots (open, deleted, and empty) within the hash map.
/// * Returns `void` from the `erase(iterator)` overload.
/// * Constructors accept reservation size as an optional argument instead of
///   bucket count. Reservation size is the number of elements that fits in the
///   map before rehash.
/// * insert/emplace and other modification functions return special iterator
///   that doesn't support iteration. std::next(it) for such iterators would
///   always point to the end().
///
/// TODO(b/519468416): copy redacted version of notable differences to
/// node_hash_* files.
///
/// By default, `flat_hash_map` uses the `absl::Hash` hashing framework.
/// All fundamental and Abseil types that support the `absl::Hash` framework have
/// a compatible equality operator for comparing insertions into `flat_hash_map`.
/// If your type is not yet supported by the `absl::Hash` framework, see
/// absl/hash/hash.h for information on extending Abseil hashing to user-defined
/// types.
///
/// Using `absl::flat_hash_map` at interface boundaries in dynamically loaded
/// libraries (e.g. .dll, .so) is unsupported due to way `absl::Hash` values may
/// be randomized across dynamically loaded libraries.
///
/// To achieve heterogeneous lookup for custom types either `Hash` and `Eq` type
/// parameters can be used or `T` should have public inner types
/// `absl_container_hash` and (optionally) `absl_container_eq`. In either case,
/// `typename Hash::is_transparent` and `typename Eq::is_transparent` should be
/// well-formed. Both types are basically functors:
/// * `Hash` should support `size_t operator()(U val) const` that returns a hash
/// for the given `val`.
/// * `Eq` should support `bool operator()(U lhs, V rhs) const` that returns true
/// if `lhs` is equal to `rhs`.
///
/// In most cases `T` needs only to provide the `absl_container_hash`. In this
/// case `std::equal_to<void>` will be used instead of `eq` part.
///
/// NOTE: A `flat_hash_map` stores its value types directly inside its
/// implementation array to avoid memory indirection. Because a `flat_hash_map`
/// is designed to move data when rehashed, map values will not retain pointer
/// stability. If you require pointer stability, or if your values are large,
/// consider using `absl::flat_hash_map<Key, std::unique_ptr<Value>>` instead.
/// If your types are not moveable or you require pointer stability for keys,
/// consider `absl::node_hash_map`.
///
/// PERFORMANCE WARNING: Erasure & sparsity can negatively affect performance:
///  * Iteration takes O(capacity) time, not O(size).
///  * erase() slows down begin() and ++iterator.
///  * Capacity only shrinks on rehash() or clear() -- not on erase().
///
/// Example:
///
///   // Create a flat hash map of three strings (that map to strings)
///   absl::flat_hash_map<std::string, std::string> ducks =
///     {{"a", "huey"}, {"b", "dewey"}, {"c", "louie"}};
///
///   // Insert a new element into the flat hash map
///   ducks.insert({"d", "donald"});
///
///   // Force a rehash of the flat hash map
///   ducks.rehash(0);
///
///   // Find the element with the key "b"
///   std::string search_key = "b";
///   auto result = ducks.find(search_key);
///   if (result != ducks.end()) {
///     std::cout << "Result: " << result->second << std::endl;
///   }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct flat_hash_map<K, V, Hash, Eq, Allocator, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(K, V, Hash, Eq, Allocator)>,
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_FastTypeIdType_a1b0 = flat_hash_map<
    FastTypeIdType,
    Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    Hash<FastTypeIdType>,
    __Cr_equal_to_7c429<FastTypeIdType>,
    allocator<pair_FastTypeIdType_fn>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_FastTypeIdType_fn>,
>;

impl<K: Copy, V: Copy, Hash: Copy, Eq: Copy>
    flat_hash_map<K, V, Hash, Eq, allocator<pair<K, V>>, container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>>
{
    #[inline]
    pub unsafe fn new_T<const N: bool>(p1: *mut Self) -> Self {
        Self {
            base: container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::new_T::<N, Hash, Eq>(
                p1 as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn absl_dtor_7a24f(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::container_internal_dtor_3be67(
            this as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_7492d(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::container_internal_dtor_aedf3(
            this as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>,
        );
    }

    /// Constructors and Assignment Operators
    ///
    /// A flat_hash_map supports the same overload set as `std::unordered_map`
    /// for construction and assignment:
    ///
    /// *  Default constructor
    ///
    ///    // No allocation for the table's elements is made.
    ///    absl::flat_hash_map<int, std::string> map1;
    ///
    /// * Initializer List constructor
    ///
    ///   absl::flat_hash_map<int, std::string> map2 =
    ///       {{1, "huey"}, {2, "dewey"}, {3, "louie"},};
    ///
    /// * Copy constructor
    ///
    ///   absl::flat_hash_map<int, std::string> map3(map2);
    ///
    /// * Copy assignment operator
    ///
    ///   // Hash functor and Comparator are copied as well
    ///   absl::flat_hash_map<int, std::string> map4;
    ///   map4 = map3;
    ///
    /// * Move constructor
    ///
    ///   // Move is guaranteed efficient
    ///   absl::flat_hash_map<int, std::string> map5(std::move(map4));
    ///
    ///   // After the move, map4 is in a valid but unspecified state. The only
    ///   // operations guaranteed to be safe on a moved-from map are destruction,
    ///   // assignment, and clear(). Any other operation (e.g. size(), empty(),
    ///   // iteration) results in undefined behavior.
    ///
    /// * Move assignment operator
    ///
    ///   // May be efficient if allocators are compatible
    ///   absl::flat_hash_map<int, std::string> map6;
    ///   map6 = std::move(map5);
    ///
    ///   // Same moved-from guarantees apply to map5 after this operation.
    ///
    /// * Range constructor
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::flat_hash_map<int, std::string> map7(v.begin(), v.end());
    ///
    /// * from_range constructor (C++23)
    ///
    ///   std::vector<std::pair<int, std::string>> v = {{1, "a"}, {2, "b"}};
    ///   absl::flat_hash_map<int, std::string> map8(std::from_range, v);
    #[inline]
    pub unsafe fn absl_new_62f29() -> Self {
        Self {
            base: container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::container_internal_new_718d1(),
            _of: std::marker::PhantomData,
        }
    }
}

pub type flat_hash_map_0d1d = flat_hash_map<
    *const HeapObjectHeader,
    TraceDescriptor,
    HashEq_Hash<*const HeapObjectHeader>,
    HashEq_Eq<*const HeapObjectHeader>,
    allocator_8e21,
    raw_hash_map_a29d,
>;

pub type flat_hash_map_9789 = flat_hash_map<
    *const HeapObjectHeader,
    CppGraphBuilderImpl_WrapperInfo,
    HashEq_Hash<*const HeapObjectHeader>,
    HashEq_Eq<*const HeapObjectHeader>,
    allocator_1ef3,
    raw_hash_map_a4d1,
>;

impl flat_hash_map_9789 {
    #[inline]
    pub unsafe fn absl_dtor_342f3(this: *mut Self) {
        raw_hash_map_a4d1::container_internal_dtor_b5a5b(this as *mut raw_hash_map_a4d1);
    }
}

pub type flat_hash_map_e2cb = flat_hash_map<
    *const HeapObjectHeader,
    *mut HeapEntry,
    HashEq_Hash<*const HeapObjectHeader>,
    HashEq_Eq<*const HeapObjectHeader>,
    allocator_d3c4,
    raw_hash_map_869e,
>;

#[cfg(feature = "redline")]
pub type flat_hash_map_const_Node_ptr_6420 = flat_hash_map<
    *const Node,
    *mut Node,
    HashEq_Hash<*const Node>,
    HashEq_Eq<*const Node>,
    allocator_pair_const_Node_ptr_Node_ptr,
    raw_hash_map_62c9,
>;

pub type flat_hash_map_b442 = flat_hash_map<
    *const AstRawString,
    i32,
    HashEq_Hash<*const AstRawString>,
    HashEq_Eq<*const AstRawString>,
    ZoneAllocator_pair_const_AstRawString_ptr_i32,
    raw_hash_map_8a4b,
>;

impl flat_hash_map_b442 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_AstRawString_ptr_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AstRawString>,
        p3: HashEq_Eq<*const AstRawString>,
        p4: ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ) {
        raw_hash_map_8a4b::ctor_ZoneAllocator_pair_const_AstRawString_ptr_i32_ref(
            this as *mut raw_hash_map_8a4b,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_0b76c(this: *mut Self) {
        raw_hash_map_8a4b::container_internal_dtor_bbd0c(this as *mut raw_hash_map_8a4b);
    }
}

pub type flat_hash_map_dae9 = flat_hash_map<
    *const Instruction,
    SourcePosition,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
    ZoneAllocator_3628,
    raw_hash_map_9595,
>;

impl flat_hash_map_dae9 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_3628_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const Instruction>,
        p3: HashEq_Eq<*const Instruction>,
        p4: ZoneAllocator_3628,
    ) {
        raw_hash_map_9595::ctor_ZoneAllocator_3628_ref(this as *mut raw_hash_map_9595, p1, p2, p3, p4);
    }
}

pub type flat_hash_map_229e = flat_hash_map<
    *const AllocateOp,
    *const AllocateOp,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_6e76,
    raw_hash_map_423c,
>;

impl flat_hash_map_229e {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_6e76_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AllocateOp>,
        p3: HashEq_Eq<*const AllocateOp>,
        p4: ZoneAllocator_6e76,
    ) {
        raw_hash_map_423c::ctor_ZoneAllocator_6e76_ref(this as *mut raw_hash_map_423c, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_d5435(this: *mut Self) {
        raw_hash_map_423c::container_internal_dtor_06506(this as *mut raw_hash_map_423c);
    }
}

pub type flat_hash_map_632d = flat_hash_map<
    *const AllocateOp,
    u32,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    raw_hash_map_a461,
>;

impl flat_hash_map_632d {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_AllocateOp_ptr_u32_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const AllocateOp>,
        p3: HashEq_Eq<*const AllocateOp>,
        p4: ZoneAllocator_pair_const_AllocateOp_ptr_u32,
    ) {
        raw_hash_map_a461::ctor_ZoneAllocator_pair_const_AllocateOp_ptr_u32_ref(
            this as *mut raw_hash_map_a461,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_b0644(this: *mut Self) {
        raw_hash_map_a461::container_internal_dtor_c1da0(this as *mut raw_hash_map_a461);
    }
}

pub type flat_hash_map_c592 = flat_hash_map<
    *const BasicBlock,
    *const BasicBlock,
    HashEq_Hash<*const BasicBlock>,
    HashEq_Eq<*const BasicBlock>,
    ZoneAllocator_4cc7,
    raw_hash_map_6d01,
>;

impl flat_hash_map_c592 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_4cc7_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*const BasicBlock>,
        p3: HashEq_Eq<*const BasicBlock>,
        p4: ZoneAllocator_4cc7,
    ) {
        raw_hash_map_6d01::ctor_ZoneAllocator_4cc7_ref(this as *mut raw_hash_map_6d01, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_d6347(this: *mut Self) {
        raw_hash_map_6d01::container_internal_dtor_97ba4(this as *mut raw_hash_map_6d01);
    }
}

pub type flat_hash_map_0540 = flat_hash_map<
    *const NodeBase,
    MaglevGraphLabeller_NodeInfo,
    HashEq_Hash<*const NodeBase>,
    HashEq_Eq<*const NodeBase>,
    allocator_pair_const_NodeBase_ptr_NodeInfo,
    raw_hash_map_75d1,
>;

impl flat_hash_map_0540 {
    #[inline]
    pub unsafe fn absl_dtor_79490(this: *mut Self) {
        raw_hash_map_75d1::container_internal_dtor_fbb87(this as *mut raw_hash_map_75d1);
    }
}

pub type flat_hash_map_BasePage_ptr_6c47 = flat_hash_map<
    *mut BasePage,
    isize,
    hash<*mut BasePage>,
    HashEq_Eq<*mut BasePage>,
    allocator_pair_const_BasePage_ptr_isize,
    raw_hash_map_d2b8,
>;

impl rt::Destroy for flat_hash_map_BasePage_ptr_6c47 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_BasePage_ptr_6c47) {
        flat_hash_map_BasePage_ptr_6c47::absl_dtor_d13ec(this)
    }
}

impl flat_hash_map_BasePage_ptr_6c47 {
    #[inline]
    pub unsafe fn new_flat_hash_map_BasePage_ptr_6c47_ref(p1: *mut Self) -> Self {
        Self {
            base: raw_hash_map_d2b8::new_raw_hash_map_d2b8_ref(p1 as *mut raw_hash_map_d2b8),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn absl_dtor_d13ec(this: *mut Self) {
        raw_hash_map_d2b8::container_internal_dtor_8ba5b(this as *mut raw_hash_map_d2b8);
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_i32_i32_Hash_i32_bb20 = flat_hash_map<
    i32,
    i32,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator_pair_const_i32_i32,
    raw_hash_map_FlatHashMapPolicy_i32_i32,
>;

impl<K: Copy, V: Copy>
    flat_hash_map<
        K,
        V,
        Hash<K>,
        __Cr_equal_to_7c429<K>,
        allocator<pair<K, V>>,
        container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>,
    >
{
    #[inline]
    pub unsafe fn absl_dtor_5e6f5(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::container_internal_dtor_b86ef(
            this as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy<K, V>>,
        );
    }

    #[inline]
    pub unsafe fn absl_new_1afa1() -> Self {
        Self {
            base: container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy<K, V>>::container_internal_new_702b9(),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_i32_84a7 =
    flat_hash_map<i32, vector_ASTNode_ptr, Hash<i32>, __Cr_equal_to_7c429<i32>, allocator_84fc, raw_hash_map_a222>;

pub type flat_hash_map_i32_e38b = flat_hash_map<
    i32,
    DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    ZoneAllocator<pair_const_i32_9ae8>,
    raw_hash_map_cab4,
>;

impl flat_hash_map_i32_e38b {
    #[inline]
    pub unsafe fn ctor_Hash_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<i32>,
        p3: __Cr_equal_to_7c429<i32>,
        p4: ZoneAllocator<pair_const_i32_9ae8>,
    ) {
        raw_hash_map_cab4::ctor_Hash_i32_ref(this as *mut raw_hash_map_cab4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_d27dc(this: *mut Self) {
        raw_hash_map_cab4::container_internal_dtor_08271(this as *mut raw_hash_map_cab4);
    }
}

pub type flat_hash_map_i32_d8ae = flat_hash_map<
    i32,
    *mut HeapEntry,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator_pair_const_i32_HeapEntry_ptr,
    raw_hash_map_34be,
>;

pub type flat_hash_map_i32_c486 = flat_hash_map<
    i32,
    ParallelMoveResolver_GapMoveTargets<Register>,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_a75c9>,
    container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>,
>;

impl flat_hash_map_i32_c486 {
    #[inline]
    pub unsafe fn absl_dtor_7402f(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>::container_internal_dtor_3c8ad(this as *mut container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d>);
    }
}

pub type flat_hash_map_i32_cb71 = flat_hash_map<
    i32,
    ParallelMoveResolver_Register_1_GapMoveTargets,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator_pair_const_i32_GapMoveTargets,
    raw_hash_map_643d,
>;

impl flat_hash_map_i32_cb71 {
    #[inline]
    pub unsafe fn absl_dtor_0bdb5(this: *mut Self) {
        raw_hash_map_643d::container_internal_dtor_c936e(this as *mut raw_hash_map_643d);
    }
}

pub type flat_hash_map_i32_5357 = flat_hash_map<
    i32,
    ParallelMoveResolver_GapMoveTargets<XMMRegister>,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
    allocator<__Cr_pair_const_i32_GapMoveTargets_11e30>,
    container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>,
>;

impl flat_hash_map_i32_5357 {
    #[inline]
    pub unsafe fn absl_dtor_78d38(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>::container_internal_dtor_a19f5(this as *mut container_internal_raw_hash_map_b3e01<container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4>);
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_State_ptr_i32_d9a3 = flat_hash_map<
    *mut DFA_State,
    i32,
    HashEq_Hash<*mut DFA_State>,
    HashEq_Eq<*mut DFA_State>,
    allocator_pair_const_State_ptr_i32,
    raw_hash_map_FlatHashMapPolicy_State_ptr_i32,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_map_Regexp_ptr_i32_2156 = flat_hash_map<
    *mut Regexp,
    i32,
    HashEq_Hash<*mut Regexp>,
    HashEq_Eq<*mut Regexp>,
    allocator_pair_const_Regexp_ptr_i32,
    raw_hash_map_FlatHashMapPolicy_Regexp_ptr_i32,
>;

#[cfg(feature = "redline")]
pub type flat_hash_map_Scope_ptr_48fa = flat_hash_map<
    *mut Scope,
    flat_hash_set_string_view_8258,
    HashEq_Hash<*mut Scope>,
    HashEq_Eq<*mut Scope>,
    allocator_8b30,
    raw_hash_map_1f97,
>;

pub type flat_hash_map_pair_OpIndex_i32_3535 = flat_hash_map<
    pair<OpIndex, i32>,
    SnapshotTableKey_0019,
    Hash_pair_OpIndex_i32,
    equal_to_pair_OpIndex_i32,
    ZoneAllocator<pair_1028>,
    raw_hash_map_e356,
>;

impl flat_hash_map_pair_OpIndex_i32_3535 {
    #[inline]
    pub unsafe fn ctor_Hash_pair_OpIndex_i32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash_pair_OpIndex_i32,
        p3: equal_to_pair_OpIndex_i32,
        p4: ZoneAllocator<pair_1028>,
    ) {
        raw_hash_map_e356::ctor_Hash_pair_OpIndex_i32_ref(this as *mut raw_hash_map_e356, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_ddf57(this: *mut Self) {
        raw_hash_map_e356::container_internal_dtor_bf363(this as *mut raw_hash_map_e356);
    }
}

pub type flat_hash_map_string_9344 = flat_hash_map<
    basic_string<i8>,
    pair<Option<unsafe fn()>, Option<unsafe fn()>>,
    StringHash,
    StringEq,
    allocator<pair_const_string_pair_fn_fn>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_pair_fn_fn>,
>;

pub type flat_hash_map_string_string_e516 = flat_hash_map<
    basic_string<i8>,
    basic_string<i8>,
    StringHash,
    StringEq,
    allocator<pair_const_string_const_string>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_string>,
>;

#[cfg(feature = "unittests")]
pub type flat_hash_map_string_f9bb = flat_hash_map<
    basic_string<i8>,
    unique_ptr_MoveOnlyAny,
    StringHash,
    StringEq,
    allocator<pair_const_string_f1fd>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny>,
>;

pub type flat_hash_map_string_8493 = flat_hash_map<
    basic_string<i8>,
    *mut HeapEntry,
    StringHash,
    StringEq,
    allocator<pair_const_string_HeapEntry_ptr>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_HeapEntry_ptr>,
>;

impl flat_hash_map_string_8493 {
    #[inline]
    pub unsafe fn absl_dtor_e782f(this: *mut Self) {
        container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_string_HeapEntry_ptr>::container_internal_dtor_214e1(
            this as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_HeapEntry_ptr>,
        );
    }
}

#[cfg(feature = "redline")]
pub type flat_hash_map_string_view_c067 = flat_hash_map<
    basic_string_view<i8, char_traits_i8>,
    *mut Binding,
    StringHash,
    StringEq,
    allocator<pair_const_string_view_Binding_ptr>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_string_view_Binding_ptr>,
>;

pub type flat_hash_map_u32_u32_Hash_u32_a691 =
    flat_hash_map<u32, u32, Hash<u32>, __Cr_equal_to_7c429<u32>, ZoneAllocator_pair_const_u32_u32, raw_hash_map_171c>;

impl flat_hash_map_u32_u32_Hash_u32_a691 {
    #[inline]
    pub unsafe fn ctor_Hash_u32_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<u32>,
        p3: __Cr_equal_to_7c429<u32>,
        p4: ZoneAllocator_pair_const_u32_u32,
    ) {
        raw_hash_map_171c::ctor_Hash_u32_ref(this as *mut raw_hash_map_171c, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_9b38c(this: *mut Self) {
        raw_hash_map_171c::container_internal_dtor_ba81b(this as *mut raw_hash_map_171c);
    }
}

pub type flat_hash_map_u32_6e5c = flat_hash_map<
    u32,
    *mut HeapEntry,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    allocator_pair_const_u32_HeapEntry_ptr,
    raw_hash_map_be86,
>;

pub type flat_hash_map_u32_Snapshot_9bbc = flat_hash_map<
    u32,
    SnapshotTable_Snapshot<*mut ValueNode>,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    allocator<pair_const_u32_Snapshot>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_u32_Snapshot>,
>;

pub type flat_hash_map_u32_2581 = flat_hash_map<
    u32,
    RegallocBlockInfo_RegallocLoopInfo,
    Hash<u32>,
    __Cr_equal_to_7c429<u32>,
    allocator_pair_const_u32_RegallocLoopInfo,
    raw_hash_map_f21a,
>;

impl flat_hash_map_u32_2581 {
    #[inline]
    pub unsafe fn absl_dtor_76ddf(this: *mut Self) {
        raw_hash_map_f21a::container_internal_dtor_47073(this as *mut raw_hash_map_f21a);
    }
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_usize_i32_dfb1 = flat_hash_map<
    usize,
    i32,
    Hash<usize>,
    __Cr_equal_to_7c429<usize>,
    allocator_pair_const_usize_i32,
    raw_hash_map_FlatHashMapPolicy_usize_i32,
>;

pub type flat_hash_map_usize_46d1 = flat_hash_map<
    usize,
    Handle<HeapNumber>,
    Hash<usize>,
    __Cr_equal_to_7c429<usize>,
    allocator<pair_const_usize_Handle_HeapNumber>,
    container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_usize_Handle_HeapNumber>,
>;

impl rt::Destroy for flat_hash_map_usize_46d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_usize_46d1) { flat_hash_map_usize_46d1::absl_dtor_7a24f(this) }
}

#[cfg(feature = "unittests")]
pub type flat_hash_map_SnapshotScopeId_3cfc = flat_hash_map<
    SnapshotScopeId,
    *mut SnapshotSourceScopeData,
    Hash<SnapshotScopeId>,
    __Cr_equal_to_7c429<SnapshotScopeId>,
    allocator_2d65,
    raw_hash_map_5172,
>;

pub type flat_hash_map_Isolate_ptr_8510 = flat_hash_map<
    *mut Isolate,
    vector_PooledVirtualMemory,
    HashEq_Hash<*mut Isolate>,
    HashEq_Eq<*mut Isolate>,
    allocator_1d69,
    raw_hash_map_e56d,
>;

impl rt::Destroy for flat_hash_map_Isolate_ptr_8510 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_Isolate_ptr_8510) {
        flat_hash_map_Isolate_ptr_8510::absl_dtor_7ee50(this)
    }
}

impl flat_hash_map_Isolate_ptr_8510 {
    #[inline]
    pub unsafe fn op_assign_flat_hash_map_Isolate_ptr_8510_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_e56d::op_assign_raw_hash_map_e56d_ref(
            this as *mut raw_hash_map_e56d,
            p1 as *mut raw_hash_map_e56d,
        );
        this
    }

    #[inline]
    pub unsafe fn absl_dtor_7ee50(this: *mut Self) {
        raw_hash_map_e56d::container_internal_dtor_02ea2(this as *mut raw_hash_map_e56d);
    }
}

pub type flat_hash_map_Isolate_ptr_9a48 = flat_hash_map<
    *mut Isolate,
    vector_PooledPage,
    HashEq_Hash<*mut Isolate>,
    HashEq_Eq<*mut Isolate>,
    allocator_4abe,
    raw_hash_map_94c3,
>;

impl rt::Destroy for flat_hash_map_Isolate_ptr_9a48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_Isolate_ptr_9a48) {
        flat_hash_map_Isolate_ptr_9a48::absl_dtor_dc4c6(this)
    }
}

impl flat_hash_map_Isolate_ptr_9a48 {
    #[inline]
    pub unsafe fn op_assign_flat_hash_map_Isolate_ptr_9a48_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_94c3::op_assign(this as *mut raw_hash_map_94c3, p1 as *mut raw_hash_map_94c3);
        this
    }

    #[inline]
    pub unsafe fn absl_dtor_dc4c6(this: *mut Self) {
        raw_hash_map_94c3::container_internal_dtor_6fee4(this as *mut raw_hash_map_94c3);
    }
}

pub type flat_hash_map_MutablePage_ptr_70d8 = flat_hash_map<
    *mut MutablePage,
    unique_ptr_TypedSlots,
    hash_MutablePage_ptr,
    HashEq_Eq<*mut MutablePage>,
    allocator_bcf2,
    raw_hash_map_10df,
>;

impl flat_hash_map_MutablePage_ptr_70d8 {
    #[inline]
    pub unsafe fn absl_dtor_4b9df(this: *mut Self) {
        raw_hash_map_10df::container_internal_dtor_b0861(this as *mut raw_hash_map_10df);
    }
}

pub type flat_hash_map_3705 = flat_hash_map<
    Tagged_HeapObject,
    SmallVector_Tagged_HeapObject_1,
    Object_Hasher,
    Object_KeyEqualSafe,
    allocator_5983,
    raw_hash_map_d8b2,
>;

impl flat_hash_map_3705 {
    #[inline]
    pub unsafe fn absl_dtor_2a93b(this: *mut Self) { raw_hash_map_d8b2::dtor(this as *mut raw_hash_map_d8b2); }

    #[inline]
    pub unsafe fn absl_new_e2136() -> Self { Self { base: raw_hash_map_d8b2::new(), _of: std::marker::PhantomData } }
}

pub type flat_hash_map_WasmCodePointer_5673 = flat_hash_map<
    WasmCodePointer,
    u32,
    Hash<WasmCodePointer>,
    __Cr_equal_to_7c429<WasmCodePointer>,
    allocator_pair_const_WasmCodePointer_u32,
    raw_hash_map_991b,
>;

impl rt::Destroy for flat_hash_map_WasmCodePointer_5673 {
    #[inline(always)]
    unsafe fn destroy(this: *mut flat_hash_map_WasmCodePointer_5673) {
        flat_hash_map_WasmCodePointer_5673::absl_dtor_5e6f5(this)
    }
}

pub type flat_hash_map_Block_ptr_98ca = flat_hash_map<
    *mut Block,
    TurboshaftGraphBuildingInterface_BlockPhis,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    raw_hash_map_dcfe,
>;

impl flat_hash_map_Block_ptr_98ca {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_Block_ptr_BlockPhis_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Block>,
        p3: HashEq_Eq<*mut Block>,
        p4: ZoneAllocator_pair_const_Block_ptr_BlockPhis,
    ) {
        raw_hash_map_dcfe::ctor_ZoneAllocator_pair_const_Block_ptr_BlockPhis_ref(
            this as *mut raw_hash_map_dcfe,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_84c16(this: *mut Self) {
        raw_hash_map_dcfe::container_internal_dtor_de4c9(this as *mut raw_hash_map_dcfe);
    }
}

pub type flat_hash_map_BlockIndex_caf5 = flat_hash_map<
    BlockIndex,
    __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>,
    Hash<BlockIndex>,
    __Cr_equal_to_7c429<BlockIndex>,
    ZoneAllocator<pair_const_BlockIndex_035c>,
    raw_hash_map_b5e4,
>;

impl flat_hash_map_BlockIndex_caf5 {
    #[inline]
    pub unsafe fn ctor_Hash_BlockIndex_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<BlockIndex>,
        p3: __Cr_equal_to_7c429<BlockIndex>,
        p4: ZoneAllocator<pair_const_BlockIndex_035c>,
    ) {
        raw_hash_map_b5e4::ctor_Hash_BlockIndex_ref(this as *mut raw_hash_map_b5e4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_173b4(this: *mut Self) {
        raw_hash_map_b5e4::container_internal_dtor_50186(this as *mut raw_hash_map_b5e4);
    }
}

pub type flat_hash_map_MemoryAddress_764a = flat_hash_map<
    MemoryAddress,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
    ZoneAllocator_93c7,
    raw_hash_map_53b4,
>;

impl flat_hash_map_MemoryAddress_764a {
    #[inline]
    pub unsafe fn ctor_Hash_MemoryAddress_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<MemoryAddress>,
        p3: __Cr_equal_to_7c429<MemoryAddress>,
        p4: ZoneAllocator_93c7,
    ) {
        raw_hash_map_53b4::ctor_Hash_MemoryAddress_ref(this as *mut raw_hash_map_53b4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_5a88a(this: *mut Self) {
        raw_hash_map_53b4::container_internal_dtor_41666(this as *mut raw_hash_map_53b4);
    }
}

pub type flat_hash_map_OpIndex_d7c2 = flat_hash_map<
    OpIndex,
    ZoneVector<OpIndex>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
    raw_hash_map_7ff4,
>;

impl flat_hash_map_OpIndex_d7c2 {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_e54b2(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
    ) {
        raw_hash_map_7ff4::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_a7677(
            this as *mut raw_hash_map_7ff4,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_4fdb3(this: *mut Self) {
        raw_hash_map_7ff4::container_internal_dtor_3d86b(this as *mut raw_hash_map_7ff4);
    }
}

pub type flat_hash_map_OpIndex_BaseData_bb73 = flat_hash_map<
    OpIndex,
    BaseData,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    raw_hash_map_5dd3,
>;

impl flat_hash_map_OpIndex_BaseData_bb73 {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_f2ff5(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    ) {
        raw_hash_map_5dd3::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_9ca33(
            this as *mut raw_hash_map_5dd3,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_90a18(this: *mut Self) {
        raw_hash_map_5dd3::container_internal_dtor_4bc59(this as *mut raw_hash_map_5dd3);
    }
}

pub type flat_hash_map_OpIndex_a3fc = flat_hash_map<
    OpIndex,
    BlockIndex,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_pair_const_OpIndex_BlockIndex,
    raw_hash_map_6d5e,
>;

impl flat_hash_map_OpIndex_a3fc {
    #[inline]
    pub unsafe fn new_flat_hash_map_OpIndex_a3fc_ref(p1: *mut Self) -> Self {
        Self { base: raw_hash_map_6d5e::new(p1 as *mut raw_hash_map_6d5e), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        raw_hash_map_6d5e::op_assign(this as *mut raw_hash_map_6d5e, p1 as *mut raw_hash_map_6d5e);
        this
    }

    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_f2638(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator_pair_const_OpIndex_BlockIndex,
    ) {
        raw_hash_map_6d5e::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_b8bcc(
            this as *mut raw_hash_map_6d5e,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_26b47(this: *mut Self) {
        raw_hash_map_6d5e::container_internal_dtor_b24bc(this as *mut raw_hash_map_6d5e);
    }
}

pub type flat_hash_map_OpIndex_47ff = flat_hash_map<
    OpIndex,
    SnapshotTableKey<bool, NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_22af>,
    raw_hash_map_6ad4,
>;

impl flat_hash_map_OpIndex_47ff {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_89748(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_22af>,
    ) {
        raw_hash_map_6ad4::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_69915(
            this as *mut raw_hash_map_6ad4,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_464fa(this: *mut Self) {
        raw_hash_map_6ad4::container_internal_dtor_e180a(this as *mut raw_hash_map_6ad4);
    }
}

pub type flat_hash_map_OpIndex_d45b = flat_hash_map<
    OpIndex,
    SnapshotTableKey<MapMaskAndOr, NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_0ba2>,
    raw_hash_map_e44a,
>;

impl flat_hash_map_OpIndex_d45b {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_54b49(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_0ba2>,
    ) {
        raw_hash_map_e44a::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_08921(
            this as *mut raw_hash_map_e44a,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_220f7(this: *mut Self) {
        raw_hash_map_e44a::container_internal_dtor_3d1b2(this as *mut raw_hash_map_e44a);
    }
}

pub type flat_hash_map_OpIndex_e394 = flat_hash_map<
    OpIndex,
    SnapshotTableKey<ValueType, NoKeyData>,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator<pair_const_OpIndex_54da>,
    raw_hash_map_23c6,
>;

impl flat_hash_map_OpIndex_e394 {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_3c18e(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator<pair_const_OpIndex_54da>,
    ) {
        raw_hash_map_23c6::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_e1003(
            this as *mut raw_hash_map_23c6,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_4bc1d(this: *mut Self) {
        raw_hash_map_23c6::container_internal_dtor_3b473(this as *mut raw_hash_map_23c6);
    }
}

pub type flat_hash_map_OpIndex_d12c = flat_hash_map<
    OpIndex,
    *mut StringEscapeAnalysisReducer_6c3f_Deduplicator,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
    ZoneAllocator_3338,
    raw_hash_map_3545,
>;

impl flat_hash_map_OpIndex_d12c {
    #[inline]
    pub unsafe fn absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_ffb5c(
        this: *mut Self,
        p1: usize,
        p2: Hash<OpIndex>,
        p3: __Cr_equal_to_7c429<OpIndex>,
        p4: ZoneAllocator_3338,
    ) {
        raw_hash_map_3545::container_internal_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_ea13a(
            this as *mut raw_hash_map_3545,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_7b7f3(this: *mut Self) {
        raw_hash_map_3545::container_internal_dtor_dc12c(this as *mut raw_hash_map_3545);
    }
}

pub type flat_hash_map_V_String__0b86 = flat_hash_map<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
    ZoneAllocator<pair_const_V_String__c781>,
    raw_hash_map_f846,
>;

impl flat_hash_map_V_String__0b86 {
    #[inline]
    pub unsafe fn ctor_Hash_V_String__ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<V<String_>>,
        p3: __Cr_equal_to_7c429<V<String_>>,
        p4: ZoneAllocator<pair_const_V_String__c781>,
    ) {
        raw_hash_map_f846::ctor_Hash_V_String__ref(this as *mut raw_hash_map_f846, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_a2942(this: *mut Self) {
        raw_hash_map_f846::container_internal_dtor_ff97e(this as *mut raw_hash_map_f846);
    }
}

pub type flat_hash_map_BasicBlock_ptr_3096 = flat_hash_map<
    *mut BasicBlock,
    *mut ZoneVector_pair_Phi_ptr_Key,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_7189,
    raw_hash_map_7950,
>;

impl flat_hash_map_BasicBlock_ptr_3096 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_7189_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator_7189,
    ) {
        raw_hash_map_7950::ctor_ZoneAllocator_7189_ref(this as *mut raw_hash_map_7950, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_6d659(this: *mut Self) {
        raw_hash_map_7950::container_internal_dtor_e132c(this as *mut raw_hash_map_7950);
    }
}

pub type flat_hash_map_BasicBlock_ptr_bd10 = flat_hash_map<
    *mut BasicBlock,
    SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
    raw_hash_map_c881,
>;

impl flat_hash_map_BasicBlock_ptr_bd10 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_941c_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
    ) {
        raw_hash_map_c881::ctor_ZoneAllocator_941c_ref(this as *mut raw_hash_map_c881, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_6249b(this: *mut Self) {
        raw_hash_map_c881::container_internal_dtor_5dd36(this as *mut raw_hash_map_c881);
    }
}

pub type flat_hash_map_BasicBlock_ptr_7442 = flat_hash_map<
    *mut BasicBlock,
    *mut BasicBlock,
    HashEq_Hash<*mut BasicBlock>,
    HashEq_Eq<*mut BasicBlock>,
    ZoneAllocator_5449,
    raw_hash_map_9858,
>;

impl flat_hash_map_BasicBlock_ptr_7442 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_5449_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut BasicBlock>,
        p3: HashEq_Eq<*mut BasicBlock>,
        p4: ZoneAllocator_5449,
    ) {
        raw_hash_map_9858::ctor_ZoneAllocator_5449_ref(this as *mut raw_hash_map_9858, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_81ce2(this: *mut Self) {
        raw_hash_map_9858::container_internal_dtor_2ec73(this as *mut raw_hash_map_9858);
    }
}

pub type flat_hash_map_DeoptFrame_ptr_79aa = flat_hash_map<
    *mut DeoptFrame,
    pair<crate::src::interpreter::bytecode_register::Register, i32>,
    HashEq_Hash<*mut DeoptFrame>,
    HashEq_Eq<*mut DeoptFrame>,
    ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
    raw_hash_map_cd73,
>;

impl flat_hash_map_DeoptFrame_ptr_79aa {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_de54_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut DeoptFrame>,
        p3: HashEq_Eq<*mut DeoptFrame>,
        p4: ZoneAllocator<pair_DeoptFrame_ptr_pair_Register_i32>,
    ) {
        raw_hash_map_cd73::ctor_ZoneAllocator_de54_ref(this as *mut raw_hash_map_cd73, p1, p2, p3, p4);
    }
}

pub type flat_hash_map_8427 = flat_hash_map<
    *mut InlinedAllocation,
    *mut BasicBlock,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_eebc,
    raw_hash_map_2dff,
>;

impl flat_hash_map_8427 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_eebc_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut InlinedAllocation>,
        p3: HashEq_Eq<*mut InlinedAllocation>,
        p4: ZoneAllocator_eebc,
    ) {
        raw_hash_map_2dff::ctor_ZoneAllocator_eebc_ref(this as *mut raw_hash_map_2dff, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_cf30a(this: *mut Self) {
        raw_hash_map_2dff::container_internal_dtor_d00a0(this as *mut raw_hash_map_2dff);
    }
}

pub type flat_hash_map_b0d9 = flat_hash_map<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
    ZoneAllocator_1b93,
    raw_hash_map_7b28,
>;

impl flat_hash_map_b0d9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut InlinedAllocation>,
        p3: HashEq_Eq<*mut InlinedAllocation>,
        p4: ZoneAllocator_1b93,
    ) {
        raw_hash_map_7b28::ctor(this as *mut raw_hash_map_7b28, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_6838d(this: *mut Self) {
        raw_hash_map_7b28::container_internal_dtor_f25c6(this as *mut raw_hash_map_7b28);
    }
}

pub type flat_hash_map_d656 = flat_hash_map<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEq_Hash<*mut LoadTaggedField>,
    HashEq_Eq<*mut LoadTaggedField>,
    ZoneAllocator_2516,
    raw_hash_map_29b4,
>;

impl flat_hash_map_d656 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_2516_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut LoadTaggedField>,
        p3: HashEq_Eq<*mut LoadTaggedField>,
        p4: ZoneAllocator_2516,
    ) {
        raw_hash_map_29b4::ctor_ZoneAllocator_2516_ref(this as *mut raw_hash_map_29b4, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_5082b(this: *mut Self) {
        raw_hash_map_29b4::container_internal_dtor_e4f73(this as *mut raw_hash_map_29b4);
    }
}

pub type flat_hash_map_NodeBase_ptr_c67a = flat_hash_map<
    *mut NodeBase,
    SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
    ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
    raw_hash_map_81ac,
>;

impl flat_hash_map_NodeBase_ptr_c67a {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut NodeBase>,
        p3: HashEq_Eq<*mut NodeBase>,
        p4: ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
    ) {
        raw_hash_map_81ac::ctor_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ref(
            this as *mut raw_hash_map_81ac,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_ee173(this: *mut Self) {
        raw_hash_map_81ac::container_internal_dtor_4d0c2(this as *mut raw_hash_map_81ac);
    }
}

pub type flat_hash_map_ObjectField_Key_4806 = flat_hash_map<
    ObjectField,
    Key,
    Hash<ObjectField>,
    __Cr_equal_to_7c429<ObjectField>,
    ZoneAllocator_pair_const_ObjectField_Key,
    raw_hash_map_9532,
>;

impl flat_hash_map_ObjectField_Key_4806 {
    #[inline]
    pub unsafe fn ctor_Hash_ObjectField_ref(
        this: *mut Self,
        p1: usize,
        p2: Hash<ObjectField>,
        p3: __Cr_equal_to_7c429<ObjectField>,
        p4: ZoneAllocator_pair_const_ObjectField_Key,
    ) {
        raw_hash_map_9532::ctor_Hash_ObjectField_ref(this as *mut raw_hash_map_9532, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_394be(this: *mut Self) {
        raw_hash_map_9532::container_internal_dtor_44fa4(this as *mut raw_hash_map_9532);
    }
}

pub type flat_hash_map_Phi_ptr_9637 = flat_hash_map<
    *mut Phi,
    SnapshotTableKey<*mut ValueNode, NoKeyData>,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator<pair_Phi_ptr_13cd>,
    raw_hash_map_408a,
>;

impl flat_hash_map_Phi_ptr_9637 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_f68d_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Phi>,
        p3: HashEq_Eq<*mut Phi>,
        p4: ZoneAllocator<pair_Phi_ptr_13cd>,
    ) {
        raw_hash_map_408a::ctor_ZoneAllocator_f68d_ref(this as *mut raw_hash_map_408a, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_34245(this: *mut Self) {
        raw_hash_map_408a::container_internal_dtor_19569(this as *mut raw_hash_map_408a);
    }
}

pub type flat_hash_map_Phi_ptr_Phi_ptr_3a72 = flat_hash_map<
    *mut Phi,
    *mut Phi,
    HashEq_Hash<*mut Phi>,
    HashEq_Eq<*mut Phi>,
    ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    raw_hash_map_9039,
>;

impl flat_hash_map_Phi_ptr_Phi_ptr_3a72 {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_Phi_ptr_Phi_ptr_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut Phi>,
        p3: HashEq_Eq<*mut Phi>,
        p4: ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ) {
        raw_hash_map_9039::ctor_ZoneAllocator_pair_const_Phi_ptr_Phi_ptr_ref(
            this as *mut raw_hash_map_9039,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_18b52(this: *mut Self) {
        raw_hash_map_9039::container_internal_dtor_09eeb(this as *mut raw_hash_map_9039);
    }
}

pub type flat_hash_map_ValueNode_ptr_810b = flat_hash_map<
    *mut ValueNode,
    isize,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_pair_const_ValueNode_ptr_isize,
    raw_hash_map_2057,
>;

impl flat_hash_map_ValueNode_ptr_810b {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_pair_const_ValueNode_ptr_isize_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_pair_const_ValueNode_ptr_isize,
    ) {
        raw_hash_map_2057::ctor_ZoneAllocator_pair_const_ValueNode_ptr_isize_ref(
            this as *mut raw_hash_map_2057,
            p1,
            p2,
            p3,
            p4,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_97328(this: *mut Self) {
        raw_hash_map_2057::container_internal_dtor_0b34f(this as *mut raw_hash_map_2057);
    }
}

pub type flat_hash_map_ValueNode_ptr_06ad = flat_hash_map<
    *mut ValueNode,
    *mut BasicBlock,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_40c4,
    raw_hash_map_b25f,
>;

impl flat_hash_map_ValueNode_ptr_06ad {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_40c4_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_40c4,
    ) {
        raw_hash_map_b25f::ctor_ZoneAllocator_40c4_ref(this as *mut raw_hash_map_b25f, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_fd412(this: *mut Self) {
        raw_hash_map_b25f::container_internal_dtor_64079(this as *mut raw_hash_map_b25f);
    }
}

pub type flat_hash_map_ValueNode_ptr_797e = flat_hash_map<
    *mut ValueNode,
    *mut ValueNode,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
    ZoneAllocator_3672,
    raw_hash_map_d3fc,
>;

impl flat_hash_map_ValueNode_ptr_797e {
    #[inline]
    pub unsafe fn ctor_ZoneAllocator_3672_ref(
        this: *mut Self,
        p1: usize,
        p2: HashEq_Hash<*mut ValueNode>,
        p3: HashEq_Eq<*mut ValueNode>,
        p4: ZoneAllocator_3672,
    ) {
        raw_hash_map_d3fc::ctor_ZoneAllocator_3672_ref(this as *mut raw_hash_map_d3fc, p1, p2, p3, p4);
    }

    #[inline]
    pub unsafe fn absl_dtor_8199e(this: *mut Self) {
        raw_hash_map_d3fc::container_internal_dtor_42f03(this as *mut raw_hash_map_d3fc);
    }
}

impl<T: Copy, V: Copy, Hash: Copy>
    flat_hash_map<
        *mut T,
        V,
        Hash,
        HashEq_Eq<*mut T>,
        allocator<pair<*mut T, V>>,
        container_internal_raw_hash_map_e1163<FlatHashMapPolicy<*mut T, V>, Hash>,
    >
{
    #[inline]
    pub unsafe fn absl_new_b3b2b() -> Self {
        Self { base: container_internal_raw_hash_map_e1163::<FlatHashMapPolicy<*mut T, V>, Hash>::container_internal_new_9d9ed(), _of: std::marker::PhantomData }
    }
}

/// These members are common to all template instantiations, so we factor them
/// out into this base class to avoid re-instantiating similar templates multiple
/// times, reducing compilation time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicyBase {
    pub _empty: u8,
}

impl FlatHashMapPolicyBase {
    #[inline]
    pub unsafe fn apply_1879(f: EqualElement<*const i8, StringEq>, args: *mut pair_const_string_HeapEntry_ptr) -> bool {
        DecomposePair_088f(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_660_47221<T: Copy, U: Copy>(
        f: *mut EqualElement<*const T, HashEq_Eq<*const T>>,
        args: *mut pair<*const T, U>,
    ) -> bool {
        container_internal_DecomposePair_T_T_266_6527f::<T, U>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_660_3f057<T: Copy, U: Copy, V: Copy>(
        f: *mut EqualElement<*mut T, HashEq_Eq<*mut U>>,
        args: *mut pair<*mut U, V>,
    ) -> bool {
        container_internal_DecomposePair_T_T_266_f14f5::<T, U, V>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_T_T_660_63345<T: Copy, U: Copy>(
        f: *mut EqualElement<*mut T, HashEq_Eq<*const T>>,
        args: *mut pair<*const T, U>,
    ) -> bool {
        container_internal_DecomposePair_T_T_266_bdf85::<T, U>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_i32_equal_to_i32_ref<T: Copy>(
        f: *mut EqualElement_i32_equal_to_i32,
        args: *mut pair<i32, T>,
    ) -> bool {
        DecomposePair_EqualElement_i32_equal_to_i32_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_mutrtcvoid_Eq_ref<T: Copy>(
        f: *mut EqualElement_mutrtcvoid_Eq,
        args: *mut pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
    ) -> bool {
        DecomposePair_EqualElement_mutrtcvoid_Eq_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_string_view_StringEq_ref<T: Copy>(
        f: EqualElement_string_view_StringEq,
        args: *mut pair<basic_string<i8>, T>,
    ) -> bool {
        DecomposePair_EqualElement_string_view_StringEq_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_u32_equal_to_u32_ref<T: Copy>(
        f: *mut EqualElement_u32_equal_to_u32,
        args: *mut pair<u32, T>,
    ) -> bool {
        DecomposePair_EqualElement_u32_equal_to_u32_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_usize_equal_to_usize_ref<T: Copy>(
        f: *mut EqualElement_usize_equal_to_usize,
        args: *mut pair<usize, T>,
    ) -> bool {
        DecomposePair_EqualElement_usize_equal_to_usize_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_EqualElement_OpIndex_equal_to_OpIndex_ref<T: Copy>(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        args: *mut pair<OpIndex, T>,
    ) -> bool {
        DecomposePair_EqualElement_OpIndex_equal_to_OpIndex_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_660_07171<T: Copy, U: Copy>(
        f: *mut HashElement<HashEq_Hash<*const T>, true, 0>,
        args: *mut pair<*const T, U>,
    ) -> usize {
        container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_42f6f::<T, U>(f, args)
    }

    #[inline]
    pub unsafe fn container_internal_apply_HashElement_Hash_1_0_ref_T_660_9a85d<T: Copy, U: Copy>(
        f: *mut HashElement<HashEq_Hash<*mut T>, true, 0>,
        args: *mut pair<*mut T, U>,
    ) -> usize {
        container_internal_DecomposePair_HashElement_Hash_1_0_ref_T_266_7935b::<T, U>(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_StringHash_1_0_ref<T: Copy>(
        f: *mut HashElement_StringHash_1_0,
        args: *mut pair<basic_string<i8>, T>,
    ) -> usize {
        DecomposePair_HashElement_StringHash_1_0_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_i32_1_0_ref<T: Copy>(
        f: *mut HashElement_Hash_i32_1_0,
        args: *mut pair<i32, T>,
    ) -> usize {
        DecomposePair_HashElement_Hash_i32_1_0_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_u32_1_0_ref<T: Copy>(
        f: *mut HashElement_Hash_u32_1_0,
        args: *mut pair<u32, T>,
    ) -> usize {
        DecomposePair_HashElement_Hash_u32_1_0_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_usize_1_0_ref<T: Copy>(
        f: *mut HashElement_Hash_usize_1_0,
        args: *mut pair<usize, T>,
    ) -> usize {
        DecomposePair_HashElement_Hash_usize_1_0_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn apply_HashElement_Hash_OpIndex_1_0_ref<T: Copy>(
        f: *mut HashElement_Hash_OpIndex_1_0,
        args: *mut pair<OpIndex, T>,
    ) -> usize {
        DecomposePair_HashElement_Hash_OpIndex_1_0_ref::<T>(f, args)
    }

    #[inline]
    pub unsafe fn value<K: Copy, V: Copy>(kv: *mut pair<K, V>) -> *mut V { &raw mut (*kv).second }

    #[inline]
    pub unsafe fn value_673<K: Copy, V: Copy>(kv: *const pair<K, V>) -> *const V { &raw const (*kv).second }

    #[inline]
    pub unsafe fn apply_7ee4(f: *mut EqualElement_pair_OpIndex_i32_c3a8, args: *mut pair_1028) -> bool {
        DecomposePair_d7e6(f, args)
    }

    #[inline]
    pub unsafe fn apply_a136(
        f: EqualElement<Tagged_HeapObject, Object_KeyEqualSafe>,
        args: *mut pair<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) -> bool {
        DecomposePair_a2cd(f, args)
    }

    #[inline]
    pub unsafe fn apply_33e3(f: *mut EqualElement_WasmCodePointer_3eea, args: *mut pair<WasmCodePointer, u32>) -> bool {
        DecomposePair_f2de(f, args)
    }

    #[inline]
    pub unsafe fn apply_5cd3(
        f: *mut EqualElement_BlockIndex_equal_to_BlockIndex,
        args: *mut pair_const_BlockIndex_035c,
    ) -> bool {
        DecomposePair_9424(f, args)
    }

    #[inline]
    pub unsafe fn apply_65e6(
        f: *mut EqualElement_MemoryAddress_88ca,
        args: *mut pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    ) -> bool {
        DecomposePair_b942(f, args)
    }

    #[inline]
    pub unsafe fn apply_1fd1(
        f: *mut EqualElement_V_String__equal_to_V_String_,
        args: *mut pair_const_V_String__c781,
    ) -> bool {
        DecomposePair_c7ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_7223(f: *mut EqualElement_Abort_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6b49(f, args)
    }

    #[inline]
    pub unsafe fn apply_dfd5(
        f: *mut EqualElement_AllocateElementsArray_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_63a9(f, args)
    }

    #[inline]
    pub unsafe fn apply_7bb7(
        f: *mut EqualElement_AllocationBlock_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ced(f, args)
    }

    #[inline]
    pub unsafe fn apply_014c(
        f: *mut EqualElement_ArgumentsElements_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2f8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_d1e8(
        f: *mut EqualElement_ArgumentsLength_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3946(f, args)
    }

    #[inline]
    pub unsafe fn apply_5b82(f: *mut EqualElement_8909, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8d89(f, args)
    }

    #[inline]
    pub unsafe fn apply_4e11(f: *mut EqualElement_AssertInt32_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1172(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe6e(f: *mut EqualElement_AssertPeeled_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_69be(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcb4(
        f: *mut EqualElement_AssertRangeFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_230c(f, args)
    }

    #[inline]
    pub unsafe fn apply_3e67(
        f: *mut EqualElement_AssertRangeInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_898a(f, args)
    }

    #[inline]
    pub unsafe fn apply_543e(f: *mut EqualElement_AssumeMap_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_83c8(f, args)
    }

    #[inline]
    pub unsafe fn apply_a3c2(f: *mut EqualElement_AssumeType_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_dde8(f, args)
    }

    #[inline]
    pub unsafe fn apply_0bef(
        f: *mut EqualElement_BigIntBinaryOperation_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4fea(f, args)
    }

    #[inline]
    pub unsafe fn apply_6b47(f: *mut EqualElement_BigIntCompare_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0b9c(f, args)
    }

    #[inline]
    pub unsafe fn apply_9982(f: *mut EqualElement_BigIntNegate_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7fd5(f, args)
    }

    #[inline]
    pub unsafe fn apply_f635(
        f: *mut EqualElement_BranchIfFloat64Compare_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2791(f, args)
    }

    #[inline]
    pub unsafe fn apply_4859(
        f: *mut EqualElement_BranchIfFloat64IsHole_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6cd4(f, args)
    }

    #[inline]
    pub unsafe fn apply_7360(f: *mut EqualElement_9082, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_713e(f, args)
    }

    #[inline]
    pub unsafe fn apply_4bda(f: *mut EqualElement_d87d, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5b34(f, args)
    }

    #[inline]
    pub unsafe fn apply_bf8d(f: *mut EqualElement_f41a, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_bc46(f, args)
    }

    #[inline]
    pub unsafe fn apply_d671(f: *mut EqualElement_ad00, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0aa8(f, args)
    }

    #[inline]
    pub unsafe fn apply_fd62(
        f: *mut EqualElement_BranchIfInt32Compare_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0113(f, args)
    }

    #[inline]
    pub unsafe fn apply_116d(f: *mut EqualElement_78cc, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a56c(f, args)
    }

    #[inline]
    pub unsafe fn apply_4dcb(f: *mut EqualElement_ce5f, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c86e(f, args)
    }

    #[inline]
    pub unsafe fn apply_e92c(
        f: *mut EqualElement_BranchIfJSReceiver_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea16(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b9f(
        f: *mut EqualElement_BranchIfReferenceEqual_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5991(f, args)
    }

    #[inline]
    pub unsafe fn apply_a1e9(
        f: *mut EqualElement_BranchIfRootConstant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e19e(f, args)
    }

    #[inline]
    pub unsafe fn apply_270b(f: *mut EqualElement_BranchIfSmi_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4d4d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b23e(
        f: *mut EqualElement_BranchIfToBooleanTrue_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ff94(f, args)
    }

    #[inline]
    pub unsafe fn apply_f50a(
        f: *mut EqualElement_BranchIfTypedArrayBounds_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_38e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_2d54(
        f: *mut EqualElement_BranchIfUint32Compare_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7a3e(f, args)
    }

    #[inline]
    pub unsafe fn apply_ff57(
        f: *mut EqualElement_BranchIfUndefinedOrNull_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b97e(f, args)
    }

    #[inline]
    pub unsafe fn apply_4c1a(
        f: *mut EqualElement_BranchIfUndetectable_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1223(f, args)
    }

    #[inline]
    pub unsafe fn apply_ec38(
        f: *mut EqualElement_BuiltinStringFromCharCode_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0c5d(f, args)
    }

    #[inline]
    pub unsafe fn apply_df38(f: *mut EqualElement_5a27, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2590(f, args)
    }

    #[inline]
    pub unsafe fn apply_01be(f: *mut EqualElement_Call_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0d27(f, args)
    }

    #[inline]
    pub unsafe fn apply_198e(f: *mut EqualElement_CallBuiltin_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0fd1(f, args)
    }

    #[inline]
    pub unsafe fn apply_52e9(
        f: *mut EqualElement_CallForwardVarargs_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9b3e(f, args)
    }

    #[inline]
    pub unsafe fn apply_d068(
        f: *mut EqualElement_CallKnownApiFunction_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d620(f, args)
    }

    #[inline]
    pub unsafe fn apply_4034(
        f: *mut EqualElement_CallKnownBuiltin_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a83a(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bb7(
        f: *mut EqualElement_CallKnownJSFunction_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8e29(f, args)
    }

    #[inline]
    pub unsafe fn apply_c587(f: *mut EqualElement_CallRuntime_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6d1c(f, args)
    }

    #[inline]
    pub unsafe fn apply_b41e(f: *mut EqualElement_CallSelf_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_550b(f, args)
    }

    #[inline]
    pub unsafe fn apply_7503(
        f: *mut EqualElement_CallWithArrayLike_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_12e0(f, args)
    }

    #[inline]
    pub unsafe fn apply_b0a2(
        f: *mut EqualElement_CallWithSpread_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8df1(f, args)
    }

    #[inline]
    pub unsafe fn apply_2bc1(f: *mut EqualElement_4e33, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_aaf4(f, args)
    }

    #[inline]
    pub unsafe fn apply_eee4(
        f: *mut EqualElement_ChangeInt32ToFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5801(f, args)
    }

    #[inline]
    pub unsafe fn apply_855f(
        f: *mut EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_153c(f, args)
    }

    #[inline]
    pub unsafe fn apply_e164(
        f: *mut EqualElement_ChangeIntPtrToFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7f14(f, args)
    }

    #[inline]
    pub unsafe fn apply_bef0(
        f: *mut EqualElement_ChangeUint32ToFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d299(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae8f(f: *mut EqualElement_4e3c, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e4df(f, args)
    }

    #[inline]
    pub unsafe fn apply_0efb(f: *mut EqualElement_dc96, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2ab0(f, args)
    }

    #[inline]
    pub unsafe fn apply_4d6f(
        f: *mut EqualElement_CheckConstructResult_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5dcd(f, args)
    }

    #[inline]
    pub unsafe fn apply_6539(f: *mut EqualElement_4b9b, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2c95(f, args)
    }

    #[inline]
    pub unsafe fn apply_7e18(
        f: *mut EqualElement_CheckDetectableCallable_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e960(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ad4(
        f: *mut EqualElement_CheckDynamicValue_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_881b(f, args)
    }

    #[inline]
    pub unsafe fn apply_6cf9(
        f: *mut EqualElement_CheckFloat64IsSmi_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_687d(f, args)
    }

    #[inline]
    pub unsafe fn apply_73e6_EqualElement_CheckFloat64SameValue_ptr_Eq_ref(
        f: *mut EqualElement_CheckFloat64SameValue_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_790f(f, args)
    }

    #[inline]
    pub unsafe fn apply_6487(
        f: *mut EqualElement_CheckHeapObject_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4cd3(f, args)
    }

    #[inline]
    pub unsafe fn apply_c659(
        f: *mut EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_565c(f, args)
    }

    #[inline]
    pub unsafe fn apply_bcb9(f: *mut EqualElement_c788, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c2b6(f, args)
    }

    #[inline]
    pub unsafe fn apply_b367(
        f: *mut EqualElement_CheckHomomorphicMap_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_08c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_19ee(
        f: *mut EqualElement_CheckInstanceType_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3c8b(f, args)
    }

    #[inline]
    pub unsafe fn apply_3f5c(
        f: *mut EqualElement_CheckInt32Condition_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d0cc(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fec(
        f: *mut EqualElement_CheckInt32IsSmi_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4f0b(f, args)
    }

    #[inline]
    pub unsafe fn apply_474a(
        f: *mut EqualElement_CheckIntPtrIsSmi_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_db71(f, args)
    }

    #[inline]
    pub unsafe fn apply_6d45(
        f: *mut EqualElement_CheckJSDataViewBounds_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2594(f, args)
    }

    #[inline]
    pub unsafe fn apply_f435(f: *mut EqualElement_70b4, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4b99(f, args)
    }

    #[inline]
    pub unsafe fn apply_b353(
        f: *mut EqualElement_CheckMaglevType_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1bd0(f, args)
    }

    #[inline]
    pub unsafe fn apply_a348(f: *mut EqualElement_CheckMaps_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fc04(f, args)
    }

    #[inline]
    pub unsafe fn apply_c932(f: *mut EqualElement_2019, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5dec(f, args)
    }

    #[inline]
    pub unsafe fn apply_06e0(
        f: *mut EqualElement_CheckMapsWithMigration_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5e80(f, args)
    }

    #[inline]
    pub unsafe fn apply_5b55(f: *mut EqualElement_2435, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_28ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_aea9(f: *mut EqualElement_CheckNotHole_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2913(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c85(
        f: *mut EqualElement_CheckNotUndefined_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dab1(f, args)
    }

    #[inline]
    pub unsafe fn apply_cd2c(f: *mut EqualElement_CheckNumber_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fb06(f, args)
    }

    #[inline]
    pub unsafe fn apply_969b(f: *mut EqualElement_CheckSmi_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_34cf(f, args)
    }

    #[inline]
    pub unsafe fn apply_fc54(f: *mut EqualElement_CheckString_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_18aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb10(
        f: *mut EqualElement_CheckStringOrOddball_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_83e9(f, args)
    }

    #[inline]
    pub unsafe fn apply_1e3e(f: *mut EqualElement_8811, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f6a1(f, args)
    }

    #[inline]
    pub unsafe fn apply_5f16(f: *mut EqualElement_CheckSymbol_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_741b(f, args)
    }

    #[inline]
    pub unsafe fn apply_89d6(
        f: *mut EqualElement_CheckTypedArrayBounds_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5b9a(f, args)
    }

    #[inline]
    pub unsafe fn apply_19a4(
        f: *mut EqualElement_CheckTypedArrayValid_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0bec(f, args)
    }

    #[inline]
    pub unsafe fn apply_00e9(
        f: *mut EqualElement_CheckUint32IsSmi_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5a95(f, args)
    }

    #[inline]
    pub unsafe fn apply_64d8(f: *mut EqualElement_CheckValue_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3f2c(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcbf(
        f: *mut EqualElement_CheckValueEqualsInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_04bf(f, args)
    }

    #[inline]
    pub unsafe fn apply_95cf(
        f: *mut EqualElement_CheckValueEqualsString_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_838a(f, args)
    }

    #[inline]
    pub unsafe fn apply_27d0(
        f: *mut EqualElement_CheckedFloat64ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_958e(f, args)
    }

    #[inline]
    pub unsafe fn apply_0036(f: *mut EqualElement_622d, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5d71(f, args)
    }

    #[inline]
    pub unsafe fn apply_8ab4(
        f: *mut EqualElement_CheckedFloat64ToUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5d4a(f, args)
    }

    #[inline]
    pub unsafe fn apply_ddd4(f: *mut EqualElement_22a5, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fdfe(f, args)
    }

    #[inline]
    pub unsafe fn apply_d958(f: *mut EqualElement_2fa6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8771(f, args)
    }

    #[inline]
    pub unsafe fn apply_88ed(f: *mut EqualElement_0f82, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0814(f, args)
    }

    #[inline]
    pub unsafe fn apply_a682(f: *mut EqualElement_ac3c, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d3da(f, args)
    }

    #[inline]
    pub unsafe fn apply_736b(
        f: *mut EqualElement_CheckedInt32ToUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dd2c(f, args)
    }

    #[inline]
    pub unsafe fn apply_ff37(
        f: *mut EqualElement_CheckedIntPtrToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b667(f, args)
    }

    #[inline]
    pub unsafe fn apply_0d9c(
        f: *mut EqualElement_CheckedIntPtrToUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6952(f, args)
    }

    #[inline]
    pub unsafe fn apply_54e4(
        f: *mut EqualElement_CheckedInternalizedString_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_237c(f, args)
    }

    #[inline]
    pub unsafe fn apply_8db7(f: *mut EqualElement_22c8, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d501(f, args)
    }

    #[inline]
    pub unsafe fn apply_322c(f: *mut EqualElement_6eb7, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_efd2(f, args)
    }

    #[inline]
    pub unsafe fn apply_e39f(f: *mut EqualElement_b641, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e699(f, args)
    }

    #[inline]
    pub unsafe fn apply_e4b1(
        f: *mut EqualElement_CheckedNumberToFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d4e1(f, args)
    }

    #[inline]
    pub unsafe fn apply_2060(
        f: *mut EqualElement_CheckedNumberToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ef6(f, args)
    }

    #[inline]
    pub unsafe fn apply_e3ed(
        f: *mut EqualElement_CheckedObjectToIndex_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d54b(f, args)
    }

    #[inline]
    pub unsafe fn apply_9a47(
        f: *mut EqualElement_CheckedSmiDecrement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5795(f, args)
    }

    #[inline]
    pub unsafe fn apply_fcd1(
        f: *mut EqualElement_CheckedSmiIncrement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc5c(f, args)
    }

    #[inline]
    pub unsafe fn apply_16f3(
        f: *mut EqualElement_CheckedSmiSizedInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f77f(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fa8(
        f: *mut EqualElement_CheckedSmiTagFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fbc3(f, args)
    }

    #[inline]
    pub unsafe fn apply_8e92(
        f: *mut EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0560(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac53(
        f: *mut EqualElement_CheckedSmiTagInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_16c2(f, args)
    }

    #[inline]
    pub unsafe fn apply_d813(
        f: *mut EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c2f6(f, args)
    }

    #[inline]
    pub unsafe fn apply_3531(
        f: *mut EqualElement_CheckedSmiTagUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a464(f, args)
    }

    #[inline]
    pub unsafe fn apply_1960(
        f: *mut EqualElement_CheckedSmiUntag_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_94b9(f, args)
    }

    #[inline]
    pub unsafe fn apply_ea11(
        f: *mut EqualElement_CheckedUint32ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b9dc(f, args)
    }

    #[inline]
    pub unsafe fn apply_cbe3(
        f: *mut EqualElement_CheckpointedJump_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_397d(f, args)
    }

    #[inline]
    pub unsafe fn apply_201b(f: *mut EqualElement_ConsStringMap_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_b35b(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa99(
        f: *mut EqualElement_ConstantGapMove_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9b4c(f, args)
    }

    #[inline]
    pub unsafe fn apply_40e8(f: *mut EqualElement_Construct_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4e29(f, args)
    }

    #[inline]
    pub unsafe fn apply_0a6e(
        f: *mut EqualElement_ConstructForwardVarargs_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2e31(f, args)
    }

    #[inline]
    pub unsafe fn apply_11ad(
        f: *mut EqualElement_ConstructWithSpread_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea84(f, args)
    }

    #[inline]
    pub unsafe fn apply_c375(
        f: *mut EqualElement_ConvertHoleToUndefined_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8cc7(f, args)
    }

    #[inline]
    pub unsafe fn apply_6b2b(
        f: *mut EqualElement_ConvertReceiver_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d348(f, args)
    }

    #[inline]
    pub unsafe fn apply_4655(
        f: *mut EqualElement_CreateArrayLiteral_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b019(f, args)
    }

    #[inline]
    pub unsafe fn apply_4810(f: *mut EqualElement_CreateClosure_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4a12(f, args)
    }

    #[inline]
    pub unsafe fn apply_ee6b(
        f: *mut EqualElement_CreateFastArrayElements_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b512(f, args)
    }

    #[inline]
    pub unsafe fn apply_a256(
        f: *mut EqualElement_CreateFunctionContext_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_907c(f, args)
    }

    #[inline]
    pub unsafe fn apply_21a0(
        f: *mut EqualElement_CreateObjectLiteral_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a94e(f, args)
    }

    #[inline]
    pub unsafe fn apply_0415(
        f: *mut EqualElement_CreateRegExpLiteral_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b1aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_6e73(
        f: *mut EqualElement_CreateShallowArrayLiteral_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6852(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c05(f: *mut EqualElement_d29e, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9e19(f, args)
    }

    #[inline]
    pub unsafe fn apply_d468(f: *mut EqualElement_Dead_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0995(f, args)
    }

    #[inline]
    pub unsafe fn apply_e68a(f: *mut EqualElement_DeadValue_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9843(f, args)
    }

    #[inline]
    pub unsafe fn apply_c7fd(f: *mut EqualElement_DebugBreak_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_09bd(f, args)
    }

    #[inline]
    pub unsafe fn apply_b9cc(
        f: *mut EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dea8(f, args)
    }

    #[inline]
    pub unsafe fn apply_c647(
        f: *mut EqualElement_DefineNamedOwnGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6bc5(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa66(
        f: *mut EqualElement_DeleteProperty_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_717d(f, args)
    }

    #[inline]
    pub unsafe fn apply_e70b(f: *mut EqualElement_Deopt_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_657f(f, args)
    }

    #[inline]
    pub unsafe fn apply_918c(f: *mut EqualElement_e13a, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ff44(f, args)
    }

    #[inline]
    pub unsafe fn apply_97ae(f: *mut EqualElement_1edc, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b35(f, args)
    }

    #[inline]
    pub unsafe fn apply_5fcc(
        f: *mut EqualElement_FastCreateClosure_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_46c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_7ad9(f: *mut EqualElement_Float64Abs_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0894(f, args)
    }

    #[inline]
    pub unsafe fn apply_4dcb_EqualElement_Float64Add_ptr_Eq_ref(
        f: *mut EqualElement_Float64Add_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6b8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_73e6(
        f: *mut EqualElement_Float64Compare_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f997(f, args)
    }

    #[inline]
    pub unsafe fn apply_b806(
        f: *mut EqualElement_Float64Constant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f3bb(f, args)
    }

    #[inline]
    pub unsafe fn apply_8fc0(
        f: *mut EqualElement_Float64CountLeadingZeros_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_93d9(f, args)
    }

    #[inline]
    pub unsafe fn apply_5741(f: *mut EqualElement_Float64Divide_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5259(f, args)
    }

    #[inline]
    pub unsafe fn apply_170d(
        f: *mut EqualElement_Float64Exponentiate_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8b48(f, args)
    }

    #[inline]
    pub unsafe fn apply_7069(
        f: *mut EqualElement_Float64Ieee754Binary_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b579(f, args)
    }

    #[inline]
    pub unsafe fn apply_a6e1(
        f: *mut EqualElement_Float64Ieee754Unary_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_483e(f, args)
    }

    #[inline]
    pub unsafe fn apply_5aac(f: *mut EqualElement_Float64Max_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7c29(f, args)
    }

    #[inline]
    pub unsafe fn apply_7a2f(f: *mut EqualElement_Float64Min_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e20f(f, args)
    }

    #[inline]
    pub unsafe fn apply_013a(
        f: *mut EqualElement_Float64Modulus_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7cb0(f, args)
    }

    #[inline]
    pub unsafe fn apply_0076(
        f: *mut EqualElement_Float64Multiply_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_54d6(f, args)
    }

    #[inline]
    pub unsafe fn apply_53d7(f: *mut EqualElement_Float64Negate_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e4eb(f, args)
    }

    #[inline]
    pub unsafe fn apply_55d7(f: *mut EqualElement_Float64Round_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_875a(f, args)
    }

    #[inline]
    pub unsafe fn apply_5845(
        f: *mut EqualElement_Float64RoundToFloat32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_004f(f, args)
    }

    #[inline]
    pub unsafe fn apply_716f(
        f: *mut EqualElement_Float64SameValue_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f8fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_d895(
        f: *mut EqualElement_Float64SpeculateSafeAdd_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_81ba(f, args)
    }

    #[inline]
    pub unsafe fn apply_1858(f: *mut EqualElement_Float64Sqrt_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6515(f, args)
    }

    #[inline]
    pub unsafe fn apply_faf9(
        f: *mut EqualElement_Float64Subtract_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6202(f, args)
    }

    #[inline]
    pub unsafe fn apply_6090(
        f: *mut EqualElement_Float64ToBoolean_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5ee9(f, args)
    }

    #[inline]
    pub unsafe fn apply_980a(
        f: *mut EqualElement_Float64ToSilencedFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9728(f, args)
    }

    #[inline]
    pub unsafe fn apply_1141(
        f: *mut EqualElement_Float64ToString_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_70e9(f, args)
    }

    #[inline]
    pub unsafe fn apply_d45f(
        f: *mut EqualElement_Float64ToTagged_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_90dd(f, args)
    }

    #[inline]
    pub unsafe fn apply_324a(
        f: *mut EqualElement_Float64ToUint8Clamped_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dac1(f, args)
    }

    #[inline]
    pub unsafe fn apply_f02e(f: *mut EqualElement_ForInNext_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_053d(f, args)
    }

    #[inline]
    pub unsafe fn apply_6e80(f: *mut EqualElement_ForInPrepare_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_401b(f, args)
    }

    #[inline]
    pub unsafe fn apply_7030(
        f: *mut EqualElement_FulfillPromise_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e55d(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bb1(
        f: *mut EqualElement_FunctionEntryStackCheck_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_59e5(f, args)
    }

    #[inline]
    pub unsafe fn apply_59af(f: *mut EqualElement_GapMove_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_30b8(f, args)
    }

    #[inline]
    pub unsafe fn apply_9118(
        f: *mut EqualElement_GeneratorRestoreRegister_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_874f(f, args)
    }

    #[inline]
    pub unsafe fn apply_cdf0(
        f: *mut EqualElement_GeneratorStore_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cbd4(f, args)
    }

    #[inline]
    pub unsafe fn apply_ab59(f: *mut EqualElement_GenericAdd_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_80b6(f, args)
    }

    #[inline]
    pub unsafe fn apply_d3e1(
        f: *mut EqualElement_GenericBitwiseAnd_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1580(f, args)
    }

    #[inline]
    pub unsafe fn apply_43d7(
        f: *mut EqualElement_GenericBitwiseNot_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d988(f, args)
    }

    #[inline]
    pub unsafe fn apply_28cf(
        f: *mut EqualElement_GenericBitwiseOr_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_359c(f, args)
    }

    #[inline]
    pub unsafe fn apply_1bde(
        f: *mut EqualElement_GenericBitwiseXor_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ff88(f, args)
    }

    #[inline]
    pub unsafe fn apply_9586(
        f: *mut EqualElement_GenericDecrement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fd75(f, args)
    }

    #[inline]
    pub unsafe fn apply_7763(f: *mut EqualElement_GenericDivide_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a1f2(f, args)
    }

    #[inline]
    pub unsafe fn apply_2f20(f: *mut EqualElement_GenericEqual_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_b767(f, args)
    }

    #[inline]
    pub unsafe fn apply_b451(
        f: *mut EqualElement_GenericExponentiate_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2eec(f, args)
    }

    #[inline]
    pub unsafe fn apply_879a(
        f: *mut EqualElement_GenericGreaterThan_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_03d7(f, args)
    }

    #[inline]
    pub unsafe fn apply_bae3(
        f: *mut EqualElement_GenericGreaterThanOrEqual_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e1f9(f, args)
    }

    #[inline]
    pub unsafe fn apply_223d(
        f: *mut EqualElement_GenericIncrement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6ed5(f, args)
    }

    #[inline]
    pub unsafe fn apply_0070(
        f: *mut EqualElement_GenericLessThan_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_43c2(f, args)
    }

    #[inline]
    pub unsafe fn apply_f4ed(
        f: *mut EqualElement_GenericLessThanOrEqual_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ebca(f, args)
    }

    #[inline]
    pub unsafe fn apply_1028(
        f: *mut EqualElement_GenericModulus_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_6ab6(f, args)
    }

    #[inline]
    pub unsafe fn apply_7c76(
        f: *mut EqualElement_GenericMultiply_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5d04(f, args)
    }

    #[inline]
    pub unsafe fn apply_abf0(f: *mut EqualElement_GenericNegate_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8119(f, args)
    }

    #[inline]
    pub unsafe fn apply_70a3(
        f: *mut EqualElement_GenericShiftLeft_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_99ea(f, args)
    }

    #[inline]
    pub unsafe fn apply_d602(
        f: *mut EqualElement_GenericShiftRight_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_34c9(f, args)
    }

    #[inline]
    pub unsafe fn apply_71fe(
        f: *mut EqualElement_GenericShiftRightLogical_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fcbc(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae5d(
        f: *mut EqualElement_GenericStrictEqual_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1bdf(f, args)
    }

    #[inline]
    pub unsafe fn apply_df7f(
        f: *mut EqualElement_GenericSubtract_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3b5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_c36b(f: *mut EqualElement_a6a6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6603(f, args)
    }

    #[inline]
    pub unsafe fn apply_7fb8(f: *mut EqualElement_GetIterator_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3ed4(f, args)
    }

    #[inline]
    pub unsafe fn apply_33f5(
        f: *mut EqualElement_GetKeyedGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8a41(f, args)
    }

    #[inline]
    pub unsafe fn apply_c3e9(
        f: *mut EqualElement_GetSecondReturnedValue_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1c20(f, args)
    }

    #[inline]
    pub unsafe fn apply_ef42(
        f: *mut EqualElement_GetTemplateObject_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8042(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe7e(f: *mut EqualElement_9cc8, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4d82(f, args)
    }

    #[inline]
    pub unsafe fn apply_8150(
        f: *mut EqualElement_HasInPrototypeChain_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c5c(f, args)
    }

    #[inline]
    pub unsafe fn apply_95f5(f: *mut EqualElement_HeapConstant_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_834a(f, args)
    }

    #[inline]
    pub unsafe fn apply_77cc(
        f: *mut EqualElement_HoleyFloat64Constant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dfca(f, args)
    }

    #[inline]
    pub unsafe fn apply_cb32(f: *mut EqualElement_caad, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a910(f, args)
    }

    #[inline]
    pub unsafe fn apply_b82d(
        f: *mut EqualElement_HoleyFloat64ToTagged_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_71ac(f, args)
    }

    #[inline]
    pub unsafe fn apply_db22(f: *mut EqualElement_Identity_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_cffb(f, args)
    }

    #[inline]
    pub unsafe fn apply_ae1b(f: *mut EqualElement_InitialValue_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_b032(f, args)
    }

    #[inline]
    pub unsafe fn apply_4419(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9698(f, args)
    }

    #[inline]
    pub unsafe fn apply_9dfd(
        f: *mut EqualElement_Int32AbsWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b004(f, args)
    }

    #[inline]
    pub unsafe fn apply_b4a2(f: *mut EqualElement_Int32Add_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5c2e(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a65(
        f: *mut EqualElement_Int32AddWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3edc(f, args)
    }

    #[inline]
    pub unsafe fn apply_759e(
        f: *mut EqualElement_Int32BitwiseAnd_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3cd9(f, args)
    }

    #[inline]
    pub unsafe fn apply_3175(
        f: *mut EqualElement_Int32BitwiseNot_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d5da(f, args)
    }

    #[inline]
    pub unsafe fn apply_55aa(
        f: *mut EqualElement_Int32BitwiseOr_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_b1cf(f, args)
    }

    #[inline]
    pub unsafe fn apply_d282(
        f: *mut EqualElement_Int32BitwiseXor_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e570(f, args)
    }

    #[inline]
    pub unsafe fn apply_7c37(f: *mut EqualElement_Int32Compare_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4068(f, args)
    }

    #[inline]
    pub unsafe fn apply_9ba3(f: *mut EqualElement_Int32Constant_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_20a1(f, args)
    }

    #[inline]
    pub unsafe fn apply_5e66(
        f: *mut EqualElement_Int32CountLeadingZeros_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f99c(f, args)
    }

    #[inline]
    pub unsafe fn apply_3b70(
        f: *mut EqualElement_Int32Decrement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3993(f, args)
    }

    #[inline]
    pub unsafe fn apply_062c(f: *mut EqualElement_75e6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b77(f, args)
    }

    #[inline]
    pub unsafe fn apply_a95a(f: *mut EqualElement_Int32Divide_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_bb88(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb88(
        f: *mut EqualElement_Int32DivideWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c37(f, args)
    }

    #[inline]
    pub unsafe fn apply_183b(
        f: *mut EqualElement_Int32Increment_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_22ea(f, args)
    }

    #[inline]
    pub unsafe fn apply_fec5(f: *mut EqualElement_a0c4, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7320(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d71(
        f: *mut EqualElement_Int32ModulusWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4d1e(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d95(f: *mut EqualElement_Int32Multiply_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0d3f(f, args)
    }

    #[inline]
    pub unsafe fn apply_3fba(f: *mut EqualElement_0b6c, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2000(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ea3(
        f: *mut EqualElement_Int32MultiplyWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1352(f, args)
    }

    #[inline]
    pub unsafe fn apply_9f01(
        f: *mut EqualElement_Int32NegateWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_1458(f, args)
    }

    #[inline]
    pub unsafe fn apply_ddcb(
        f: *mut EqualElement_Int32ShiftLeft_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_269d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b075(
        f: *mut EqualElement_Int32ShiftRight_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2731_EqualElement_Int32ShiftRight_ptr_Eq_ref(f, args)
    }

    #[inline]
    pub unsafe fn apply_acfe(
        f: *mut EqualElement_Int32ShiftRightLogical_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8c86(f, args)
    }

    #[inline]
    pub unsafe fn apply_e241(f: *mut EqualElement_Int32Subtract_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7c20(f, args)
    }

    #[inline]
    pub unsafe fn apply_a947(
        f: *mut EqualElement_Int32SubtractWithOverflow_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_62a8(f, args)
    }

    #[inline]
    pub unsafe fn apply_12c6(
        f: *mut EqualElement_Int32ToBoolean_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c040(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa35(f: *mut EqualElement_Int32ToNumber_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_29e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_a933(f: *mut EqualElement_Int32ToString_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ff22(f, args)
    }

    #[inline]
    pub unsafe fn apply_255c(
        f: *mut EqualElement_Int32ToUint8Clamped_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4be5(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb27(
        f: *mut EqualElement_IntPtrConstant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9435(f, args)
    }

    #[inline]
    pub unsafe fn apply_05fe(
        f: *mut EqualElement_IntPtrToBoolean_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f1d0(f, args)
    }

    #[inline]
    pub unsafe fn apply_fbab(
        f: *mut EqualElement_IntPtrToNumber_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ea8d(f, args)
    }

    #[inline]
    pub unsafe fn apply_78bb(f: *mut EqualElement_Jump_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1793(f, args)
    }

    #[inline]
    pub unsafe fn apply_2f19(f: *mut EqualElement_JumpLoop_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2b59(f, args)
    }

    #[inline]
    pub unsafe fn apply_2c66(
        f: *mut EqualElement_LoadContextSlot_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cd98(f, args)
    }

    #[inline]
    pub unsafe fn apply_6c09(
        f: *mut EqualElement_LoadContextSlotNoCells_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5055(f, args)
    }

    #[inline]
    pub unsafe fn apply_d0ae(
        f: *mut EqualElement_LoadDataViewByteLength_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fba1(f, args)
    }

    #[inline]
    pub unsafe fn apply_c4b5(
        f: *mut EqualElement_LoadDataViewDataPointer_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_05fe(f, args)
    }

    #[inline]
    pub unsafe fn apply_536d(
        f: *mut EqualElement_LoadDictionaryField_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_fa35(f, args)
    }

    #[inline]
    pub unsafe fn apply_f5ab(f: *mut EqualElement_2e17, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_988b(f, args)
    }

    #[inline]
    pub unsafe fn apply_964e(
        f: *mut EqualElement_LoadDoubleDataViewElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_27df(f, args)
    }

    #[inline]
    pub unsafe fn apply_b52a(f: *mut EqualElement_83ce, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3469(f, args)
    }

    #[inline]
    pub unsafe fn apply_8622(
        f: *mut EqualElement_LoadEnumCacheLength_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2d1e(f, args)
    }

    #[inline]
    pub unsafe fn apply_6a07(
        f: *mut EqualElement_LoadFixedArrayElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9277(f, args)
    }

    #[inline]
    pub unsafe fn apply_038d(f: *mut EqualElement_246a, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4611(f, args)
    }

    #[inline]
    pub unsafe fn apply_62dd(f: *mut EqualElement_LoadFloat64_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0bfe(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb71(f: *mut EqualElement_LoadGlobal_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_14f5(f, args)
    }

    #[inline]
    pub unsafe fn apply_30b5(f: *mut EqualElement_9ae6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7ac9(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e62(f: *mut EqualElement_LoadInt32_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6c0a(f, args)
    }

    #[inline]
    pub unsafe fn apply_4c9f(
        f: *mut EqualElement_LoadInt32DataViewElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8d70(f, args)
    }

    #[inline]
    pub unsafe fn apply_30f3(
        f: *mut EqualElement_LoadNamedFromSuperGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c9a4(f, args)
    }

    #[inline]
    pub unsafe fn apply_4428(
        f: *mut EqualElement_LoadNamedGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7fb0(f, args)
    }

    #[inline]
    pub unsafe fn apply_d61d(f: *mut EqualElement_378c, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7114(f, args)
    }

    #[inline]
    pub unsafe fn apply_022d(f: *mut EqualElement_3ed3, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d4f1(f, args)
    }

    #[inline]
    pub unsafe fn apply_8d29(
        f: *mut container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9465(f, args)
    }

    #[inline]
    pub unsafe fn apply_2379(f: *mut EqualElement_5428, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8e31(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e85(
        f: *mut EqualElement_LoadTypedArrayLength_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc7f(f, args)
    }

    #[inline]
    pub unsafe fn apply_62ff(
        f: *mut EqualElement_LoadUint32DataViewElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c707(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e08(f: *mut EqualElement_f5be, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f530(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b63(f: *mut EqualElement_46c1, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2921(f, args)
    }

    #[inline]
    pub unsafe fn apply_6cfc(f: *mut EqualElement_LogicalNot_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_635c(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ef9(
        f: *mut EqualElement_MajorGCForCompilerTesting_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8815(f, args)
    }

    #[inline]
    pub unsafe fn apply_30b9(
        f: *mut EqualElement_MapPrototypeGet_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_83ec(f, args)
    }

    #[inline]
    pub unsafe fn apply_6aba(
        f: *mut EqualElement_MapPrototypeGetInt32Key_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7ac0(f, args)
    }

    #[inline]
    pub unsafe fn apply_3205(
        f: *mut EqualElement_MaybeGrowFastElements_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_48ca(f, args)
    }

    #[inline]
    pub unsafe fn apply_3d90(
        f: *mut EqualElement_MigrateMapIfNeeded_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_5e34(f, args)
    }

    #[inline]
    pub unsafe fn apply_ed8d(f: *mut EqualElement_NewConsString_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_968d(f, args)
    }

    #[inline]
    pub unsafe fn apply_6253(
        f: *mut EqualElement_NumberToString_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_004d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b185(
        f: *mut EqualElement_ObjectField_equal_to_ObjectField,
        args: *mut pair<ObjectField, Key>,
    ) -> bool {
        DecomposePair_4946(f, args)
    }

    #[inline]
    pub unsafe fn apply_b8f3(f: *mut EqualElement_ObjectIsArray_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3d35(f, args)
    }

    #[inline]
    pub unsafe fn apply_61f7(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_94f16,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f0ec(f, args)
    }

    #[inline]
    pub unsafe fn apply_e7c9(
        f: *mut EqualElement_ProcessWasmArgument_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_02aa(f, args)
    }

    #[inline]
    pub unsafe fn apply_42bc(f: *mut EqualElement_036b, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_b532(f, args)
    }

    #[inline]
    pub unsafe fn apply_4f7f(f: *mut EqualElement_8bc1, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1c5d(f, args)
    }

    #[inline]
    pub unsafe fn apply_a87a(f: *mut EqualElement_RegisterInput_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8feb(f, args)
    }

    #[inline]
    pub unsafe fn apply_8f1b(f: *mut EqualElement_RestLength_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2f38(f, args)
    }

    #[inline]
    pub unsafe fn apply_9878(f: *mut EqualElement_Retain_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_eb56(f, args)
    }

    #[inline]
    pub unsafe fn apply_47f0(f: *mut EqualElement_Return_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2ccf(f, args)
    }

    #[inline]
    pub unsafe fn apply_cf8c(f: *mut EqualElement_ReturnedValue_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fd97(f, args)
    }

    #[inline]
    pub unsafe fn apply_86d8(f: *mut EqualElement_RootConstant_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a32f(f, args)
    }

    #[inline]
    pub unsafe fn apply_9c1e(f: *mut EqualElement_7a71, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2731(f, args)
    }

    #[inline]
    pub unsafe fn apply_5878(
        f: *mut EqualElement_SetKeyedGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4880(f, args)
    }

    #[inline]
    pub unsafe fn apply_3fe2(
        f: *mut EqualElement_SetNamedGeneric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_94c5(f, args)
    }

    #[inline]
    pub unsafe fn apply_859a(
        f: *mut EqualElement_SetPendingMessage_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7acc(f, args)
    }

    #[inline]
    pub unsafe fn apply_a444(
        f: *mut EqualElement_SetPrototypeHas_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_9e0d(f, args)
    }

    #[inline]
    pub unsafe fn apply_2138(f: *mut EqualElement_SmiConstant_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_27e7(f, args)
    }

    #[inline]
    pub unsafe fn apply_b909(f: *mut EqualElement_SmiToString_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_add5(f, args)
    }

    #[inline]
    pub unsafe fn apply_95e3(f: *mut EqualElement_579a, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f227(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa9b(f: *mut EqualElement_148a, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ea8f(f, args)
    }

    #[inline]
    pub unsafe fn apply_340e(f: *mut EqualElement_02a9, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_09e6(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb73(f: *mut EqualElement_6316, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9a87(f, args)
    }

    #[inline]
    pub unsafe fn apply_3af6(f: *mut EqualElement_90c3, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9b80(f, args)
    }

    #[inline]
    pub unsafe fn apply_eb70(f: *mut EqualElement_b282, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d1ac(f, args)
    }

    #[inline]
    pub unsafe fn apply_9e30(f: *mut EqualElement_05e9, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4f7b(f, args)
    }

    #[inline]
    pub unsafe fn apply_79d3(
        f: *mut EqualElement_StoreFixedDoubleArrayHole_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2829(f, args)
    }

    #[inline]
    pub unsafe fn apply_4a73(f: *mut EqualElement_14aa, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_16fb(f, args)
    }

    #[inline]
    pub unsafe fn apply_85bf(f: *mut EqualElement_StoreFloat64_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_cb02(f, args)
    }

    #[inline]
    pub unsafe fn apply_29be(
        f: *mut EqualElement_StoreFloat64ContextCell_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a04d(f, args)
    }

    #[inline]
    pub unsafe fn apply_0e5b(f: *mut EqualElement_StoreGlobal_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c4e8(f, args)
    }

    #[inline]
    pub unsafe fn apply_fb5f(f: *mut EqualElement_886e, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_2d54(f, args)
    }

    #[inline]
    pub unsafe fn apply_51ec(f: *mut EqualElement_StoreInt32_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d9c3(f, args)
    }

    #[inline]
    pub unsafe fn apply_b690(
        f: *mut EqualElement_StoreInt32ContextCell_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3a14(f, args)
    }

    #[inline]
    pub unsafe fn apply_29e7(
        f: *mut EqualElement_StoreInt32DataViewElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_da21(f, args)
    }

    #[inline]
    pub unsafe fn apply_0d17(f: *mut EqualElement_dc20, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4736(f, args)
    }

    #[inline]
    pub unsafe fn apply_6a23(
        f: *mut EqualElement_StoreIntTypedArrayElement_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc99(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c1e(f: *mut EqualElement_StoreMap_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_48c0(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac3b(
        f: *mut EqualElement_StoreSmiContextCell_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_0a1f(f, args)
    }

    #[inline]
    pub unsafe fn apply_7dd4(f: *mut EqualElement_4dfc, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a787(f, args)
    }

    #[inline]
    pub unsafe fn apply_5dfd(f: *mut EqualElement_3645, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_95f6(f, args)
    }

    #[inline]
    pub unsafe fn apply_350f(f: *mut EqualElement_a345, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7933(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7b8(f: *mut EqualElement_StringAt_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_3199(f, args)
    }

    #[inline]
    pub unsafe fn apply_863f(f: *mut EqualElement_StringConcat_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_db7a(f, args)
    }

    #[inline]
    pub unsafe fn apply_a331(f: *mut EqualElement_StringEqual_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ec5e(f, args)
    }

    #[inline]
    pub unsafe fn apply_65bb(f: *mut EqualElement_StringIndexOf_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_e7dc(f, args)
    }

    #[inline]
    pub unsafe fn apply_808f(f: *mut EqualElement_StringLength_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8d80(f, args)
    }

    #[inline]
    pub unsafe fn apply_53da(
        f: *mut EqualElement_StringLocaleCompareIntl_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d939(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7cf(f: *mut EqualElement_StringSlice_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_6c57(f, args)
    }

    #[inline]
    pub unsafe fn apply_b0f6(
        f: *mut EqualElement_StringSubstring_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_f815(f, args)
    }

    #[inline]
    pub unsafe fn apply_3398(f: *mut EqualElement_Switch_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_aa50(f, args)
    }

    #[inline]
    pub unsafe fn apply_b6b8(
        f: *mut EqualElement_TaggedCountLeadingZeros_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_46b9(f, args)
    }

    #[inline]
    pub unsafe fn apply_5641(f: *mut EqualElement_TaggedEqual_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5600(f, args)
    }

    #[inline]
    pub unsafe fn apply_1dc2(
        f: *mut EqualElement_TaggedIndexConstant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e76c(f, args)
    }

    #[inline]
    pub unsafe fn apply_be7a(
        f: *mut EqualElement_TaggedNotEqual_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_dd3a(f, args)
    }

    #[inline]
    pub unsafe fn apply_1f64(
        f: *mut EqualElement_TestInstanceOf_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_98fd(f, args)
    }

    #[inline]
    pub unsafe fn apply_0ada(f: *mut EqualElement_TestTypeOf_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d9b0(f, args)
    }

    #[inline]
    pub unsafe fn apply_a879(
        f: *mut EqualElement_TestUndetectable_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_bbbb(f, args)
    }

    #[inline]
    pub unsafe fn apply_78a0(f: *mut EqualElement_Throw_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_5c26(f, args)
    }

    #[inline]
    pub unsafe fn apply_112c(
        f: *mut EqualElement_ThrowIfNotCallable_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e474(f, args)
    }

    #[inline]
    pub unsafe fn apply_9018(f: *mut EqualElement_407e, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_ef10(f, args)
    }

    #[inline]
    pub unsafe fn apply_5f8f(f: *mut EqualElement_bb39, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_efb6(f, args)
    }

    #[inline]
    pub unsafe fn apply_0701(f: *mut EqualElement_976c, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_4d49(f, args)
    }

    #[inline]
    pub unsafe fn apply_579e(f: *mut EqualElement_77b5, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1689(f, args)
    }

    #[inline]
    pub unsafe fn apply_48b1(f: *mut EqualElement_ToBoolean_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_a641(f, args)
    }

    #[inline]
    pub unsafe fn apply_f44a(
        f: *mut EqualElement_ToBooleanLogicalNot_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ecdb(f, args)
    }

    #[inline]
    pub unsafe fn apply_4383(f: *mut EqualElement_ToName_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9534(f, args)
    }

    #[inline]
    pub unsafe fn apply_94db(
        f: *mut EqualElement_ToNumberOrNumeric_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c147(f, args)
    }

    #[inline]
    pub unsafe fn apply_893f(f: *mut EqualElement_ToObject_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_1669(f, args)
    }

    #[inline]
    pub unsafe fn apply_fe08(f: *mut EqualElement_ToString_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_f547(f, args)
    }

    #[inline]
    pub unsafe fn apply_e7b8(f: *mut EqualElement_4786, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_8139(f, args)
    }

    #[inline]
    pub unsafe fn apply_93dc(
        f: *mut EqualElement_TransitionElementsKind_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_a6fd(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b1d(f: *mut EqualElement_baf7, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7295(f, args)
    }

    #[inline]
    pub unsafe fn apply_ad98(f: *mut EqualElement_Trap_ptr_Eq, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_19d5(f, args)
    }

    #[inline]
    pub unsafe fn apply_8501(f: *mut EqualElement_cbc5, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_fc58(f, args)
    }

    #[inline]
    pub unsafe fn apply_9946(f: *mut EqualElement_8829, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7f84(f, args)
    }

    #[inline]
    pub unsafe fn apply_9a7e(f: *mut EqualElement_e5e1, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_53b0(f, args)
    }

    #[inline]
    pub unsafe fn apply_ac22(
        f: *mut EqualElement_TruncateFloat64ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_774b(f, args)
    }

    #[inline]
    pub unsafe fn apply_5bcd(f: *mut EqualElement_c711, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_7a29(f, args)
    }

    #[inline]
    pub unsafe fn apply_d003(f: *mut EqualElement_99f6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_d92d(f, args)
    }

    #[inline]
    pub unsafe fn apply_df3c(
        f: *mut EqualElement_TruncateUint32ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_3ad2(f, args)
    }

    #[inline]
    pub unsafe fn apply_949c(f: *mut EqualElement_ad71, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_af05(f, args)
    }

    #[inline]
    pub unsafe fn apply_0b3f(f: *mut EqualElement_c4bc, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_0ec4(f, args)
    }

    #[inline]
    pub unsafe fn apply_2dec(
        f: *mut EqualElement_TrustedConstant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_d027(f, args)
    }

    #[inline]
    pub unsafe fn apply_9108(
        f: *mut EqualElement_TurbofanStaticAssert_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_67ce(f, args)
    }

    #[inline]
    pub unsafe fn apply_3976(
        f: *mut EqualElement_Uint32Constant_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4252(f, args)
    }

    #[inline]
    pub unsafe fn apply_d166(
        f: *mut EqualElement_Uint32ToNumber_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8d87(f, args)
    }

    #[inline]
    pub unsafe fn apply_2a9c(
        f: *mut EqualElement_Uint32ToUint8Clamped_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8e10(f, args)
    }

    #[inline]
    pub unsafe fn apply_f5c4(f: *mut EqualElement_bd11, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_9d76(f, args)
    }

    #[inline]
    pub unsafe fn apply_9ded(
        f: *mut EqualElement_UnsafeFloat64ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_343d(f, args)
    }

    #[inline]
    pub unsafe fn apply_b7b6(f: *mut EqualElement_30f6, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_c64d(f, args)
    }

    #[inline]
    pub unsafe fn apply_382c(
        f: *mut EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_8fe0(f, args)
    }

    #[inline]
    pub unsafe fn apply_4b15(
        f: *mut EqualElement_UnsafeInt32ToUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_ffbc(f, args)
    }

    #[inline]
    pub unsafe fn apply_92f0(f: *mut EqualElement_7d3b, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_26b8(f, args)
    }

    #[inline]
    pub unsafe fn apply_a041(f: *mut EqualElement_f956, args: *mut pair_NodeBase_ptr_Snapshot) -> bool {
        DecomposePair_23c9(f, args)
    }

    #[inline]
    pub unsafe fn apply_75b2(
        f: *mut EqualElement_UnsafeNumberToFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7c05(f, args)
    }

    #[inline]
    pub unsafe fn apply_0a30(
        f: *mut EqualElement_UnsafeSmiTagFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2085(f, args)
    }

    #[inline]
    pub unsafe fn apply_56fb(
        f: *mut EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_c935(f, args)
    }

    #[inline]
    pub unsafe fn apply_5361(
        f: *mut EqualElement_UnsafeSmiTagInt32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_2ef0(f, args)
    }

    #[inline]
    pub unsafe fn apply_74c3(
        f: *mut EqualElement_UnsafeSmiTagIntPtr_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e0f0(f, args)
    }

    #[inline]
    pub unsafe fn apply_d57f(
        f: *mut EqualElement_UnsafeSmiTagUint32_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_cc2d(f, args)
    }

    #[inline]
    pub unsafe fn apply_442a(
        f: *mut EqualElement_UnsafeSmiUntag_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_4ef2(f, args)
    }

    #[inline]
    pub unsafe fn apply_af6f(
        f: *mut EqualElement_UnwrapStringWrapper_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_61e8(f, args)
    }

    #[inline]
    pub unsafe fn apply_29ae(
        f: *mut EqualElement_UpdateJSArrayLength_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_e83c(f, args)
    }

    #[inline]
    pub unsafe fn apply_cd12(
        f: *mut EqualElement_WeakMapPrototypeGet_ptr_Eq,
        args: *mut pair_NodeBase_ptr_Snapshot,
    ) -> bool {
        DecomposePair_7ed5(f, args)
    }

    #[inline]
    pub unsafe fn apply_f013(f: *mut HashElement_Hash_pair_OpIndex_i32_1_0, args: *mut pair_1028) -> usize {
        DecomposePair_f100(f, args)
    }

    #[inline]
    pub unsafe fn apply_de85(
        f: *mut HashElement_Hash_WasmCodePointer_1_0,
        args: *mut pair<WasmCodePointer, u32>,
    ) -> usize {
        DecomposePair_5577(f, args)
    }

    #[inline]
    pub unsafe fn apply_928d(f: *mut HashElement_Hash_BlockIndex_1_0, args: *mut pair_const_BlockIndex_035c) -> usize {
        DecomposePair_1448(f, args)
    }

    #[inline]
    pub unsafe fn apply_df5a(
        f: *mut HashElement_Hash_MemoryAddress_1_0,
        args: *mut pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    ) -> usize {
        DecomposePair_02d1(f, args)
    }

    #[inline]
    pub unsafe fn apply_852b(f: *mut HashElement_Hash_V_String__1_0, args: *mut pair_const_V_String__c781) -> usize {
        DecomposePair_90e2(f, args)
    }

    #[inline]
    pub unsafe fn apply_b6ca(f: *mut HashElement_Hash_ObjectField_1_0, args: *mut pair<ObjectField, Key>) -> usize {
        DecomposePair_3747(f, args)
    }

    #[inline]
    pub unsafe fn apply_d92d(
        f: *mut HashElement_hash_BasePage_ptr_0_8,
        args: *mut pair<*mut BasePage, isize>,
    ) -> usize {
        DecomposePair_8718(f, args)
    }

    #[inline]
    pub unsafe fn apply_d47e(
        f: HashElement_hash_MutablePage_ptr_0_8,
        args: *mut pair<*mut MutablePage, unique_ptr_TypedSlots>,
    ) -> usize {
        DecomposePair_e19a(f, args)
    }

    #[inline]
    pub unsafe fn apply_1c40(
        f: HashElement_Hasher_0_8,
        args: *mut pair<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) -> usize {
        DecomposePair_b1bc(f, args)
    }

    #[inline]
    pub unsafe fn apply_42f6(
        f: *mut raw_hash_set_3842_EmplaceDecomposable,
        args: *mut *const HeapObjectHeader,
        args_3: *mut TraceDescriptor,
    ) -> pair<raw_hash_set_3842_iterator, bool> {
        DecomposePair_f6b9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_bc06(
        f: *mut raw_hash_set_cc36_EmplaceDecomposable,
        args: *mut *const HeapObjectHeader,
        args_3: *mut CppGraphBuilderImpl_WrapperInfo,
    ) -> pair<raw_hash_set_cc36_iterator, bool> {
        DecomposePair_3711(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ba7f(
        f: *mut raw_hash_set_6822_EmplaceDecomposable,
        args: *mut *const AstRawString,
        args_3: *mut i32,
    ) -> pair<raw_hash_set_6822_iterator, bool> {
        DecomposePair_d412(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ad83(
        f: *mut raw_hash_set_026a_EmplaceDecomposable,
        args: *mut pair<*const Instruction, SourcePosition>,
    ) -> pair<raw_hash_set_026a_iterator, bool> {
        DecomposePair_3b2a(f, args)
    }

    #[inline]
    pub unsafe fn apply_68e8(
        f: *mut raw_hash_set_8a71_EmplaceDecomposable,
        args: *mut *const NodeBase,
        args_3: *mut MaglevGraphLabeller_NodeInfo,
    ) -> pair<raw_hash_set_8a71_iterator, bool> {
        DecomposePair_106b(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_5b93(
        f: *mut raw_hash_set_1302_EmplaceDecomposable,
        args: *const *mut BasePage,
        args_3: *mut isize,
    ) -> pair<raw_hash_set_1302_iterator, bool> {
        DecomposePair_18d9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ba05(
        f: *mut raw_hash_set_78a6_EmplaceDecomposable,
        args: *mut pair_const_i32_9ae8,
    ) -> pair<raw_hash_set_78a6_iterator, bool> {
        DecomposePair_ae7d(f, args)
    }

    #[inline]
    pub unsafe fn apply_bbe9(
        f: *mut raw_hash_set_3816_EmplaceDecomposable,
        args: *mut i32,
        args_3: *mut *mut HeapEntry,
    ) -> pair<raw_hash_set_3816_iterator, bool> {
        DecomposePair_fa4e(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_c8b6(
        f: *mut raw_hash_set_8904_EmplaceDecomposable,
        args: *mut pair<OpIndex, i32>,
        args_3: *mut SnapshotTableKey_0019,
    ) -> pair<raw_hash_set_8904_iterator, bool> {
        DecomposePair_5bb1(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_pair_u32_u32(
        f: *mut raw_hash_set_c8d2_EmplaceDecomposable,
        args: *mut pair<u32, u32>,
    ) -> pair<raw_hash_set_c8d2_iterator, bool> {
        DecomposePair_EmplaceDecomposable_pair_u32_u32(f, args)
    }

    #[inline]
    pub unsafe fn apply_aa5a(
        f: *mut raw_hash_set_84ce_EmplaceDecomposable,
        args: *mut u32,
        args_3: *mut *mut HeapEntry,
    ) -> pair<raw_hash_set_84ce_iterator, bool> {
        DecomposePair_a4dd(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u32_Snapshot(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy_u32_Snapshot>,
        args: *mut u32,
        args_3: *mut SnapshotTable_Snapshot<*mut ValueNode>,
    ) -> __Cr_pair_iterator_bool_9debe {
        DecomposePair_EmplaceDecomposable_u32_Snapshot(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_EmplaceDecomposable_u32_Zone_ptr(
        f: *mut raw_hash_set_1ad9_EmplaceDecomposable,
        args: *mut u32,
        args_3: *mut *mut Zone,
    ) -> pair<raw_hash_set_1ad9_iterator, bool> {
        DecomposePair_EmplaceDecomposable_u32_Zone_ptr(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_880b(
        f: *mut container_internal_raw_hash_set_EmplaceDecomposable_fa565<FlatHashMapPolicy_usize_Handle_HeapNumber>,
        args: *mut pair_const_usize_Handle_HeapNumber,
    ) -> __Cr_pair_iterator_bool_030b1 {
        DecomposePair_f069(f, args)
    }

    #[inline]
    pub unsafe fn apply_b3af(
        f: *mut raw_hash_set_6dd8_EmplaceDecomposable,
        args: *const *mut Isolate,
        args_3: *mut vector_PooledVirtualMemory,
    ) -> pair<raw_hash_set_6dd8_iterator, bool> {
        DecomposePair_1756(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_86b1(
        f: *mut raw_hash_set_1bc9_EmplaceDecomposable,
        args: *const *mut Isolate,
        args_3: *mut vector_PooledPage,
    ) -> pair<raw_hash_set_1bc9_iterator, bool> {
        DecomposePair_74eb(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_da26(
        f: *mut raw_hash_set_2e8c_EmplaceDecomposable,
        args: *const *mut MutablePage,
        args_3: *mut unique_ptr_TypedSlots,
    ) -> pair<raw_hash_set_2e8c_iterator, bool> {
        DecomposePair_3f9c(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_4bc6(
        f: *mut raw_hash_set_acbb_EmplaceDecomposable,
        args: *mut WasmCodePointer,
        args_3: *mut u32,
    ) -> pair<raw_hash_set_acbb_iterator, bool> {
        DecomposePair_0c73(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_fe33(
        f: *mut raw_hash_set_8d60_EmplaceDecomposable,
        args: *mut *mut Block,
        args_3: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) -> pair<raw_hash_set_8d60_iterator, bool> {
        DecomposePair_abf9(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_6b12(
        f: *mut raw_hash_set_795e_EmplaceDecomposable,
        args: *mut pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>,
    ) -> pair<raw_hash_set_795e_iterator, bool> {
        DecomposePair_20a4(f, args)
    }

    #[inline]
    pub unsafe fn apply_8ef6(
        f: *mut raw_hash_set_5e65_EmplaceDecomposable,
        args: *mut pair<OpIndex, BaseData>,
    ) -> pair<raw_hash_set_5e65_iterator, bool> {
        DecomposePair_77af(f, args)
    }

    #[inline]
    pub unsafe fn apply_b61c(
        f: *mut raw_hash_set_8f82_EmplaceDecomposable,
        args: *mut pair<OpIndex, BlockIndex>,
    ) -> pair<raw_hash_set_8f82_iterator, bool> {
        DecomposePair_6fd6(f, args)
    }

    #[inline]
    pub unsafe fn apply_590b(
        f: *mut raw_hash_set_f65d_EmplaceDecomposable,
        args: *mut pair_const_OpIndex_22af,
    ) -> pair<raw_hash_set_f65d_iterator, bool> {
        DecomposePair_4120(f, args)
    }

    #[inline]
    pub unsafe fn apply_19f7(
        f: *mut raw_hash_set_6103_EmplaceDecomposable,
        args: *mut pair_const_OpIndex_0ba2,
    ) -> pair<raw_hash_set_6103_iterator, bool> {
        DecomposePair_84be(f, args)
    }

    #[inline]
    pub unsafe fn apply_2c49(
        f: *mut raw_hash_set_66dd_EmplaceDecomposable,
        args: *mut pair_const_OpIndex_54da,
    ) -> pair<raw_hash_set_66dd_iterator, bool> {
        DecomposePair_7ece(f, args)
    }

    #[inline]
    pub unsafe fn apply_bb19(
        f: *mut raw_hash_set_4d9d_EmplaceDecomposable,
        args: *mut pair_const_V_String__c781,
    ) -> pair<raw_hash_set_4d9d_iterator, bool> {
        DecomposePair_792f(f, args)
    }

    #[inline]
    pub unsafe fn apply_2dcb(
        f: *mut raw_hash_set_687d_EmplaceDecomposable,
        args: *mut *mut DeoptFrame,
        args_3: *mut pair<crate::src::interpreter::bytecode_register::Register, i32>,
    ) -> pair<raw_hash_set_687d_iterator, bool> {
        DecomposePair_ad32(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_6b70(
        f: *mut raw_hash_set_872d_EmplaceDecomposable,
        args: *mut pair<*mut InlinedAllocation, i32>,
    ) -> pair<raw_hash_set_872d_iterator, bool> {
        DecomposePair_9699(f, args)
    }

    #[inline]
    pub unsafe fn apply_bac7(
        f: *mut raw_hash_set_fabf_EmplaceDecomposable,
        args: *mut pair<ObjectField, Key>,
    ) -> pair<raw_hash_set_fabf_iterator, bool> {
        DecomposePair_3b56(f, args)
    }

    #[inline]
    pub unsafe fn apply_9b23(
        f: *mut raw_hash_set_f401_EmplaceDecomposable,
        args: *mut *mut ValueNode,
        args_3: *mut isize,
    ) -> pair<raw_hash_set_f401_iterator, bool> {
        DecomposePair_83c6(f, args, args_3)
    }

    #[inline]
    pub unsafe fn apply_ad71(
        f: *mut raw_hash_set_b329_EmplaceDecomposable,
        args: *mut *mut ValueNode,
        args_3: *mut *mut BasicBlock,
    ) -> pair<raw_hash_set_b329_iterator, bool> {
        DecomposePair_773c(f, args, args_3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatHashMapPolicy<K, V> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(K, V)>,
}

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicy_FastTypeIdType_fn =
    FlatHashMapPolicy<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>;

pub type FlatHashMapPolicy_i32_2a0c =
    FlatHashMapPolicy<i32, DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>>;

pub type container_internal_FlatHashMapPolicy_i32_GapMoveTargets_54b7d =
    FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<Register>>;

pub type container_internal_FlatHashMapPolicy_i32_GapMoveTargets_4b4c4 =
    FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<XMMRegister>>;

pub type FlatHashMapPolicy_pair_OpIndex_i32_b5c0 = FlatHashMapPolicy<pair<OpIndex, i32>, SnapshotTableKey_0019>;

pub type FlatHashMapPolicy_string_pair_fn_fn =
    FlatHashMapPolicy<basic_string<i8>, pair<Option<unsafe fn()>, Option<unsafe fn()>>>;

pub type FlatHashMapPolicy_string_string = FlatHashMapPolicy<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type FlatHashMapPolicy_string_unique_ptr_MoveOnlyAny = FlatHashMapPolicy<basic_string<i8>, unique_ptr_MoveOnlyAny>;

pub type FlatHashMapPolicy_string_HeapEntry_ptr = FlatHashMapPolicy<basic_string<i8>, *mut HeapEntry>;

#[cfg(feature = "redline")]
pub type FlatHashMapPolicy_string_view_Binding_ptr =
    FlatHashMapPolicy<basic_string_view<i8, char_traits_i8>, *mut Binding>;

pub type FlatHashMapPolicy_u32_Snapshot = FlatHashMapPolicy<u32, SnapshotTable_Snapshot<*mut ValueNode>>;

pub type FlatHashMapPolicy_usize_Handle_HeapNumber = FlatHashMapPolicy<usize, Handle<HeapNumber>>;

pub type FlatHashMapPolicy_BlockIndex_6995 =
    FlatHashMapPolicy<BlockIndex, __Cr_optional_695cf<ZoneVector_pair_Variable_OpIndex, __optional_move_base_4c2e>>;

pub type FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex = FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>;

pub type FlatHashMapPolicy_OpIndex_259d = FlatHashMapPolicy<OpIndex, SnapshotTableKey<bool, NoKeyData>>;

pub type FlatHashMapPolicy_OpIndex_2593 = FlatHashMapPolicy<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>;

pub type FlatHashMapPolicy_OpIndex_6535 = FlatHashMapPolicy<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>;

pub type FlatHashMapPolicy_V_String__6c52 = FlatHashMapPolicy<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
>;

pub type FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot =
    FlatHashMapPolicy<*mut BasicBlock, SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>>;

pub type FlatHashMapPolicy_DeoptFrame_ptr_pair_Register_i32 =
    FlatHashMapPolicy<*mut DeoptFrame, pair<crate::src::interpreter::bytecode_register::Register, i32>>;

pub type FlatHashMapPolicy_NodeBase_ptr_Snapshot =
    FlatHashMapPolicy<*mut NodeBase, SnapshotTable_Snapshot<*mut ValueNode, ObjectField>>;

pub type FlatHashMapPolicy_Phi_ptr_04f0 = FlatHashMapPolicy<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>;

impl<K: Copy, V: Copy> FlatHashMapPolicy<K, V> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_691_e3ea7(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *const K,
        args_4: *mut V,
    ) {
        map_slot_policy::<K, V>::container_internal_construct_T_T_T_T_477_8a217(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_691_130b7(
        alloc_: *mut allocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut V,
    ) {
        map_slot_policy::<K, V>::container_internal_construct_T_T_T_T_477_9f6d7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_691_421d3(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        slot: *mut map_slot_type<K, V>,
        args: *mut K,
        args_4: *mut V,
    ) {
        map_slot_policy::<K, V>::container_internal_construct_T_T_T_T_477_4bd75(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_702_db2dd(
        alloc_: *mut allocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::container_internal_transfer_T_T_T_521_ee30b(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_702_b0f6b<T: Copy, const N: bool>(
        alloc_: *mut ZoneAllocator<T>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::container_internal_transfer_T_T_T_521_903bd::<T, N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_702_f46ef<const N: bool>(
        alloc_: *mut ZoneAllocator<pair<K, V>>,
        new_slot: *mut map_slot_type<K, V>,
        old_slot: *mut map_slot_type<K, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<K, V>::container_internal_transfer_T_T_T_521_45a01::<N>(alloc_, new_slot, old_slot)
    }

    #[inline]
    pub unsafe fn element(slot: *mut map_slot_type<K, V>) -> *mut pair<K, V> { &raw mut (*slot).value }
}

impl<T: Copy, V: Copy> FlatHashMapPolicy<*const T, V> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_T_T_691_9998f(
        alloc_: *mut allocator<pair<*const T, V>>,
        slot: *mut map_slot_type<*const T, V>,
        args: *mut *const T,
        args_4: *mut V,
    ) {
        map_slot_policy::<*const T, V>::container_internal_construct_T_T_T_T_477_531bd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_702_4fc83(
        alloc_: *mut allocator<pair<*const T, V>>,
        new_slot: *mut map_slot_type<*const T, V>,
        old_slot: *mut map_slot_type<*const T, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*const T, V>::container_internal_transfer_T_T_T_521_9b6db(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<*const AllocateOp, *const AllocateOp> {
    #[inline]
    pub unsafe fn construct_1643(
        alloc_: *mut ZoneAllocator_6e76,
        slot: *mut map_slot_type<*const AllocateOp, *const AllocateOp>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *const AllocateOp>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*const AllocateOp, *const AllocateOp>::construct_1152(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy<*const AllocateOp, u32> {
    #[inline]
    pub unsafe fn construct_1ee0(
        alloc_: *mut ZoneAllocator_pair_const_AllocateOp_ptr_u32,
        slot: *mut map_slot_type<*const AllocateOp, u32>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *const AllocateOp>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*const AllocateOp, u32>::construct_3735(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo> {
    #[inline]
    pub unsafe fn construct_22ed(
        alloc_: *mut allocator_pair_const_NodeBase_ptr_NodeInfo,
        slot: *mut map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const *const NodeBase>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*const NodeBase, MaglevGraphLabeller_NodeInfo>::construct_229a(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl<K: Copy, T: Copy> FlatHashMapPolicy<K, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_145a5(
        alloc_: *mut allocator<pair<K, __Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut map_slot_type<K, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const K>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<K, __Cr_vector_a38e9<T, allocator<T>>>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_3599f(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_i32_2a0c {
    #[inline]
    pub unsafe fn construct_7ad8(
        alloc_: *mut ZoneAllocator<pair_const_i32_9ae8>,
        slot: *mut map_slot_type_i32_ec83,
        args: *mut i32,
        args_4: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) {
        map_slot_policy_i32_1556::construct_0f99(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_79c4(
        alloc_: *mut ZoneAllocator<pair_const_i32_9ae8>,
        new_slot: *mut map_slot_type_i32_ec83,
        old_slot: *mut map_slot_type_i32_ec83,
    ) -> integral_constant<bool> {
        map_slot_policy_i32_1556::transfer_fdf1(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy> FlatHashMapPolicy<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    #[inline]
    pub unsafe fn construct_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const i32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::construct_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, slot, args, args_4, args_5);
    }

    /// Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::destroy_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_allocator_pair_const_i32_GapMoveTargets_ptr(
        alloc_: *mut allocator<pair<i32, ParallelMoveResolver_GapMoveTargets<T>>>,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, ParallelMoveResolver_GapMoveTargets<T>>::transfer_allocator_pair_const_i32_GapMoveTargets_ptr(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    #[inline]
    pub unsafe fn construct_f69f(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const i32>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::construct_d67d(
            alloc_, slot, args, args_4, args_5,
        );
    }

    #[inline]
    pub unsafe fn destroy_2a37(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::destroy_6ed0(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_97c8(
        alloc_: *mut allocator_pair_const_i32_GapMoveTargets,
        new_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
        old_slot: *mut map_slot_type<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    ) -> integral_constant<bool> {
        map_slot_policy::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::transfer_3a43(
            alloc_, new_slot, old_slot,
        )
    }
}

impl FlatHashMapPolicy_string_HeapEntry_ptr {
    #[inline]
    pub unsafe fn construct_a91d(
        alloc_: *mut allocator<pair_const_string_HeapEntry_ptr>,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
        args: *const *const i8,
        args_4: *mut *mut HeapEntry,
    ) {
        map_slot_policy_string_HeapEntry_ptr::construct_1a49(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn destroy_3ea2(
        alloc_: *mut allocator<pair_const_string_HeapEntry_ptr>,
        slot: *mut map_slot_type_string_HeapEntry_ptr,
    ) -> integral_constant<bool> {
        map_slot_policy_string_HeapEntry_ptr::container_internal_destroy_T_T_511_669ed(alloc_, slot)
    }
}

impl FlatHashMapPolicy<u32, RegallocBlockInfo_RegallocLoopInfo> {
    #[inline]
    pub unsafe fn construct_b25b(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        args: *mut u32,
        args_4: *mut *mut Zone,
    ) {
        map_slot_policy::<u32, RegallocBlockInfo_RegallocLoopInfo>::construct_89db(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_f263(
        alloc_: *mut allocator_pair_const_u32_RegallocLoopInfo,
        new_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
        old_slot: *mut map_slot_type<u32, RegallocBlockInfo_RegallocLoopInfo>,
    ) -> integral_constant<bool> {
        map_slot_policy::<u32, RegallocBlockInfo_RegallocLoopInfo>::transfer_95be(alloc_, new_slot, old_slot)
    }
}

impl<T: Copy> FlatHashMapPolicy<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>> {
    #[inline]
    pub unsafe fn construct_Isolate_ptr_ref(
        alloc_: *mut allocator<pair<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>>,
        slot: *mut map_slot_type<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>,
        args: *const *mut Isolate,
        args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
    ) {
        map_slot_policy::<*mut Isolate, __Cr_vector_a38e9<T, allocator<T>>>::construct_Isolate_ptr_ref(
            alloc_, slot, args, args_4,
        );
    }
}

impl FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots> {
    #[inline]
    pub unsafe fn construct_cf91(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        args: *const *mut MutablePage,
        args_4: *mut unique_ptr_TypedSlots,
    ) {
        map_slot_policy::<*mut MutablePage, unique_ptr_TypedSlots>::construct_c4e5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn destroy_27f7(
        alloc_: *mut allocator_bcf2,
        slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut MutablePage, unique_ptr_TypedSlots>::destroy_29e8(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_506f(
        alloc_: *mut allocator_bcf2,
        new_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        old_slot: *mut map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut MutablePage, unique_ptr_TypedSlots>::transfer_35b8(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1> {
    #[inline]
    pub unsafe fn construct_c747(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const Tagged_HeapObject>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_d1fff::<{ base_kInlineSize_d423a }>(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn destroy_20ff(
        alloc_: *mut allocator_5983,
        slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) -> integral_constant<bool> {
        map_slot_policy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::container_internal_destroy_T_T_511_e8fbb(
            alloc_, slot,
        )
    }

    #[inline]
    pub unsafe fn transfer_53b0(
        alloc_: *mut allocator_5983,
        new_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
        old_slot: *mut map_slot_type<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>,
    ) -> integral_constant<bool> {
        map_slot_policy::<Tagged_HeapObject, SmallVector_Tagged_HeapObject_1>::container_internal_transfer_T_T_T_521_df107::<{ base_kInlineSize_d423a }>(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    #[inline]
    pub unsafe fn construct_4fd6(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        args: *mut *mut Block,
        args_4: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) {
        map_slot_policy::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::construct_04b2(
            alloc_, slot, args, args_4,
        );
    }

    #[inline]
    pub unsafe fn transfer_723f(
        alloc_: *mut ZoneAllocator_pair_const_Block_ptr_BlockPhis,
        new_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
        old_slot: *mut map_slot_type<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::transfer_96be(
            alloc_, new_slot, old_slot,
        )
    }
}

impl FlatHashMapPolicy_BlockIndex_6995 {
    #[inline]
    pub unsafe fn construct_cdc9(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        slot: *mut map_slot_type_BlockIndex_f6c8,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut BlockIndex>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy_BlockIndex_36d4::construct_8475(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn destroy_bf9c(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> integral_constant<bool> {
        map_slot_policy_BlockIndex_36d4::destroy_4476(alloc_, slot)
    }

    #[inline]
    pub unsafe fn transfer_4f4a(
        alloc_: *mut ZoneAllocator<pair_const_BlockIndex_035c>,
        new_slot: *mut map_slot_type_BlockIndex_f6c8,
        old_slot: *mut map_slot_type_BlockIndex_f6c8,
    ) -> integral_constant<bool> {
        map_slot_policy_BlockIndex_36d4::transfer_399b(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex {
    #[inline]
    pub unsafe fn construct_9d75(
        alloc_: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        args: *const OpIndex,
        args_4: *mut *mut Zone,
    ) {
        map_slot_policy_OpIndex_ZoneVector_OpIndex::construct_653e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_0097(
        alloc_: *mut ZoneAllocator<pair_const_OpIndex_ZoneVector_OpIndex>,
        new_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
        old_slot: *mut map_slot_type_OpIndex_ZoneVector_OpIndex,
    ) -> integral_constant<bool> {
        map_slot_policy_OpIndex_ZoneVector_OpIndex::transfer_9f46(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<OpIndex, BaseData> {
    #[inline]
    pub unsafe fn construct_92f5(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        slot: *mut map_slot_type<OpIndex, BaseData>,
        args: *mut OpIndex,
        args_4: *mut BaseData,
    ) {
        map_slot_policy::<OpIndex, BaseData>::construct_be95(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn transfer_64bb(
        alloc_: *mut internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
        new_slot: *mut map_slot_type<OpIndex, BaseData>,
        old_slot: *mut map_slot_type<OpIndex, BaseData>,
    ) -> integral_constant<bool> {
        map_slot_policy::<OpIndex, BaseData>::transfer_23a0(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<OpIndex, BlockIndex> {
    #[inline]
    pub unsafe fn construct_19e3_ZoneAllocator_pair_const_OpIndex_BlockIndex_ptr(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type<OpIndex, BlockIndex>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const OpIndex>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<OpIndex, BlockIndex>::construct_e9ee(alloc_, slot, args, args_4, args_5);
    }

    #[inline]
    pub unsafe fn construct_a960(
        alloc_: *mut ZoneAllocator_pair_const_OpIndex_BlockIndex,
        slot: *mut map_slot_type<OpIndex, BlockIndex>,
        args: *const OpIndex,
        args_4: *mut BlockIndex,
    ) {
        map_slot_policy::<OpIndex, BlockIndex>::construct_d8ca(alloc_, slot, args, args_4);
    }
}

impl<K: Copy, T: Copy> FlatHashMapPolicy<K, *mut T> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_c8cfd(
        alloc_: *mut ZoneAllocator<pair<K, *mut T>>,
        slot: *mut map_slot_type<K, *mut T>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*const K>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<K, *mut T>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_ec109(
            alloc_, slot, args, args_4, args_5,
        );
    }
}

impl FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key> {
    #[inline]
    pub unsafe fn construct_0b6b(
        alloc_: *mut ZoneAllocator_7189,
        slot: *mut map_slot_type<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>,
        args: *mut *mut BasicBlock,
        args_4: *mut *mut rt::c_void,
    ) {
        map_slot_policy::<*mut BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>::construct_b269(
            alloc_, slot, args, args_4,
        );
    }
}

impl FlatHashMapPolicy_BasicBlock_ptr_MaybeSnapshot {
    #[inline]
    pub unsafe fn construct_c577(
        alloc_: *mut ZoneAllocator<pair_BasicBlock_ptr_MaybeSnapshot>,
        slot: *mut map_slot_type_BasicBlock_ptr_MaybeSnapshot,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut BasicBlock>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy_BasicBlock_ptr_MaybeSnapshot::construct_5dd5(alloc_, slot, args, args_4, args_5);
    }
}

impl<T: Copy, U: Copy> FlatHashMapPolicy<*mut T, *mut U> {
    #[inline]
    pub unsafe fn container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_691_05745(
        alloc_: *mut ZoneAllocator<pair<*mut T, *mut U>>,
        slot: *mut map_slot_type<*mut T, *mut U>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut T>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*mut T, *mut U>::container_internal_construct_T_T_piecewise_construct_t_ref_T_tuple_ref_477_4f127(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus> {
    #[inline]
    pub unsafe fn construct_5819(
        alloc_: *mut ZoneAllocator_1b93,
        slot: *mut map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut InlinedAllocation>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*mut InlinedAllocation, CandidateStatus>::construct_cdfc(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn construct_5c21(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Abort,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f6d1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b472(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocateElementsArray,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e975(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b7c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AllocationBlock,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5660(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4f13(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4e7a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1664(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ArgumentsLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c789(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_800c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_560c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3c39(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertPeeled,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7cfd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5f43(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a77b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84b8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssertRangeInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3c5e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1682(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5a2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_25f0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut AssumeType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e77a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5528(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntBinaryOperation,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f34d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8f60(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntCompare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dc2b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8f8c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BigIntNegate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3ec5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0a26(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3acc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0793(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1685(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fbac(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64IsUndefinedOrHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7f14(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7b70(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfFloat64ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_577b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_01d8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfHoleyFloat64ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9098(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_beb1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32BitwiseAndNonZero,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c36d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2788(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_878e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e436(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfInt32ToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6c6e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d846(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfIntPtrToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5e3b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c103(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfJSReceiver,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1d60(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2955(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfReferenceEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_97e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a65(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfRootConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a31f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_68fe(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3af8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea43(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfToBooleanTrue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_488e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23af(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfTypedArrayBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_502c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c1c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUint32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_daf6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bda5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndefinedOrNull,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a97(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_eaf9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BranchIfUndetectable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fe7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_679d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringFromCharCode,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_928f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d277(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_140b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b089(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Call,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5af8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f258(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallBuiltin,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_398f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b9c0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallForwardVarargs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_576a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c91(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownApiFunction,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0971(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_88de(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownBuiltin,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cb12(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7105(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallKnownJSFunction,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_15ab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0b87(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallRuntime,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_534a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a760(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallSelf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_348c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1198(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithArrayLike,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_705c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7f8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CallWithSpread,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0bf1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f8a5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeFloat64ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3e27(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9d33(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e470(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3d66(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeInt32ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_176e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e3f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeIntPtrToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0b2d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf08(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_413d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b6c9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ChangeUint32ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8e8e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c6a7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckCacheIndicesNotCleared,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c817(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_29e5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckConstructResult,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1284(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7d8d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDerivedConstructResult,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3712(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb44(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDetectableCallable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0d30(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1977(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckDynamicValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e27a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1a52(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_999f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bde3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckFloat64SameValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1384(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b0df(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHeapObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c354(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9a23(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_21b7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a2a1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHoleyFloat64NotHoleOrUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b034(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3907(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckHomomorphicMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8e65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3923(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInstanceType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4e99(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9530(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32Condition,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b401(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5739(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckInt32IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0f16(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c102(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckIntPtrIsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3b95(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a922(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSDataViewBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8b73(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e038(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckJSReceiverOrNullOrUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_308e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4dac(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaglevType,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b4d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b2f7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMaps,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_80de(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d43b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithAlreadyLoadedMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_54fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9db5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigration,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0bea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d664(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckMapsWithMigrationAndDeopt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_722c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e35(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_58d2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0a41(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNotUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b7b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a1f9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_316c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4244(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9022(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3931(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_72e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a19(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrOddball,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_125e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7455(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckStringOrStringWrapper,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5217(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b780(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckSymbol,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0700(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9c8f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayBounds,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_41fd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3eab(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckTypedArrayValid,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1ef6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a37(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckUint32IsSmi,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b8ef(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e05(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8f63(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1713(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2c31(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e9b3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckValueEqualsString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9264(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fc54(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5358(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a430(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b58c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b41e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedFloat64ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8d90(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d076(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4997(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bd0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfc4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6684(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c636(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedHoleyFloat64ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d262(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1151(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInt32ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1488(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b710(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_297d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d8d0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedIntPtrToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dcf1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_874f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedInternalizedString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d005(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d2a2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7ebf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_028a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5dd2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e96(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberOrOddballToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2acf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dd93(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_852f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1384(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedNumberToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c795(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bdd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedObjectToIndex,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f08(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9592(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiDecrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8273(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b69(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiIncrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7409(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74ae(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiSizedInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3542(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c322(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_eb65(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aba3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0a25(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_74df(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e86e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5c4e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagIntPtr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4ecd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_440b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiTagUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b43c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea6a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedSmiUntag,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2d0b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fd77(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckedUint32ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_be33(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2b98(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CheckpointedJump,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2162(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1647(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConsStringMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2479(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_311d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstantGapMove,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4a2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4599(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Construct,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_47c4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4c22(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructForwardVarargs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6d73(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a1a2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConstructWithSpread,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1db3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cf91_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ptr(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertHoleToUndefined,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b78a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bad7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ConvertReceiver,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bc55(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1b1a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateArrayLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dc0d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_319b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateClosure,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_151c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19af(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFastArrayElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_54c1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bbc7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateFunctionContext,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fea7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5490(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateObjectLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_595e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_408a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateRegExpLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fe37(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_10b1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowArrayLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ab6b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_20ed(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut CreateShallowObjectLiteral,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cbc4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bac5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Dead,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0b47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c26c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeadValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a791(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_547f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DebugBreak,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_889f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c4f1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineKeyedOwnGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0f26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a823(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DefineNamedOwnGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_863c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c345(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut DeleteProperty,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a733(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f002(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Deopt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_01ed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_55b6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut EnsureWritableFastElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5c0e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e9c4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ExtendPropertiesBackingStore,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_19f7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aec7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FastCreateClosure,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_aa8f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84d5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Abs,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cd92(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8d32(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Add,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e5b9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f19(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_977b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3911(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6cbc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2c1e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64CountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b6a9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_288d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Divide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a9e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac07(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Exponentiate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7d45(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_952c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Binary,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_893a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23ef(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Ieee754Unary,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f2c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0e1b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Max,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8569(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cd9c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Min,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8b72(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47fc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Modulus,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a2f0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f00a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Multiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fdbb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3af9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Negate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a783(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cc4d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Round,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0cfc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a00(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64RoundToFloat32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3bed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1853(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SameValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7e0d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c3f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64SpeculateSafeAdd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_84ac(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c476(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Sqrt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a273(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_65f3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64Subtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b806(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f56(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9555(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c108(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToSilencedFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0e10(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1302(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7de3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_14db(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToTagged,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d032(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a300(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Float64ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5847(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b125(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInNext,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3343(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5b17(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ForInPrepare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4ea8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfa5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FulfillPromise,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e13d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a29e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut FunctionEntryStackCheck,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_190a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c135(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GapMove,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c05a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_83b0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorRestoreRegister,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_faf2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4d7c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GeneratorStore,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_88ad(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6df1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericAdd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_50d8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e755(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseAnd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fd1f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_340b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e776(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_717d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseOr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3837(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0030(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericBitwiseXor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7d58(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a88(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDecrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cde3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dcc5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericDivide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8f72(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cad0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_873e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e992(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericExponentiate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b574(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_30fd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThan,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e48c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4db6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericGreaterThanOrEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5c2f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b857(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericIncrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_20e2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a39(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThan,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_34fa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_036a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericLessThanOrEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b80d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a08(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericModulus,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f120(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d86(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericMultiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4436(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b90a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericNegate,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5f86(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac3b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftLeft,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9cc9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1450(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRight,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_67aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_04da(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericShiftRightLogical,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1065(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d12(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericStrictEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c7fc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2eaa(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GenericSubtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7580(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f967(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetContinuationPreservedEmbedderData,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a7e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4025(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetIterator,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2081(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2b4c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetKeyedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3159(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0076(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetSecondReturnedValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fdf7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3bf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut GetTemplateObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3b84(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_178d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HandleNoHeapWritesInterrupt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_76e1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f44c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HasInPrototypeChain,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7dda(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5898(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HeapConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9230(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3f25(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c708(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e3bf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64IsUndefinedOrHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ca0a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ec7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut HoleyFloat64ToTagged,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b57e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cb2f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Identity,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_62e0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6c8a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut InitialValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2422(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0307(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AbsWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_50f3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94e6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Add,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a3e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9e8c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32AddWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_db55(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0371(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseAnd,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f6eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_138f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_65c2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5fb2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseOr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_02b3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5dd8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32BitwiseXor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_df00(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_771d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Compare,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_931c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a687(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2566(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ed2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32CountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_abbd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1460(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Decrement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_673f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cef7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DecrementWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_79d2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ead7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Divide,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_77aa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1165(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32DivideWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_85c9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_313c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Increment,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c290(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ea49(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32IncrementWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2091(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c211(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ModulusWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4c29(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d905(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Multiply,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0310(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bacf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyOverflownBits,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7961(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_525f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32MultiplyWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9b48(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_532f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32NegateWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c7dc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_be92(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftLeft,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a8a7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_82e5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRight,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1c2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c1d5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ShiftRightLogical,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_41f5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3cc4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32Subtract,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7039(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2a82(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32SubtractWithOverflow,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ca77(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_54af(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e46d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1fe9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8925(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ebd0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d2fe(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d9c4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Int32ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_424f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_70e3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ba42(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0bd6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f301(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ecb8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut IntPtrToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4753(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3245(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Jump,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b143(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9a5d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut JumpLoop,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_610a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_21e8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_42ca(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_928e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadContextSlotNoCells,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4553(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0df8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewByteLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a9ea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_381d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDataViewDataPointer,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7f30(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6c25(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDictionaryField,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9739(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6162(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bb8c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0292(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleDataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a4db(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f255(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadDoubleTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b13b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f705(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadEnumCacheLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3836(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3857(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1b1e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_767c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_be6c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a163(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3f44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8b9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadGlobal,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0714(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b343(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadHoleyFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1110(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_021a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fc44(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f08c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadInt32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c2d1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6b60(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedFromSuperGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_563b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3a3e(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadNamedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2dbf(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bbc6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5b2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c024(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadSignedIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c5b0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8510(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedField,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6c0c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d86a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTaggedFieldByFieldIndex,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c87a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_353c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadTypedArrayLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b39d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_433f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUint32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6a59(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_31bb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2dc2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0898(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LoadUnsignedIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0931(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a19a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut LogicalNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_007e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4ae6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MajorGCForCompilerTesting,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f352(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5131(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGet,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_52d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1d01(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MapPrototypeGetInt32Key,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7ddc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e88c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MaybeGrowFastElements,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6ffb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_84e1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut MigrateMapIfNeeded,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_613e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7a8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NewConsString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5764(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8603(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut NumberToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_566c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_54b6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ObjectIsArray,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f3fa(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bb3f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ProcessWasmArgument,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b023(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e6d9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForLoop,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3917(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7a62(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReduceInterruptBudgetForReturn,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e018(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4253(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RegisterInput,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_bbd1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_47f1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RestLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cac7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0fd3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Retain,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_549a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fbb8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Return,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ef3d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c62b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ReturnedValue,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4a7d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_bfa7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut RootConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8ca1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a6f9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetContinuationPreservedEmbedderData,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_53e3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1673(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetKeyedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_16cc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3b9f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetNamedGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4045(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8229(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPendingMessage,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b9e2(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b67a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SetPrototypeHas,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5002(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98ba(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_798e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_66eb(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut SmiToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c98b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8443(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreContextSlotWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6e69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4fa3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e129(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_163c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleDataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7edb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aa25(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreDoubleTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5d7f(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b748(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementNoWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6eed(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_90d0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedArrayElementWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5e91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_23b9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a8d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7708(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedDoubleArrayHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a613(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9e58(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFixedHoleyDoubleArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_23d6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_cc2a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0665(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fadd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreFloat64ContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c48c(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c4ed(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreGlobal,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d43b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_98f9(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInArrayLiteralGeneric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d269(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a9cf(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a474(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f625(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32ContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ea66(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b3e8(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreInt32DataViewElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a612(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4614(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntConstantTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5a2a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2e8f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreIntTypedArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7764(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5c25(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e941(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9b02(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreSmiContextCell,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7975(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f846(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldNoWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f811(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8054(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTaggedFieldWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d0ea(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_15c0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StoreTrustedPointerFieldWithWriteBarrier,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3873(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_26d6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringAt,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_29eb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d539(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringConcat,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ef26(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_aff3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3c10(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ed7d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringIndexOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1783(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a126(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_d2bc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8dd4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringLocaleCompareIntl,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ff69(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a530(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSlice,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8aa1(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4099(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut StringSubstring,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9ac6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3c83(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Switch,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_60a9(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_3e9f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedCountLeadingZeros,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6f50(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9743(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3dca(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5294(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedIndexConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_7326(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_4727(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TaggedNotEqual,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5080(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a849(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestInstanceOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1023(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_02cc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestTypeOf,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_a235(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0205(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TestUndetectable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_78c3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_9de6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Throw,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5af4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7dc6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotCallable,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fea0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e797(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowIfNotSuperConstructor,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f604(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc89(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowReferenceErrorIfTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_fabc(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_5726(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2ab8(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b621(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ThrowSuperNotCalledIfTdzHole,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0ef0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2944(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBoolean,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_39a3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6a9a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToBooleanLogicalNot,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ae47(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a222(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToName,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1c93(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6d6d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToNumberOrNumeric,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_315b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_422c(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_abbb(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8be6(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut ToString,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_644a(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f36d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionAndStoreArrayElement,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b712(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f4a(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKind,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c1da(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7955(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TransitionElementsKindOrCheckMap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_685b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c7d(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Trap,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_9665(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_93d7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberAsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1f57(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_8c0b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateCheckedNumberOrOddballToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_86d4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e8d7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64AsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_52a3(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ee42(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_884d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ab47(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64AsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_00a5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_7bc5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_0264(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_60c4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUint32ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_268e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_0820(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberAsSafeIntToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_33b5(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_b769(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TruncateUnsafeNumberOrOddballToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_15d0(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_ac02(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TrustedConstant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f281(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_1ecc(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut TurbofanStaticAssert,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_21e6(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c7a1(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32Constant,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_742d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_a2cd(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToNumber,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_5658(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_dc94(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut Uint32ToUint8Clamped,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_334e(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_03aa(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_4f04(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d5c5(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_1ea7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_da36(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_8638(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6822(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeHoleyFloat64ToInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_cb27(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6f59(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeInt32ToUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_df1d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_94d7(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_884b(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_19e3(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberOrOddballToHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_3a21(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_d069(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeNumberToFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_c5ec(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_71ac(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f2f4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_fda4(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagHoleyFloat64,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_f591(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_608b(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagInt32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_71e4(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_f232(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagIntPtr,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_6393(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_c3e0(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiTagUint32,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_2ff7(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_722f(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnsafeSmiUntag,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_dd91(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_2870(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UnwrapStringWrapper,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_b02d(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_45ac(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut UpdateJSArrayLength,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_03ab(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_e6a2(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut VirtualObject,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_ccbd(alloc_, slot, args, args_4);
    }

    #[inline]
    pub unsafe fn construct_6037(
        alloc_: *mut ZoneAllocator<pair_NodeBase_ptr_Snapshot>,
        slot: *mut map_slot_type_NodeBase_ptr_Snapshot,
        args: *mut *mut WeakMapPrototypeGet,
        args_4: *mut SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    ) {
        map_slot_policy_NodeBase_ptr_Snapshot::construct_e50f(alloc_, slot, args, args_4);
    }
}

impl FlatHashMapPolicy_Phi_ptr_04f0 {
    #[inline]
    pub unsafe fn construct_3caf(
        alloc_: *mut ZoneAllocator<pair_Phi_ptr_13cd>,
        slot: *mut map_slot_type_Phi_ptr_2336,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut Phi>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy_Phi_ptr_1dad::construct_ca5a(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy<*mut ValueNode, *mut ValueNode> {
    #[inline]
    pub unsafe fn construct_4e8c(
        alloc_: *mut ZoneAllocator_3672,
        slot: *mut map_slot_type<*mut ValueNode, *mut ValueNode>,
        args: *const piecewise_construct_t,
        args_4: *mut __Cr_tuple_39ed7<*mut *mut Phi>,
        args_5: *mut __Cr_tuple_ae173,
    ) {
        map_slot_policy::<*mut ValueNode, *mut ValueNode>::construct_4252(alloc_, slot, args, args_4, args_5);
    }
}

impl FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn destroy_2bd9(
        alloc_: *mut allocator_1d69,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Isolate, vector_PooledVirtualMemory>::destroy_map_slot_type_Isolate_ptr_e1d7_ptr::<
            pair<*mut Isolate, vector_PooledVirtualMemory>,
        >(alloc_, slot)
    }
}

impl FlatHashMapPolicy<*mut Isolate, vector_PooledPage> {
    #[inline]
    pub unsafe fn destroy_4796(
        alloc_: *mut allocator_4abe,
        slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Isolate, vector_PooledPage>::destroy_map_slot_type_Isolate_ptr_vector_PooledPage_ptr::<
            pair<*mut Isolate, vector_PooledPage>,
        >(alloc_, slot)
    }
}

impl<V: Copy> FlatHashMapPolicy<basic_string<i8>, V> {
    #[inline]
    pub unsafe fn container_internal_transfer_T_T_T_702_b7ab5(
        alloc_: *mut allocator<pair<basic_string<i8>, V>>,
        new_slot: *mut map_slot_type<basic_string<i8>, V>,
        old_slot: *mut map_slot_type<basic_string<i8>, V>,
    ) -> integral_constant<bool> {
        map_slot_policy::<basic_string<i8>, V>::container_internal_transfer_T_T_T_521_9ed0d(alloc_, new_slot, old_slot)
    }
}

impl FlatHashMapPolicy<*mut Isolate, vector_PooledVirtualMemory> {
    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_e1d7_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledVirtualMemory>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Isolate, vector_PooledVirtualMemory>::transfer_map_slot_type_Isolate_ptr_e1d7_ptr::<T>(
            alloc_, new_slot, old_slot,
        )
    }
}

impl FlatHashMapPolicy<*mut Isolate, vector_PooledPage> {
    #[inline]
    pub unsafe fn transfer_map_slot_type_Isolate_ptr_vector_PooledPage_ptr<T: Copy>(
        alloc_: *mut allocator<T>,
        new_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
        old_slot: *mut map_slot_type<*mut Isolate, vector_PooledPage>,
    ) -> integral_constant<bool> {
        map_slot_policy::<*mut Isolate, vector_PooledPage>::transfer_map_slot_type_Isolate_ptr_vector_PooledPage_ptr::<T>(
            alloc_, new_slot, old_slot,
        )
    }
}
