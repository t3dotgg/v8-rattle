// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::include::v8_platform::{Platform, TaskPriority};
use crate::lib::__functional::hash::__Cr_hash_27b25;
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::{__hash_node, __hash_node_7495};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocation_guard::__allocation_guard;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_80a71, __Cr_unique_ptr_JobTask_1a2db,
    __Cr_unique_ptr_Task_abff1, unique_ptr_SyncPointState,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_16ad7, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree_const_iterator, __tree_node_1f21,
    __tree_node___value_type_i32_i32_void_ptr,
};
use crate::lib::__utility::exception_guard::__exception_guard_exceptions;
use crate::lib::__utility::in_place::in_place_index_t;
use crate::lib::__utility::pair::{pair, pair_const_string_pair_fn_fn};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector__ConstructTransaction, vector___destroy_vector};
use crate::lib::list::{__Cr_list_f801f, __list_node, __list_node_base, list_tuple_i8};
use crate::lib::map::{__Cr_map_a2b55, __map_const_iterator};
use crate::lib::set::set;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};
use crate::lib::unordered_map::__Cr_unordered_map_1adad;
use crate::opaque::{IsNewGenerationTag, __hash_value_type, __value_type};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "testing")]
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
#[cfg(feature = "testing")]
use crate::test_::inspector::isolate_data::InspectorIsolateData_SetupGlobalTask;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_vtable;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo_InstantiationInfo, TestParamInfo,
};
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::allocator::allocator___tree_node_SourceId_void_ptr;
#[cfg(feature = "torque_base")]
use crate::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::lib::__vector::vector::vector_const_Type_ptr;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::Binding;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{Stack, TorqueMessage};
#[cfg(feature = "unittests")]
use crate::lib::__memory::unique_ptr::unique_ptr_MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::list::list_ff33;
#[cfg(feature = "unittests")]
use crate::lib::tuple::tuple_fn_ref_fn_ref;
#[cfg(feature = "unittests")]
use crate::lib::variant::__union_1_0_monostate_959e;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__memory::construct_at::construct_at_03cf;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::__union_1_0_monostate_3ca4;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_IgnoreIncomingArguments, ReturnAction_OnceImpl,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScope_Type};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
#[cfg(feature = "v8")]
use crate::lib::__tree::{__tree_node_084e, __tree_node_3bdf};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{
    pair_BasicBlock_ptr_MaybeSnapshot, pair_NodeBase_ptr_Snapshot, pair_const_BlockIndex_035c,
    pair_const_OpIndex_ZoneVector_OpIndex, pair_const_Vector_const_u32_Tree_ptr, pair_const_i32_9ae8,
};
#[cfg(feature = "v8")]
use crate::lib::__variant::monostate::monostate;
#[cfg(feature = "v8")]
use crate::lib::__vector::vector::{__Cr_vector_Value_ee7f6, vector_PooledPage, vector_PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::lib::forward_list::__forward_list_node;
#[cfg(feature = "v8")]
use crate::lib::initializer_list::std__initializer_list_Variable_ptr_efc17;
#[cfg(feature = "v8")]
use crate::lib::variant::{
    __Cr_variant_38731, __Cr_variant_f03ad, __variant_detail___base_0c6d9, __variant_detail___copy_assignment_c92f9,
    __variant_detail___copy_constructor_f4995, __variant_detail___traits_3951b, __variant_detail___union_39f7b,
    __variant_detail___union_79a2d, __variant_detail___union_8360d, __variant_detail___union_c1de9,
    __variant_detail___union_d70fb,
};
#[cfg(feature = "v8")]
use crate::opaque::__value_type_Vector_const_u32_Tree_ptr;
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::{SmallVector_u8_8, base_SmallVector_fb147};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_02473;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::Signature;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::InstructionOperand;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::Assessment;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, OffsetListTraits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::AllocateOp;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, SnapshotTable_Snapshot, SnapshotTable_SnapshotData,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
#[cfg(feature = "v8")]
use crate::src::copies::lib::__memory::construct_at::{
    construct_at_972b, construct_at_MainAllocator_MainAllocator_ptr,
    construct_at_MainAllocator_MainAllocator_ptr_LocalHeap_ptr, construct_at_MicrotasksScope_c4ba,
    construct_at_String16_String16_ptr_String16_ptr_i8_ptr_35,
    construct_at_string_string_ptr_string_ptr_i8_ptr_allocator_i8_ref_35,
    construct_at_string_string_ptr_string_view_ref,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageScript};
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::execution::vm_state::VMState;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::handles::persistent_handles::PersistentHandlesScope;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;
#[cfg(feature = "v8")]
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::LocalHeap;
#[cfg(feature = "v8")]
use crate::src::heap::main_allocator::{MainAllocator, MainAllocator_InGCTag};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::parked_scope::UnparkedScope;
#[cfg(feature = "v8")]
use crate::src::heap::spaces::SpaceWithLinearArea;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonParser_JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::DefaultJobState;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_platform::DefaultPlatform;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilder_MaglevSubGraphBuilder, Subgraph_MaglevGraphBuilder,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
#[cfg(feature = "v8")]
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
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, Int32AbsWithOverflow, Int32Add,
    Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare,
    Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow, Int32Divide,
    Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply,
    Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight,
    Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString,
    Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop, LoadContextSlot,
    LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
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
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{SubgraphBase_3fd1, SubgraphBase_Label};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::{
    RegallocBlockInfo_RegallocLoopInfo, StraightForwardRegisterAllocator_SpillSlotInfo,
};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
#[cfg(feature = "v8")]
use crate::src::objects::union::Union_JSObject_bc8a;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParserBase_BlockState;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStream_Chunk;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{Position, ProfileNode};
#[cfg(feature = "v8")]
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Tree;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::{Deserializer_ReferenceDescriptor, Deserializer_UnresolvedForwardRef};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmTag;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator, ZoneAllocator_2195};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;

// construct_at

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_d9053<_Tp: Copy>(__location: *mut _Tp, value: _Tp) -> *mut _Tp {
    rt::new_at(__location, value)
}

#[inline]
pub unsafe fn __Cr_construct_at_Payload_Payload_ptr_Payload_ptr_Payload_ref_35_23149(
    __location: *mut Payload,
    p1: *const Payload,
) -> *mut Payload {
    Payload::status_internal_ctor_Payload_ref_12126(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Payload_Payload_ptr_Payload_ptr_Payload_ref_35_5ddf8(
    __location: *mut Payload,
    p1: *mut Payload,
) -> *mut Payload {
    Payload::status_internal_ctor_Payload_ref_34e7c(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Stream_Stream_ptr(__location: *mut Stream, message: *mut string) -> *mut Stream {
    Stream::ctor(__location, message);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_f49ef<_Tp: Copy>(__location: *mut _Tp, __args: _Tp) -> *mut _Tp {
    rt::new_at(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_SourceLocation<T: Copy, U: Copy>(
    __location: *mut BasicPersistent<T, U>,
    other: *mut BasicPersistent<T, U>,
    loc: SourceLocation,
) -> *mut BasicPersistent<T, U> {
    BasicPersistent::<T, U>::ctor(__location, other, loc);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_2cd07<_Tp: Copy>(__location: *mut _Tp, __args: *const _Tp) -> *mut _Tp {
    rt::new_at(__location, *__args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_4e9ab<T: Copy>(
    __location: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    p1: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_b8867<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<T, U>,
    __hash: usize,
    __na: V,
    __args: U,
) -> *mut __hash_node<T, U> {
    __hash_node::<T, U>::__Cr_ctor_usize_T_T_163_e4513::<V, W>(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_ref_T_T_35_e35c1<T: Copy>(
    __location: *mut __hash_node<T, T>,
    __args: usize,
    __args_3: allocator<__hash_node<T, T>>,
    __args_4: T,
) -> *mut __hash_node<T, T> {
    __hash_node::<T, T>::__Cr_ctor_usize_T_T_163_3fa71(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_a9a01<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<T, U>,
    __hash: usize,
    __na: V,
    __args: *mut U,
) -> *mut __hash_node<T, U> {
    __hash_node::<T, U>::__Cr_ctor_usize_T_T_163_3614f::<V, W>(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_7c5eb<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<*const T, *const U>, pair<*const T, *const U>>,
    __hash: usize,
    __na: V,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<*const T, *const U>, pair<*const T, *const U>> {
    __hash_node::<__hash_value_type<*const T, *const U>, pair<*const T, *const U>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_c01e7::<V, W>(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_5a99b<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>> {
    __hash_node::<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_ed6e5(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_73085<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __hash_node::<__hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>, pair<T, __Cr_vector_a38e9<U, allocator<U>>>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_9df35(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_f632f<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
    __hash: usize,
    __na: V,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>> {
    __hash_node::<__hash_value_type<T, *mut U>, pair<T, *mut U>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_299c5::<V, W>(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_T_35_631b7<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __location: *mut __hash_node<T, pair<U, V>>,
    __hash: usize,
    __na: W,
    __args: U,
    __args_2: V,
) -> *mut __hash_node<T, pair<U, V>> {
    __hash_node::<T, pair<U, V>>::__Cr_ctor_usize_T_T_T_163_68ea3::<W, X>(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_9e64d<T: Copy, U: Copy, V: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>,
    __hash: usize,
    __na: U,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>> {
    __hash_node::<__hash_value_type<T, i32>, pair<T, i32>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_2aaf9::<U, V>(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_6a3cd<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, i32>, pair<T, i32>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>> {
    __hash_node::<__hash_value_type<T, i32>, pair<T, i32>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_3cc1d(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_ref_T_T_35_0816d<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
    __args_4: pair<T, usize>,
) -> *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    __hash_node::<__hash_value_type<T, usize>, pair<T, usize>>::__Cr_ctor_usize_T_T_163_2a391(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_bf845<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __hash_node::<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_a6797(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_5b51f<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args: *mut pair<T, weak_ptr<U>>,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __hash_node::<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>::__Cr_ctor_usize_T_T_163_e9e57(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_T_35_7742f<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: *mut T,
    __args_2: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> *mut __hash_node<
    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __hash_node::<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >::__Cr_ctor_usize_T_T_T_163_7821d(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_1a8e9<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __hash: usize,
    __na: V,
    __args: pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    __hash_node::<__hash_value_type<T, U>, pair<T, U>>::__Cr_ctor_usize_T_T_163_abd25::<V, W>(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_i32_r_be6f7<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>> {
    __hash_node::<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_i32_ref_9a86b(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_c9cbb<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __hash_node::<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >::__Cr_ctor_usize_T_T_163_9b593(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_T_usize_T_i32_ref_T_35<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: i32,
    __args_2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __hash_node<
    __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    __hash_node::<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
    >::ctor_i32_ref(__location, __hash, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_T_35_727c5<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args: T,
    __args_2: shared_ptr<U, *mut U>,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __hash_node::<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>::__Cr_ctor_usize_T_T_T_163_18dd7(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_i32_r_c0ac5<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>> {
    __hash_node::<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_i32_ref_1e07d(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_4f27d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
    __hash: usize,
    __na: V,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>> {
    __hash_node::<__hash_value_type<T, *mut U>, pair<T, *mut U>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_fdbe1::<V, W>(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_28ecb<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __hash: usize,
    __na: V,
    __args: *mut pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    __hash_node::<__hash_value_type<T, U>, pair<T, U>>::__Cr_ctor_usize_T_T_163_ad2b3::<V, W>(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_T_usize_T_piecewise_construct_t_ref_tuple_strin(
    __location: *mut __hash_node_7495,
    __hash: usize,
    __na: allocator<__hash_node_7495>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const string>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_7495 {
    __hash_node_7495::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_string__79e65(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_s<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const string>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
    pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
> {
    __hash_node::<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
    >::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_string__890ad(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_8fb1b<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __hash_node::<__hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>, pair<T, __Cr_vector_a38e9<U, allocator<U>>>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_825c1(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_e876b<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, u32>, pair<T, u32>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>> {
    __hash_node::<__hash_value_type<T, u32>, pair<T, u32>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_e2b69(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_700ef<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, u32>, pair<T, u32>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>> {
    __hash_node::<__hash_value_type<T, u32>, pair<T, u32>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_1db85(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_24e71<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __hash_node::<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_5411b(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_7e3d5<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
    __hash: usize,
    __na: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    __hash_node::<__hash_value_type<T, usize>, pair<T, usize>>::__Cr_ctor_usize_T_piecewise_construct_t_ref_T_tuple_ref_1_773af(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_T_usize_T_Builtin_ref_T_35<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    __args: Builtin,
    __args_2: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> *mut __hash_node<
    __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
> {
    __hash_node::<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    >::ctor_Builtin_ref(__location, __hash, __na, __args, __args_2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_T_35_035dd<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
    __args: T,
    __args_2: *mut ZoneVector<*mut U>,
) -> *mut __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>> {
    __hash_node::<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>::__Cr_ctor_usize_T_T_T_163_e7437(__location, __hash, __na, __args, __args_2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_Strin_526b1<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __hash_node::<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_String1_04e61(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_Strin_9c2f5<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __hash: usize,
    __na: allocator<
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const String16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    __hash_node::<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    >::__Cr_ctor_usize_T_piecewise_construct_t_ref_tuple_String1_22b53(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_usize_T_T_35_4cb97<T: Copy>(
    __location: *mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    __hash: usize,
    __na: allocator<__hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    __args: shared_ptr<T, *mut T>,
) -> *mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>> {
    __hash_node::<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>::__Cr_ctor_usize_T_T_163_4c8db(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_54ab9<T: Copy>(
    __location: *mut __Cr___tree_node_51565<T, T>,
    __na: allocator<__Cr___tree_node_51565<T, T>>,
    __args: T,
) -> *mut __Cr___tree_node_51565<T, T> {
    __Cr___tree_node_51565::<T, T>::__Cr_ctor_T_T_617_11981(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_72585<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, U>,
    __na: V,
    __args: U,
) -> *mut __Cr___tree_node_c55ed<T, U> {
    __Cr___tree_node_c55ed::<T, U>::__Cr_ctor_T_T_617_48ea1::<V, W>(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_49b9f<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, T>,
    __args: allocator<__Cr___tree_node_c55ed<T, T>>,
    __args_3: T,
) -> *mut __Cr___tree_node_c55ed<T, T> {
    __Cr___tree_node_c55ed::<T, T>::__Cr_ctor_T_T_617_92f4d(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_f0b05<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_51565<T, U>,
    __na: V,
    __args: U,
) -> *mut __Cr___tree_node_51565<T, U> {
    __Cr___tree_node_51565::<T, U>::__Cr_ctor_T_T_617_156bd::<V, W>(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_1b25b(
    __location: *mut __tree_node_1f21,
    __na: allocator<__tree_node_1f21>,
    __args: *const pair<string, string>,
) -> *mut __tree_node_1f21 {
    __tree_node_1f21::__Cr_ctor_T_T_617_63caf(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_1bd65<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_617_1fdbd::<V, W>(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_eebfd<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: T,
    __args_2: U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_T_617_8bbf3::<V, W>(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_da483<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: *mut pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_617_5d213::<V, W>(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_bce13<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: T,
    __args_2: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >::__Cr_ctor_T_T_T_617_4226b(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_9c6ad<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, u32>, pair<T, u32>>,
    __na: U,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, u32>, pair<T, u32>> {
    __Cr___tree_node_c55ed::<__value_type<T, u32>, pair<T, u32>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_7d3b1::<U, V>(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at___tree_node___value_type_i32_i32_void_ptr_ptr<T: Copy, U: Copy>(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __na: T,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const i32>,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t::<T, U>(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_0c89d<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, i32>, pair<T, i32>>,
    __na: U,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, i32>, pair<T, i32>> {
    __Cr___tree_node_51565::<__value_type<T, i32>, pair<T, i32>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_45b93::<U, V>(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_T_T_i32_ref_T_35<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    __na: U,
    __args: i32,
    __args_2: T,
) -> *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>> {
    __Cr___tree_node_51565::<__value_type<i32, T>, pair<i32, T>>::ctor_i32_ref::<U, V>(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_93153<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: T,
    __args_2: U,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_51565::<__value_type<T, U>, pair<T, U>>::ctor_T::<V, W>(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_c6b3b<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>>,
    __na: allocator<__Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>> {
    __Cr___tree_node_c55ed::<__value_type<T, string>, pair<T, string>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_9a43d(__location, __na, __args, __args_2, __args_3);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_7e975<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, unique_ptr_InstanceTypeTree>,
        pair<T, unique_ptr_InstanceTypeTree>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>,
    >,
    __args_3: *mut pair<T, unique_ptr_InstanceTypeTree>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>> {
    __Cr___tree_node_c55ed::<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>::__Cr_ctor_T_T_617_327e5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_e427b<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_68df3(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_97483<T: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>>,
    __na: allocator<__Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>> {
    __Cr___tree_node_51565::<__value_type<T, u32>, pair<T, u32>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_a3541(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_01b8f<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>,
    __na: V,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr___tree_node_c55ed::<__value_type<T, *mut U>, pair<T, *mut U>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_f5c67::<V, W>(__location, __na, __args, __args_2, __args_3);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_09b6b<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>,
    __na: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr___tree_node_c55ed::<__value_type<T, *mut U>, pair<T, *mut U>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_b9989(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_1be3b<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, U>,
    __na: V,
    __args: *const U,
) -> *mut __Cr___tree_node_c55ed<T, U> {
    __Cr___tree_node_c55ed::<T, U>::__Cr_ctor_T_T_617_46b27::<V, W>(__location, __na, __args);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_f5dbb<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args: T,
    __args_2: *const U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_T_617_ee629(
        __location, __na, __args, __args_2,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_050eb<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args: T,
    __args_2: *mut U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_T_617_e429f(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_180cf<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: *mut pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_617_9fe83::<V, W>(__location, __na, __args);
    __location
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_3a9d9<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<pair<string, i32>, Global<T>>,
        pair<pair<string, i32>, Global<T>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >,
    __args: *mut pair<pair<string, i32>, Global<T>>,
) -> *mut __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>> {
    __Cr___tree_node_c55ed::<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>::__Cr_ctor_T_T_617_25b2f(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_string_ref_T_35_cf82d<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args_3: *const string,
    __args_4: *mut T,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr___tree_node_c55ed::<__value_type<string, T>, pair<string, T>>::__Cr_ctor_T_string_ref_T_617_d15ad(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_string_ref_T_35_4a533<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args_3: *mut string,
    __args_4: *mut T,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr___tree_node_c55ed::<__value_type<string, T>, pair<string, T>>::__Cr_ctor_T_string_ref_T_617_55b67(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__8799d<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const string>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>> {
    __Cr___tree_node_c55ed::<__value_type<string, *const T>, pair<string, *const T>>::__Cr_ctor_T_piecewise_construct_t_ref_tuple_string_ref_re_60649(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn construct_at_T_T_string_ref_Entry_ref_35<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, SelectorRegistry_Entry<T>>,
        pair<string, SelectorRegistry_Entry<T>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >,
    __args: *mut string,
    __args_2: *mut SelectorRegistry_Entry<T>,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, SelectorRegistry_Entry<T>>, pair<string, SelectorRegistry_Entry<T>>>
{
    __Cr___tree_node_c55ed::<__value_type<string, SelectorRegistry_Entry<T>>, pair<string, SelectorRegistry_Entry<T>>>::ctor_T_string_ref_Entry_ref_617(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__e486d<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const string>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >::__Cr_ctor_T_piecewise_construct_t_ref_tuple_string_ref_re_14fe9(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_83105<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >::__Cr_ctor_T_T_617_f54ed(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__fb3e1<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut string>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >::__Cr_ctor_T_piecewise_construct_t_ref_tuple_string_ref_re_ce66d(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_70181<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __na: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args: *mut pair<string, T>,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr___tree_node_c55ed::<__value_type<string, T>, pair<string, T>>::__Cr_ctor_T_T_617_32453(
        __location, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_c72a1<T: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
    __na: allocator<__Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>,
    __args: pair<u32, T>,
) -> *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>> {
    __Cr___tree_node_51565::<__value_type<u32, T>, pair<u32, T>>::__Cr_ctor_T_T_617_0cce3(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_1da83<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __na: allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut T>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_51565::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_piecewise_construct_t_ref_T_tuple_ref_617_a19f5(__location, __na, __args, __args_2, __args_3);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at___tree_node_5033_ptr(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_Vector_const_u32_Tree_ptr,
        pair_const_Vector_const_u32_Tree_ptr,
    >,
    __na: *mut ZoneAllocator_2195,
    __args: base_Vector_02473<u32>,
    __args_2: *mut Tree,
) -> *mut __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr> {
    __Cr___tree_node_c55ed::<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>::ctor_ZoneAllocator_2195_ref(__location, __na, __args, __args_2);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn construct_at_MachineRepresentation_ref<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __na: allocator<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: MachineRepresentation,
    __args_2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
    >::ctor_MachineRepresentation_ref(__location, __na, __args, __args_2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at___tree_node_3bdf_ptr<T: Copy, U: Copy>(
    __location: *mut __tree_node_3bdf,
    __na: *mut ZoneAllocator<__tree_node_3bdf>,
    __args: *mut T,
    __args_2: *mut U,
) -> *mut __tree_node_3bdf {
    __tree_node_3bdf::ctor_ZoneAllocator_4fd5_ref::<T, U>(__location, __na, __args, __args_2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at___tree_node_084e_ptr<T: Copy>(
    __location: *mut __tree_node_084e,
    __na: *mut ZoneAllocator<__tree_node_084e>,
    __args: pair<InstructionOperand, *mut T>,
) -> *mut __tree_node_084e {
    __tree_node_084e::ctor_ZoneAllocator_00b9_ref::<T>(__location, __na, __args);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_9aeb3<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
    __na: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
    __args: *mut pair<T, ZoneVector<T>>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>> {
    __Cr___tree_node_c55ed::<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>::__Cr_ctor_T_T_617_d6951(
        __location, __na, __args,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_T_35_44245<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __na: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args: T,
    __args_2: U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_c55ed::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_T_617_f3ab3(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_44b8b<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __na: allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
    __args: *const pair<T, U>,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr___tree_node_51565::<__value_type<T, U>, pair<T, U>>::__Cr_ctor_T_T_617_04937(__location, __na, __args);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn construct_at_T_T_piecewise_construct_t_ref_tuple_SourceId_re<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    __Cr___tree_node_c55ed::<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    >::ctor_T_piecewise_construct_t_ref_tuple_SourceId_ref_(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_fa8a9<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    __na: allocator<__Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    __args: *mut shared_ptr<T, *mut T>,
) -> *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>> {
    __Cr___tree_node_c55ed::<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>::__Cr_ctor_T_T_617_af5bb(
        __location, __na, __args,
    );
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn construct_at___tree_node_SourceId_void_ptr_ptr(
    __location: *mut __Cr___tree_node_51565<SourceId, SourceId>,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __Cr___tree_node_51565<SourceId, SourceId> {
    __Cr___tree_node_51565::<SourceId, SourceId>::ctor_allocator___tree_node_SourceId_void_ptr_ref(
        __location, __args, __args_3,
    );
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn construct_at_in_place_index_t_3<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    p1: in_place_index_t<3>,
    __args: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __variant_detail___union_d70fb::<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >::ctor(__location, p1, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_4a8c9<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    p1: in_place_index_t<2>,
    __args: *const list_tuple_i8,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __variant_detail___union_d70fb::<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >::__variant_detail_ctor_in_place_index_t_2_list_tuple_i8_ref_726_383b9(__location, p1, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_f6fb5<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    p1: in_place_index_t<2>,
    __args: *mut list_tuple_i8,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __variant_detail___union_d70fb::<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >::__variant_detail_ctor_in_place_index_t_2_list_tuple_i8_ref_726_60d2b(__location, p1, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_945a5<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    p1: in_place_index_t<1>,
    __args: *const list_ff33,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __variant_detail___union_d70fb::<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >::__variant_detail_ctor_in_place_index_t_1_list_ff33_ref_726_dee77(__location, p1, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_14ba5<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    p1: in_place_index_t<1>,
    __args: *mut list_ff33,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __variant_detail___union_d70fb::<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >::__variant_detail_ctor_in_place_index_t_1_list_ff33_ref_726_bea51(__location, p1, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_d9439<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __c: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>> {
    __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_4486f(__location, __c);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_81dbb<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __c: *const __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_f7d39(__location, __c);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_9c61d<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __c: *const __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    __Cr_list_f801f::<T, allocator<T>>::__Cr_ctor_T_c76db(__location, __c);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_24ec5<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_map_a2b55<i32, U, __Cr_less_755af<i32>, allocator<pair<i32, U>>>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const T>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<T, __Cr_map_a2b55<i32, U, __Cr_less_755af<i32>, allocator<pair<i32, U>>>> {
    pair::<T, __Cr_map_a2b55<i32, U, __Cr_less_755af<i32>, allocator<pair<i32, U>>>>::__Cr_ctor_piecewise_construct_t_T_tuple_213_10cf5(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_ca89f<T: Copy>(
    __location: *mut pair<T, string>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const T>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<T, string> {
    pair::<T, string>::__Cr_ctor_piecewise_construct_t_T_tuple_213_a79d1(__location, __pc, __first_args, __second_args);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_ebc25<T: Copy>(
    __location: *mut pair<T, unique_ptr_InstanceTypeTree>,
    __args: *mut pair<T, unique_ptr_InstanceTypeTree>,
) -> *mut pair<T, unique_ptr_InstanceTypeTree> {
    rt::new_at(__location, pair::<T, unique_ptr_InstanceTypeTree>::__Cr_new_T_185_3cff1(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_T_i32_ref_DoublyThreadedList_ed9f_ref_35(
    __location: *mut pair_const_i32_9ae8,
    __u1: i32,
    __u2: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
) -> *mut pair_const_i32_9ae8 {
    pair_const_i32_9ae8::ctor_i32_ref_DoublyThreadedList_ed9f_ref_155(__location, __u1, __u2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_866c7(
    __location: *mut pair_const_i32_9ae8,
    p1: *mut pair_const_i32_9ae8,
) -> *mut pair_const_i32_9ae8 {
    pair_const_i32_9ae8::__Cr_ctor_T_04cdb(__location, p1);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_0d1c7<
    T: Copy,
    U: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
>(
    __location: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const T>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<T, base_SmallVector_fb147<U, N, M>> {
    pair::<T, base_SmallVector_fb147<U, N, M>>::__Cr_ctor_piecewise_construct_t_T_tuple_213_d34f5::<K>(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_i32_ref_tuple_35_5a5eb<T: Copy>(
    __location: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    pair::<i32, ParallelMoveResolver_GapMoveTargets<T>>::__Cr_ctor_piecewise_construct_t_tuple_i32_ref_tuple_213_21317(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_231db<T: Copy>(
    __location: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    p1: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
) -> *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    pair::<i32, ParallelMoveResolver_GapMoveTargets<T>>::__Cr_ctor_T_d5f8d(__location, p1);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_i32_ref_tuple_35_07e3b(
    __location: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    pair::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::__Cr_ctor_piecewise_construct_t_tuple_i32_ref_tuple_213_2b077(__location, __pc, __first_args, __second_args);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_919d1(
    __location: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    p1: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
) -> *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    pair::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::__Cr_ctor_T_46809(__location, p1);
    __location
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_744b9<T: Copy>(
    __location: *mut pair<pair<string, i32>, Global<T>>,
    __p: *mut pair<pair<string, i32>, Global<T>>,
) -> *mut pair<pair<string, i32>, Global<T>> {
    pair::<pair<string, i32>, Global<T>>::__Cr_ctor_T_185_bded9(__location, __p);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_string_ref_T_35_f2543<T: Copy>(
    __location: *mut pair<string, T>,
    __u1: *mut string,
    __u2: *mut T,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_string_ref_T_155_c3e8b(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_e30a9<T: Copy>(
    __location: *mut pair<string, T>,
    p1: *const pair<string, T>,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_T_cebc9(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_string_ref_T_35_474d1<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *const string,
    __args_3: *mut T,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_string_ref_T_155_d60c1(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_string_ref_T_35_07c87<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut string,
    __args_3: *mut T,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_string_ref_T_155_d32c7(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_54f8f(
    __location: *mut pair<string, string>,
    p1: *const pair<string, string>,
) -> *mut pair<string, string> {
    pair::<string, string>::__Cr_ctor_T_eb847(__location, p1);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_04fcd<T: Copy>(
    __location: *mut pair<string, *const T>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, *const T> {
    pair::<string, *const T>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5016d(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__cde09(
    __location: *mut pair<string, i32>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const string>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<string, i32> {
    pair::<string, i32>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_46c47(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_i8_ptr_ref<T: Copy>(
    __location: *mut pair<string, T>,
    __u1: *const i8,
    __u2: *mut T,
) -> *mut pair<string, T> {
    pair::<string, T>::ctor_i8_ptr_ref(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_81daf<T: Copy>(
    __location: *mut pair<string, T>,
    p1: *mut pair<string, T>,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_T_4c4c3(__location, p1);
    __location
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn construct_at_pair_const_string_Entry_ptr<T: Copy>(
    __location: *mut pair<string, SelectorRegistry_Entry<T>>,
    __u1: *mut string,
    __u2: *mut SelectorRegistry_Entry<T>,
) -> *mut pair<string, SelectorRegistry_Entry<T>> {
    pair::<string, SelectorRegistry_Entry<T>>::ctor_string_ref_Entry_ref_155(__location, __u1, __u2);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_46255<T: Copy>(
    __location: *mut pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_optional_15d95<*mut Binding<T>>> {
    pair::<string, __Cr_optional_15d95<*mut Binding<T>>>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_97793(__location, __args, __args_3, __args_4);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__c38a5(
    __location: *mut pair_const_string_pair_fn_fn,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut string>,
    __second_args: tuple_fn_ref_fn_ref,
) -> *mut pair_const_string_pair_fn_fn {
    pair_const_string_pair_fn_fn::ctor_piecewise_construct_t_tuple_string_ref_tuple_fn(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_T_string_ref_string_ref_35(
    __location: *mut pair<string, string>,
    __u1: *mut string,
    __u2: *mut string,
) -> *mut pair<string, string> {
    pair::<string, string>::ctor_string_ref_string_ref_155(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_71bbf(
    __location: *mut pair<string, string>,
    __args: *const pair<string, string>,
) -> *mut pair<string, string> {
    pair::<string, string>::__Cr_ctor_T_1577b(__location, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn construct_at_T_piecewise_construct_t_tuple_string_view_ref_t(
    __location: *mut pair<string, unique_ptr_MoveOnlyAny>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_string_view_ref_c4d50,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<string, unique_ptr_MoveOnlyAny> {
    pair::<string, unique_ptr_MoveOnlyAny>::ctor_piecewise_construct_t_tuple_string_view_ref_tup(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_39249<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    p1: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    pair::<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_T_06c59(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__5bd93<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const string>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    pair::<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5264d(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__cb685<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut string>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    pair::<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_5b4bf(__location, __pc, __first_args, __second_args);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_88cbf<T: Copy>(
    __location: *mut pair<string, __Cr_vector_a38e9<T, allocator<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_vector_a38e9<T, allocator<T>>> {
    pair::<string, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_45bbb(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_string_ref_T_35_8e5d5<T: Copy>(
    __location: *mut pair<string, T>,
    __t1: *const string,
    __t2: *const T,
) -> *mut pair<string, T> {
    pair::<string, T>::ctor_string_ref_T_141(__location, __t1, __t2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_d7bf5<T: Copy>(
    __location: *mut pair<string, T>,
    __p: *mut pair<string, T>,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_T_185_daacb(__location, __p);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_string_ref_T_35_a468b<T: Copy>(
    __location: *mut pair<string, T>,
    __u1: *const string,
    __u2: *mut T,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_string_ref_T_155_d60c1(__location, __u1, __u2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_T_piecewise_construct_t_tuple_u32_ref_tuple_35(
    __location: *mut pair<u32, SmallVector_u8_8>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut u32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<u32, SmallVector_u8_8> {
    pair::<u32, SmallVector_u8_8>::ctor_piecewise_construct_t_tuple_u32_ref_tuple_213(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_4c233<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
    __location: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
    p1: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
) -> *mut pair<T, base_SmallVector_fb147<U, N, M>> {
    pair::<T, base_SmallVector_fb147<U, N, M>>::__Cr_ctor_T_f1053::<K>(__location, p1);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_10cdf(
    __location: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
    p1: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
) -> *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo> {
    pair::<u32, RegallocBlockInfo_RegallocLoopInfo>::__Cr_ctor_T_cd58f(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_d8aa7<T: Copy>(
    __location: *mut pair<T, string>,
    p1: *mut pair<T, string>,
) -> *mut pair<T, string> {
    pair::<T, string>::__Cr_ctor_T_cb681(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_2e41d<T: Copy>(
    __location: *mut pair<T, usize>,
    __args: pair<T, usize>,
) -> *mut pair<T, usize> {
    rt::new_at(__location, pair::<T, usize>::__Cr_new_T_185_7fbb1(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_Builtin_ref<T: Copy>(
    __location: *mut pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    __u1: Builtin,
    __u2: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> *mut pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>> {
    pair::<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>::ctor_Builtin_ref(
        __location, __u1, __u2,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_8190b<T: Copy, U: Copy>(
    __location: *mut pair<T, ZoneVector<U>>,
    p1: *mut pair<T, ZoneVector<U>>,
) -> *mut pair<T, ZoneVector<U>> {
    pair::<T, ZoneVector<U>>::__Cr_ctor_T_d4125(__location, p1);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_8e901(
    __location: *mut pair_const_BlockIndex_035c,
    p1: *mut pair_const_BlockIndex_035c,
) -> *mut pair_const_BlockIndex_035c {
    pair_const_BlockIndex_035c::__Cr_ctor_T_8f36f(__location, p1);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_7838d<T: Copy, U: Copy>(
    __location: *mut pair<T, ZoneVector<*mut U>>,
    __u1: T,
    __u2: *mut ZoneVector<*mut U>,
) -> *mut pair<T, ZoneVector<*mut U>> {
    pair::<T, ZoneVector<*mut U>>::__Cr_ctor_T_T_155_39f13(__location, __u1, __u2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_OpIndex_ref(
    __location: *mut pair<OpIndex, BaseData>,
    __u1: OpIndex,
    __u2: *mut BaseData,
) -> *mut pair<OpIndex, BaseData> {
    pair::<OpIndex, BaseData>::ctor_OpIndex_ref(__location, __u1, __u2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_368fd(
    __location: *mut pair<OpIndex, BaseData>,
    p1: *mut pair<OpIndex, BaseData>,
) -> *mut pair<OpIndex, BaseData> {
    pair::<OpIndex, BaseData>::__Cr_ctor_T_a298d(__location, p1);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn construct_at_T_piecewise_construct_t_ref_tuple_SourceId_ref_<T: Copy>(
    __location: *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>> {
    rt::new_at(
        __location,
        pair::<SourceId, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_new_piecewise_construct_t_T_tuple_213_3d95d(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_String16_ref_tupl_3c50f<T: Copy>(
    __location: *mut pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    pair::<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::__Cr_ctor_piecewise_construct_t_tuple_String16_ref_tuple__dd95d(__location, __pc, __first_args, __second_args);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_piecewise_construct_t_tuple_String16_ref_tupl_08827<T: Copy>(
    __location: *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const String16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>> {
    pair::<String16, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_ctor_piecewise_construct_t_tuple_String16_ref_tuple__1e9f3(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_7bbb1<T: Copy>(
    __location: *mut pair<string, T>,
    p1: *mut pair<string, T>,
) -> *mut pair<string, T> {
    pair::<string, T>::__Cr_ctor_T_4273f(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_string_string_ptr<const N: usize, const M: usize>(
    __location: *mut pair<string, string>,
    __u1: *const [i8; N],
    __u2: *const [i8; M],
) -> *mut pair<string, string> {
    pair::<string, string>::__Cr_ctor_i8_array_ref_i8_array_ref_155_d9dfb::<N, M>(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_5e0b1<_Tp: Copy>(__location: *mut _Tp, __args: *mut _Tp) -> *mut _Tp {
    rt::new_at(__location, *__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_Block_ptr_ref(
    __location: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    __u1: *mut Block,
    __u2: *mut TurboshaftGraphBuildingInterface_BlockPhis,
) -> *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    pair::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::ctor_Block_ptr_ref(__location, __u1, __u2);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_c00fb(
    __location: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    p1: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
) -> *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    pair::<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>::__Cr_ctor_T_39e3d(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr(__location: *mut string, __str: *mut string) -> *mut string {
    string::__Cr_ctor_string_ref_c350e(__location, __str);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_0df2b<T: Copy>(
    __location: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    p1: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
) -> *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>> {
    __Cr_tuple_39ed7::<__Cr_list_f801f<T, allocator<T>>>::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_c5f85<T: Copy>(
    __location: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
    rt::new_at(__location, __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__args))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_2cba7<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    p1: in_place_index_t<2>,
    __args: *mut list_tuple_i8,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_variant_f03ad::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >::ctor_in_place_index_t_2(__location, p1, __args);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_fea2f<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    p1: in_place_index_t<1>,
    __args: *mut list_ff33,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_variant_f03ad::<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >::ctor_in_place_index_t_1(__location, p1, __args);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_c5733<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __x: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(__location, __x);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_f990d<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    rt::new_at(__location, __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_67ead<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __first: *const T,
    __last: *const T,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_T_211_ffbdf(__location, __first, __last);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_T_35_40ef5<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __first: __wrap_iter<*const T>,
    __last: __wrap_iter<*const T>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_T_211_49019(__location, __first, __last);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn construct_at_InstantiationInfo_ptr_InstantiationInfo_ref_35<T: Copy, U: Copy>(
    __location: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    p1: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U> {
    ParameterizedTestSuiteInfo_InstantiationInfo::<T, U>::ctor(__location, p1);
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn construct_at_InstantiationInfo_ptr_string_ref_fn_ref_fn_ref_<T: Copy, U: Copy>(
    __location: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U> {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_InstantiationInfo::<T, U>::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_0f8b3<T: Copy>(
    __location: *mut Global<T>,
    other: *mut Global<T>,
) -> *mut Global<T> {
    Global::<T>::ctor(__location, other);
    __location
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_DiscriminatedUnion_f0d8_ptr<T: Copy, const N: usize>(
    __location: *mut DiscriminatedUnion_f0d8,
    data: T,
) -> *mut DiscriminatedUnion_f0d8 {
    DiscriminatedUnion_f0d8::ctor::<T, N>(__location, data);
    __location
}

#[inline]
pub unsafe fn construct_at_ff99(
    __location: *mut OS_SharedLibraryAddress,
    p1: *mut OS_SharedLibraryAddress,
) -> *mut OS_SharedLibraryAddress {
    OS_SharedLibraryAddress::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_f871(
    __location: *mut OS_SharedLibraryAddress,
    __args: *const [i8; 128],
    __args_3: *mut usize,
    __args_4: *const usize,
) -> *mut OS_SharedLibraryAddress {
    rt::temp!(t_2, string);
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator<i8>));
    OS_SharedLibraryAddress::ctor_string_ref(__location, t_2.live(), *__args_3, *__args_4);
    __location
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn construct_at_Chunk_ptr<T: Copy>(
    __location: *mut Collector_Chunk<T>,
    p1: *mut Collector_Chunk<T>,
) -> *mut Collector_Chunk<T> {
    Collector_Chunk::<T>::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_6a03d<T: Copy, U: Copy>(__location: *mut *mut T, __args: *mut U) -> *mut *mut T {
    rt::new_at(__location, __args as *mut T)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn construct_at_Instruction_ptr(__location: *mut Instruction, __args: *mut Instruction) -> *mut Instruction {
    rt::new_at(__location, Instruction::new(__args))
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_ac407<T: Copy>(
    __location: *mut Stack<T>,
    __args: *const Stack<T>,
) -> *mut Stack<T>
where
    __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>:
        rt::Destroy,
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    Stack::<T>::ctor(__location, __args);
    __location
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr_construct_at_T_T_35_25735<T: Copy>(
    __location: *mut Stack<T>,
    __args: *mut Stack<T>,
) -> *mut Stack<T> {
    rt::new_at(__location, Stack::<T>::new_T(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn construct_at_EntryBuilder_ptr(
    __location: *mut DebugSideTableBuilder_EntryBuilder,
    __args: i32,
    __args_3: i32,
    __args_4: *mut __Cr_vector_Value_ee7f6,
) -> *mut DebugSideTableBuilder_EntryBuilder {
    rt::new_at(
        __location,
        DebugSideTableBuilder_EntryBuilder::new_i32(
            __args,
            __args_3,
            &mut rt::scoped(__Cr_vector_Value_ee7f6::__Cr_new_T_8c437(__args_4)).0,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_4a7ab<T: Copy>(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<T>(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr_construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_c1e11<T: Copy>(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<T>(__args_3),
        *__args_4,
        *__args_5 as usize,
    );
    __location
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_58845<_Tp: Copy>(__location: *mut _Tp, __args: _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_d9053::<_Tp>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_03aab<_Tp: Copy>(__location: *mut _Tp, __args: *mut _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_d9053::<_Tp>(__location, *__args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_2bc29<_Tp: Copy>(__location: *mut _Tp, __args: *const _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_d9053::<_Tp>(__location, *__args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_96549<_Tp: Copy>(__location: *mut _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_d9053::<_Tp>(__location, rt::zeroed::<_Tp>())
}

#[inline]
pub unsafe fn __construct_at_Payload_Payload_Payload_ptr(
    __location: *mut Payload,
    __args: *mut Payload,
) -> *mut Payload {
    __Cr_construct_at_Payload_Payload_ptr_Payload_ptr_Payload_ref_35_5ddf8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Payload_Payload_ref_Payload_ptr(
    __location: *mut Payload,
    __args: *const Payload,
) -> *mut Payload {
    __Cr_construct_at_Payload_Payload_ptr_Payload_ptr_Payload_ref_35_23149(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Stream_string_ref_Stream_ptr(__location: *mut Stream, __args: *mut string) -> *mut Stream {
    construct_at_Stream_Stream_ptr(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_16123<T: Copy>(__location: *mut *mut T) -> *mut *mut T {
    __Cr_construct_at_T_T_35_d9053::<*mut T>(__location, std::ptr::null_mut::<T>())
}

#[inline]
pub unsafe fn __construct_at_u16_ptr_i8_ref_43(__location: *mut u16, __args: i8) -> *mut u16 {
    __Cr_construct_at_T_T_35_d9053::<u16>(__location, __args as u16)
}

#[inline]
pub unsafe fn __construct_at_u16_ptr_43(__location: *mut u16) -> *mut u16 {
    __Cr_construct_at_T_T_35_d9053::<u16>(__location, 0)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_8a3a7<T: Copy>(__location: *mut *const T, __args: *mut T) -> *mut *const T {
    __Cr_construct_at_T_T_35_d9053::<*const T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_39fcf<_Tp: Copy>(__location: *mut _Tp, __args: _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_f49ef::<_Tp>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_8380b<_Tp: Copy>(__location: *mut _Tp, __args: *const _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_2cd07::<_Tp>(__location, __args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_3ab97<T: Copy>(
    __location: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __args: *const DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_construct_at_T_T_35_4e9ab::<T>(__location, __args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_099d1<T: Copy>(
    __location: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __args: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) -> *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>> {
    __Cr_construct_at_T_T_35_d9053::<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>(
        __location,
        DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_ptr(__location: *mut i32, __args: u32) -> *mut i32 {
    __Cr_construct_at_T_T_35_d9053::<i32>(__location, __args as i32)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_0639f<T: Copy, U: Copy>(
    __location: *mut *mut T,
    __args: *mut U,
) -> *mut *mut T {
    __Cr_construct_at_T_T_35_d9053::<*mut T>(__location, __args as *mut T)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_e27ef<T: Copy>(
    __location: *mut __forward_list_node<T>,
    __args: *mut __forward_list_node<T>,
) -> *mut __forward_list_node<T> {
    __Cr_construct_at_T_T_35_d9053::<__forward_list_node<T>>(__location, __forward_list_node::<T>::new(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_50eeb<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<T, U>,
    __args: usize,
    __args_3: V,
    __args_4: U,
) -> *mut __hash_node<T, U> {
    __Cr_construct_at_T_usize_T_T_35_b8867::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_e7fa3<T: Copy>(
    __location: *mut __hash_node<T, T>,
    __args: usize,
    __args_3: allocator<__hash_node<T, T>>,
    __args_4: T,
) -> *mut __hash_node<T, T> {
    __Cr_construct_at_T_usize_ref_T_T_35_e35c1::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_7f36b<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<T, U>,
    __args: usize,
    __args_3: V,
    __args_4: *mut U,
) -> *mut __hash_node<T, U> {
    __Cr_construct_at_T_usize_T_T_35_a9a01::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_bf8a3<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<*const T, *const U>, pair<*const T, *const U>>,
    __args: usize,
    __args_3: V,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<*const T, *const U>, pair<*const T, *const U>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_7c5eb::<T, U, V, W>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_7f641<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_5a99b::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_97031<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_73085::<T, U>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_05735<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
    __args: usize,
    __args_3: V,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_f632f::<T, U, V, W>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_T_43_d4b23<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __args: usize,
    __args_3: V,
    __args_4: T,
    __args_5: U,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_usize_T_T_T_35_631b7::<__hash_value_type<T, U>, T, U, V, W>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_f08a1<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, i32>, pair<T, i32>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_6a3cd::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_89b3b<T: Copy, U: Copy, V: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>>,
    __args: usize,
    __args_3: U,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, i32>, pair<T, i32>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_9e64d::<T, U, V>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_623b1<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
    __args_4: pair<T, usize>,
) -> *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    __Cr_construct_at_T_usize_ref_T_T_35_0816d::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_7498b<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_bf845::<T, U>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_edbd1<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args_4: *mut pair<T, weak_ptr<U>>,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __Cr_construct_at_T_usize_T_T_35_5b51f::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_T_43_b48c5<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args_4: *mut T,
    __args_5: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> *mut __hash_node<
    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __Cr_construct_at_T_usize_T_T_T_35_7742f::<T, U>(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_21bb9<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __args: usize,
    __args_3: V,
    __args_4: pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_usize_T_T_35_1a8e9::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_i_6f7ad<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_i32_r_be6f7::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_4e6bb<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args_4: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __Cr_construct_at_T_usize_T_T_35_c9cbb::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_T_usize_ref_T_i32_ref_T_43<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args_4: i32,
    __args_5: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __hash_node<
    __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    construct_at_T_usize_T_i32_ref_T_35::<T>(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_T_43_7f4fd<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args_4: T,
    __args_5: shared_ptr<U, *mut U>,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __Cr_construct_at_T_usize_T_T_T_35_727c5::<T, U>(__location, __args, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_i_eda17<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_i32_r_c0ac5::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_ec2d3<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
    __args: usize,
    __args_3: V,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_4f27d::<T, U, V, W>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_e09c1<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __args: usize,
    __args_3: V,
    __args_4: *mut pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_usize_T_T_35_28ecb::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_s_7d813(
    __location: *mut __hash_node_7495,
    __args: usize,
    __args_3: allocator<__hash_node_7495>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const string>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_7495 {
    construct_at_T_usize_T_piecewise_construct_t_ref_tuple_strin(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_s_dd055<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const string>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
    pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
> {
    construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_s::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_ae80d<T: Copy, U: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_8fb1b::<T, U>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_7f673<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, u32>, pair<T, u32>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_e876b::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_068f3<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, u32>, pair<T, u32>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, u32>, pair<T, u32>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_700ef::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_b14bf<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_24e71::<T, U>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_T_tuple_4d377<T: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
    __args: usize,
    __args_3: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const T>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_T_tuple_ref_7e3d5::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_usize_ref_T_Builtin_ref_T_43<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    __args_4: Builtin,
    __args_5: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> *mut __hash_node<
    __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
> {
    construct_at_T_usize_T_Builtin_ref_T_35::<T>(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_T_i32_ref_T_T_T_43<T: Copy, U: Copy, V: Copy>(
    __location: *mut __hash_node<T, pair<U, V>>,
    __args: i32,
    __args_3: allocator<__hash_node<T, pair<U, V>>>,
    __args_4: U,
    __args_5: V,
) -> *mut __hash_node<T, pair<U, V>> {
    __Cr_construct_at_T_usize_T_T_T_35_631b7::<
        T,
        U,
        V,
        allocator<__hash_node<T, pair<U, V>>>,
        allocator<__hash_node<T, pair<U, V>>>,
    >(__location, __args as usize, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_T_43_a84f3<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
    __args: usize,
    __args_3: *mut ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
    __args_4: T,
    __args_5: *mut ZoneVector<*mut U>,
) -> *mut __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>> {
    __Cr_construct_at_T_usize_T_T_T_35_035dd::<T, U>(__location, __args, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_S_fce6d<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_Strin_526b1::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_piecewise_construct_t_ref_tuple_S_5988b<T: Copy>(
    __location: *mut __hash_node<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args: usize,
    __args_3: allocator<
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const String16>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<
    __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    __Cr_construct_at_T_usize_T_piecewise_construct_t_ref_tuple_Strin_9c2f5::<T>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_usize_ref_T_T_43_a871b<T: Copy>(
    __location: *mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    __args: usize,
    __args_3: allocator<__hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    __args_4: shared_ptr<T, *mut T>,
) -> *mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>> {
    __Cr_construct_at_T_usize_T_T_35_4cb97::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_e1d4b<T: Copy>(
    __location: *mut __list_node<T>,
    __args: *mut __list_node_base<T>,
    __args_3: *mut __list_node_base<T>,
) -> *mut __list_node<T> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<T>>(__location, __list_node::<T>::__Cr_new_T_T_0facb(__args, __args_3))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_20271(
    __location: *mut __list_node<usize>,
    __args: *mut __list_node_base<usize>,
    __args_3: *mut __list_node_base<usize>,
) -> *mut __list_node<usize> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<usize>>(
        __location,
        __list_node::<usize>::__Cr_new_T_T_62763(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_debe1<T: Copy>(
    __location: *mut __map_const_iterator<
        __tree_const_iterator<
            __value_type<string, T>,
            *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        >,
    >,
) -> *mut __map_const_iterator<
    __tree_const_iterator<
        __value_type<string, T>,
        *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >,
> {
    __Cr_construct_at_T_T_35_d9053::<
        __map_const_iterator<
            __tree_const_iterator<
                __value_type<string, T>,
                *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
            >,
        >,
    >(
        __location,
        __map_const_iterator::<
            __tree_const_iterator<
                __value_type<string, T>,
                *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
            >,
        >::new(),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_8d4e3<T: Copy>(
    __location: *mut __Cr___tree_node_51565<T, T>,
    __args: allocator<__Cr___tree_node_51565<T, T>>,
    __args_3: T,
) -> *mut __Cr___tree_node_51565<T, T> {
    __Cr_construct_at_T_T_T_35_54ab9::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_01679<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, U>,
    __args: V,
    __args_3: U,
) -> *mut __Cr___tree_node_c55ed<T, U> {
    __Cr_construct_at_T_T_T_35_72585::<T, U, V, W>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_a3007<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, T>,
    __args: allocator<__Cr___tree_node_c55ed<T, T>>,
    __args_3: T,
) -> *mut __Cr___tree_node_c55ed<T, T> {
    __Cr_construct_at_T_T_T_35_49b9f::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_71945<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_51565<T, U>,
    __args: V,
    __args_3: U,
) -> *mut __Cr___tree_node_51565<T, U> {
    __Cr_construct_at_T_T_T_35_f0b05::<T, U, V, W>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_8b96b(
    __location: *mut __tree_node_1f21,
    __args: allocator<__tree_node_1f21>,
    __args_3: *const pair<string, string>,
) -> *mut __tree_node_1f21 {
    __Cr_construct_at_T_T_T_35_1b25b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_a0e8f<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_3: T,
    __args_4: U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_T_35_eebfd::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_ffeab<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_3: pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_35_1bd65::<T, U, V, W>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_6c587<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_3: *mut pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_35_da483::<T, U, V, W>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_ac841<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args_3: T,
    __args_4: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
> {
    __Cr_construct_at_T_T_T_T_35_bce13::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_1fa8b<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, u32>, pair<T, u32>>,
    __args: U,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, u32>, pair<T, u32>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_9c6ad::<T, U, V>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_T_T_i32_ref_T_43<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    __args: U,
    __args_3: i32,
    __args_4: T,
) -> *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>> {
    construct_at_T_T_i32_ref_T_35::<T, U, V>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_a74bf<T: Copy, U: Copy, V: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, i32>, pair<T, i32>>,
    __args: U,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, i32>, pair<T, i32>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_0c89d::<T, U, V>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at___tree_node___value_type_i32_i32_void_ptr_ptr<T: Copy, U: Copy>(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: T,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_39ed7<*mut i32>,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at___tree_node___value_type_i32_i32_void_ptr_ptr::<T, U>(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_41f59<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_3: T,
    __args_4: U,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_T_35_93153::<T, U, V, W>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_b287f<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, string>, pair<T, string>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_c6b3b::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_b2f89<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, unique_ptr_InstanceTypeTree>,
        pair<T, unique_ptr_InstanceTypeTree>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>>,
    >,
    __args_3: *mut pair<T, unique_ptr_InstanceTypeTree>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, unique_ptr_InstanceTypeTree>, pair<T, unique_ptr_InstanceTypeTree>> {
    __Cr_construct_at_T_T_T_35_7e975::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_2f5ed<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
        pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
            pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
        >,
    >,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<T, __Cr_vector_a38e9<U, allocator<U>>>,
    pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_e427b::<T, U>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_eea87<T: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>>,
    __args: allocator<__Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, u32>, pair<T, u32>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_97483::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_b492d<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>,
    __args: V,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_01b8f::<T, U, V, W>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_9c689<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>,
    __args: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, *mut U>, pair<T, *mut U>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_09b6b::<T, U>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_0f54b<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args_3: T,
    __args_4: *const U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_T_35_f5dbb::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_b7bed<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<T, U>,
    __args: V,
    __args_3: *const U,
) -> *mut __Cr___tree_node_c55ed<T, U> {
    __Cr_construct_at_T_T_T_35_1be3b::<T, U, V, W>(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_5eb2b<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args_3: T,
    __args_4: *mut U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_T_35_050eb::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_989d1<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_3: *mut pair<T, U>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_35_180cf::<T, U, V, W>(__location, __args, __args_3)
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_529a3<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<pair<string, i32>, Global<T>>,
        pair<pair<string, i32>, Global<T>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >,
    __args_3: *mut pair<pair<string, i32>, Global<T>>,
) -> *mut __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>> {
    __Cr_construct_at_T_T_T_35_3a9d9::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_string_ref_T_43_c5b8d<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args_3: *const string,
    __args_4: *mut T,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr_construct_at_T_T_string_ref_T_35_cf82d::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_string_ref_T_43_0cc61<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args_3: *mut string,
    __args_4: *mut T,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr_construct_at_T_T_string_ref_T_35_4a533::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__14855<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const string>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__8799d::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __construct_at_T_T_string_ref_Entry_ref_43<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, SelectorRegistry_Entry<T>>,
        pair<string, SelectorRegistry_Entry<T>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >,
    __args_3: *mut string,
    __args_4: *mut SelectorRegistry_Entry<T>,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, SelectorRegistry_Entry<T>>, pair<string, SelectorRegistry_Entry<T>>>
{
    construct_at_T_T_string_ref_Entry_ref_35::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__d1f75<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const string>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__e486d::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_b6e13<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args_3: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr_construct_at_T_T_T_35_83105::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__9c627<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut string>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_tuple_string_ref__fb3e1::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_93b09<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    __args: allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    __args_3: *mut pair<string, T>,
) -> *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>> {
    __Cr_construct_at_T_T_T_35_70181::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_56245<T: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
    __args: allocator<__Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>,
    __args_3: pair<u32, T>,
) -> *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>> {
    __Cr_construct_at_T_T_T_35_c72a1::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_43_cfe53<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __args: allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut T>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_piecewise_construct_t_ref_T_tuple_ref_35_1da83::<T, U>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at___tree_node_5033_ptr(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_Vector_const_u32_Tree_ptr,
        pair_const_Vector_const_u32_Tree_ptr,
    >,
    __args: *mut ZoneAllocator_2195,
    __args_3: base_Vector_02473<u32>,
    __args_4: *mut Tree,
) -> *mut __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr> {
    construct_at___tree_node_5033_ptr(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at_T_T_MachineRepresentation_ref_T_43<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args_3: MachineRepresentation,
    __args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    construct_at_MachineRepresentation_ref::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at___tree_node_3bdf_ptr<T: Copy, U: Copy>(
    __location: *mut __tree_node_3bdf,
    __args: *mut ZoneAllocator<__tree_node_3bdf>,
    __args_3: *mut T,
    __args_4: *mut U,
) -> *mut __tree_node_3bdf {
    construct_at___tree_node_3bdf_ptr::<T, U>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at___tree_node_084e_ptr<T: Copy>(
    __location: *mut __tree_node_084e,
    __args: *mut ZoneAllocator<__tree_node_084e>,
    __args_3: pair<InstructionOperand, *mut T>,
) -> *mut __tree_node_084e {
    construct_at___tree_node_084e_ptr::<T>(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_9a47b<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
    __args: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
    __args_3: *mut pair<T, ZoneVector<T>>,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>> {
    __Cr_construct_at_T_T_T_35_9aeb3::<T>(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_T_43_0a659<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>,
    __args: *mut ZoneAllocator<__Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>>>,
    __args_3: T,
    __args_4: U,
) -> *mut __Cr___tree_node_c55ed<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_T_35_44245::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_ebf5f<T: Copy, U: Copy>(
    __location: *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>,
    __args: allocator<__Cr___tree_node_51565<__value_type<T, U>, pair<T, U>>>,
    __args_3: *const pair<T, U>,
) -> *mut __Cr___tree_node_51565<__value_type<T, U>, pair<T, U>> {
    __Cr_construct_at_T_T_T_35_44b8b::<T, U>(__location, __args, __args_3)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __construct_at_T_T_piecewise_construct_t_ref_tuple_SourceId_re<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    >,
    __args: allocator<
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<
    __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
> {
    construct_at_T_T_piecewise_construct_t_ref_tuple_SourceId_re::<T>(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_37019<T: Copy>(
    __location: *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    __args: allocator<__Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    __args_3: *mut shared_ptr<T, *mut T>,
) -> *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>> {
    __Cr_construct_at_T_T_T_35_fa8a9::<T>(__location, __args, __args_3)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __construct_at___tree_node_SourceId_void_ptr_ptr(
    __location: *mut __Cr___tree_node_51565<SourceId, SourceId>,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __Cr___tree_node_51565<SourceId, SourceId> {
    construct_at___tree_node_SourceId_void_ptr_ptr(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_92a97<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<0>,
    __args_3: ElementOfImplCorpusType,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_T_35_d9053::<
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
    >(
        __location,
        __variant_detail___union_d70fb::<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >::new_in_place_index_t_0_T_726(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_52215<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<1>,
    __args_3: *const list_ff33,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_945a5::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_ed6f3<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<1>,
    __args_3: *mut list_ff33,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_14ba5::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_27011<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<2>,
    __args_3: *const list_tuple_i8,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_4a8c9::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_80c23<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<2>,
    __args_3: *mut list_tuple_i8,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_f6fb5::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_3_ref_T_43_28e39<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<3>,
    __args_3: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    construct_at_in_place_index_t_3::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_3_ref_T_43_97085<T: Copy>(
    __location: *mut __variant_detail___union_d70fb<
        0,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_c1de9<
            1,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_8360d<
                2,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
            >,
        >,
    >,
    __args: in_place_index_t<3>,
    __args_3: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __variant_detail___union_d70fb<
    0,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___union_c1de9<
        1,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___union_8360d<
            2,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
        >,
    >,
> {
    __Cr_construct_at_T_T_35_d9053::<
        __variant_detail___union_d70fb<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >,
    >(
        __location,
        __variant_detail___union_d70fb::<
            0,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___union_c1de9<
                1,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_8360d<
                    2,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                >,
            >,
        >::new_in_place_index_t_3(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at___union_1_0_monostate_959e_ptr(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t<0>,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_959e {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_959e>(
        __location,
        __union_1_0_monostate_959e::new_in_place_index_t_0_T_726(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_bce7f(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<0>,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(
        __location,
        __union_1_0_monostate_3ca4::new_in_place_index_t_0_monostate_ref_726(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_d31b3(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<1>,
    __args_3: usize,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(
        __location,
        __union_1_0_monostate_3ca4::new_in_place_index_t_1(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at___union_1_0_monostate_3ca4_ptr_in_place_index_t_4950d(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t<2>,
    __args_3: f64,
) -> *mut __union_1_0_monostate_3ca4 {
    __Cr_construct_at_T_T_35_d9053::<__union_1_0_monostate_3ca4>(
        __location,
        __union_1_0_monostate_3ca4::new_in_place_index_t_2(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_0_ref_T_43_cb09f<T: Copy, U: Copy>(
    __location: *mut __variant_detail___union_39f7b<0, T, U, 1, 2>,
    __args: in_place_index_t<0>,
    __args_3: T,
) -> *mut __variant_detail___union_39f7b<0, T, U, 1, 2> {
    __Cr_construct_at_T_T_35_d9053::<__variant_detail___union_39f7b<0, T, U, 1, 2>>(
        __location,
        __variant_detail___union_39f7b::<0, T, U, 1, 2>::__variant_detail_new_in_place_index_t_0_T_724_b10a5(
            __args, __args_3,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_1_ref_T_43_d0a7d<T: Copy, _Args1: Copy>(
    __location: *mut __variant_detail___union_39f7b<0, T, _Args1, 1, 2>,
    __args: in_place_index_t<1>,
    __args_3: _Args1,
) -> *mut __variant_detail___union_39f7b<0, T, _Args1, 1, 2> {
    __Cr_construct_at_T_T_35_d9053::<__variant_detail___union_39f7b<0, T, _Args1, 1, 2>>(
        __location,
        __variant_detail___union_39f7b::<0, T, _Args1, 1, 2>::new_in_place_index_t_1(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_c9425<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __args: *mut __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>> {
    __Cr_construct_at_T_T_35_d9439::<T>(__location, __args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_77b6f<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __args: *const __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    __Cr_construct_at_T_T_35_81dbb::<T>(__location, __args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_f6623<T: Copy>(
    __location: *mut __Cr_list_f801f<T, allocator<T>>,
    __args: *const __Cr_list_f801f<T, allocator<T>>,
) -> *mut __Cr_list_f801f<T, allocator<T>>
where
    __allocation_guard<allocator<__list_node<T>>, __list_node<T>>: rt::Destroy,
{
    __Cr_construct_at_T_T_35_9c61d::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_4294d<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: T,
    __args_3: U,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_T_155_a811d(__args, __args_3))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_7d0cf<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: T,
    __args_3: *mut U,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_T_155_eb143(__args, __args_3))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_c2451<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    __args: T,
    __args_3: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>(
        __location,
        pair::<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>::__Cr_new_T_T_155_97a3d(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_9f115<T: Copy>(
    __location: *mut pair<T, u32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, u32> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, u32>>(
        __location,
        pair::<T, u32>::__Cr_new_piecewise_construct_t_T_tuple_213_7c225(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_133c3<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: T,
    __args_3: U,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_T_141_d5787(__args, __args_3))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_3c81d<T: Copy>(
    __location: *mut pair<T, T>,
    __args: pair<T, T>,
) -> *mut pair<T, T> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, T>>(__location, pair::<T, T>::__Cr_new_T_177_7c4c9(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a06ab<T: Copy>(
    __location: *mut pair<T, i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, i32>>(
        __location,
        pair::<T, i32>::__Cr_new_piecewise_construct_t_T_tuple_213_38b11(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_T_T_43<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_39ed7<*mut U>,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(
        __location,
        pair::<T, U>::__Cr_new_piecewise_construct_t_T_T_213_099e1(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_ed505<T: Copy>(
    __location: *mut pair<T, i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, i32> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, i32>>(
        __location,
        pair::<T, i32>::__Cr_new_piecewise_construct_t_T_tuple_213_46ecd(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_15cc9<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: pair<T, U>,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_185_7fbb1(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_eea41<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_map_a2b55<i32, U, __Cr_less_755af<i32>, allocator<pair<i32, U>>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, __Cr_map_a2b55<i32, U, __Cr_less_755af<i32>, allocator<pair<i32, U>>>> {
    __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_24ec5::<T, U>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_74edd<T: Copy, U: Copy>(
    __location: *mut pair<T, shared_ptr<U, *mut U>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, shared_ptr<U, *mut U>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, shared_ptr<U, *mut U>>>(
        __location,
        pair::<T, shared_ptr<U, *mut U>>::__Cr_new_piecewise_construct_t_T_tuple_213_a8a3f(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_08a6b<T: Copy>(
    __location: *mut pair<T, string>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, string> {
    __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_ca89f::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d8aa9<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>(__location, pair::<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>::__Cr_new_piecewise_construct_t_T_tuple_213_8bff9(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_b7ca1<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    __args: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
) -> *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>(
        __location,
        pair::<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>::__Cr_new_T_185_3cff1(__args),
    )
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_ae6b5<T: Copy>(
    __location: *mut pair<T, unique_ptr_InstanceTypeTree>,
    __args: *mut pair<T, unique_ptr_InstanceTypeTree>,
) -> *mut pair<T, unique_ptr_InstanceTypeTree> {
    __Cr_construct_at_T_T_35_ebc25::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_a4859<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>(
        __location,
        pair::<T, __Cr_vector_a38e9<U, allocator<U>>>::__Cr_new_piecewise_construct_t_T_tuple_213_3d95d(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_d0fad<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    __args: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
) -> *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>(
        __location,
        pair::<T, __Cr_vector_a38e9<U, allocator<U>>>::__Cr_new_T_3764b(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_00307<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    __args: T,
    __args_3: *mut __Cr_vector_a38e9<U, allocator<U>>,
) -> *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>(
        __location,
        pair::<T, __Cr_vector_a38e9<U, allocator<U>>>::__Cr_new_T_T_155_30545(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_a505d<T: Copy, U: Copy>(
    __location: *mut pair<T, weak_ptr<U>>,
    __args: T,
    __args_3: shared_ptr<U, *mut U>,
) -> *mut pair<T, weak_ptr<U>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, weak_ptr<U>>>(
        __location,
        pair::<T, weak_ptr<U>>::__Cr_new_T_T_155_db26f(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_47321<T: Copy, U: Copy>(
    __location: *mut pair<T, weak_ptr<U>>,
    __args: *mut pair<T, weak_ptr<U>>,
) -> *mut pair<T, weak_ptr<U>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, weak_ptr<U>>>(__location, pair::<T, weak_ptr<U>>::__Cr_new_T_5e9f3(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_i32_ref_DoublyThreadedList_ed9f_ref_43(
    __location: *mut pair_const_i32_9ae8,
    __args: i32,
    __args_3: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
) -> *mut pair_const_i32_9ae8 {
    construct_at_T_i32_ref_DoublyThreadedList_ed9f_ref_35(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_ce8d5(
    __location: *mut pair_const_i32_9ae8,
    __args: *mut pair_const_i32_9ae8,
) -> *mut pair_const_i32_9ae8 {
    __Cr_construct_at_T_T_35_866c7(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_6de7b<
    T: Copy,
    U: Copy,
    const N: usize,
    const M: usize,
    const K: usize,
>(
    __location: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, base_SmallVector_fb147<U, N, M>> {
    __Cr_construct_at_T_piecewise_construct_t_T_tuple_35_0d1c7::<T, U, N, M, K>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_aca49<T: Copy>(
    __location: *mut pair<i32, Handle<T>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, Handle<T>> {
    __Cr_construct_at_T_T_35_d9053::<pair<i32, Handle<T>>>(
        __location,
        pair::<i32, Handle<T>>::new_piecewise_construct_t_tuple_i32_ref_tuple_213(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_8ec03<T: Copy, U: Copy>(
    __location: *mut pair<T, *mut U>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, *mut U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, *mut U>>(
        __location,
        pair::<T, *mut U>::__Cr_new_piecewise_construct_t_T_tuple_213_159f7(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_cfa29<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: *mut pair<T, U>,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_185_30cfb(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_70663<T: Copy, U: Copy>(
    __location: *mut pair<T, *mut U>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, *mut U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, *mut U>>(
        __location,
        pair::<T, *mut U>::__Cr_new_piecewise_construct_t_T_tuple_213_8ea4d(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_cf0cd<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: T,
    __args_3: *const U,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_T_141_c1d35(__args, __args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_49297<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __location: *mut pair<T, SnapshotTableKey<U, V, W>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, SnapshotTableKey<U, V, W>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, SnapshotTableKey<U, V, W>>>(
        __location,
        pair::<T, SnapshotTableKey<U, V, W>>::__Cr_new_piecewise_construct_t_T_tuple_213_a0afb(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_95ec7<T: Copy>(
    __location: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_i32_ref_tuple_35_5a5eb::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_b02df<T: Copy>(
    __location: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
    __args: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>,
) -> *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>> {
    __Cr_construct_at_T_T_35_231db::<T>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_i32_ref_ref_t_00235(
    __location: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_i32_ref_tuple_35_07e3b(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_0a227(
    __location: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
    __args: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>,
) -> *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets> {
    __Cr_construct_at_T_T_35_919d1(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_eecaf<T: Copy, U: Copy>(
    __location: *mut pair<*const T, *mut U>,
    __args: *mut T,
    __args_3: *mut U,
) -> *mut pair<*const T, *mut U> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const T, *mut U>>(
        __location,
        pair::<*const T, *mut U>::__Cr_new_T_T_155_13b7f(__args, __args_3),
    )
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_cfde7<T: Copy>(
    __location: *mut pair<pair<string, i32>, Global<T>>,
    __args: *mut pair<pair<string, i32>, Global<T>>,
) -> *mut pair<pair<string, i32>, Global<T>> {
    __Cr_construct_at_T_T_35_744b9::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_0715b<T: Copy>(
    __location: *mut pair<T, u32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, u32> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, u32>>(
        __location,
        pair::<T, u32>::__Cr_new_piecewise_construct_t_T_tuple_213_00487(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_string_ref_T_43_c50c9<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut string,
    __args_3: *mut T,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_string_ref_T_35_f2543::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_7b49b<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *const pair<string, T>,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_T_35_e30a9::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_string_ref_T_43_b4501<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *const string,
    __args_3: *mut T,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_string_ref_T_35_474d1::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_string_ref_T_43_6ad1d<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut string,
    __args_3: *mut T,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_string_ref_T_35_07c87::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_d2499(
    __location: *mut pair<string, string>,
    __args: *const pair<string, string>,
) -> *mut pair<string, string> {
    __Cr_construct_at_T_T_35_54f8f(__location, __args)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_df505<T: Copy>(
    __location: *mut pair<string, *const T>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, *const T> {
    __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_04fcd::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_i8_ptr_ref<_Args1: Copy>(
    __location: *mut pair<string, _Args1>,
    __args: *const i8,
    __args_3: *mut _Args1,
) -> *mut pair<string, _Args1> {
    construct_at_i8_ptr_ref::<_Args1>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_54e57(
    __location: *mut pair<string, i32>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, i32> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__cde09(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_b4997<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut pair<string, T>,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_T_35_81daf::<T>(__location, __args)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __construct_at_pair_const_string_Entry_ptr<T: Copy>(
    __location: *mut pair<string, SelectorRegistry_Entry<T>>,
    __args: *mut string,
    __args_3: *mut SelectorRegistry_Entry<T>,
) -> *mut pair<string, SelectorRegistry_Entry<T>> {
    construct_at_pair_const_string_Entry_ptr::<T>(__location, __args, __args_3)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_4e76b<T: Copy>(
    __location: *mut pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_optional_15d95<*mut Binding<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_46255::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_36d31(
    __location: *mut pair_const_string_pair_fn_fn,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut string>,
    __args_4: tuple_fn_ref_fn_ref,
) -> *mut pair_const_string_pair_fn_fn {
    __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__c38a5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_7fead(
    __location: *mut pair<string, string>,
    __args: *const pair<string, string>,
) -> *mut pair<string, string> {
    __Cr_construct_at_T_T_35_71bbf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_T_string_ref_string_ref_43(
    __location: *mut pair<string, string>,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut pair<string, string> {
    construct_at_T_string_ref_string_ref_35(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_string_view_r(
    __location: *mut pair<string, unique_ptr_MoveOnlyAny>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_view_ref_c4d50,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, unique_ptr_MoveOnlyAny> {
    construct_at_T_piecewise_construct_t_tuple_string_view_ref_t(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_742d9<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __args: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    __Cr_construct_at_T_T_35_39249::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_e37a7<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__5bd93::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_0b461<T: Copy>(
    __location: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_string_ref_tuple__cb685::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_55d8b<T: Copy>(
    __location: *mut pair<string, __Cr_vector_a38e9<T, allocator<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, __Cr_vector_a38e9<T, allocator<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_ref_tuple_string_ref_re_88cbf::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_string_ref_T_43_495d3<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *const string,
    __args_3: *const T,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_string_ref_T_35_8e5d5::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_ea8bf<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut pair<string, T>,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_T_35_d7bf5::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_string_ref_T_43_b9865<_Args1: Copy>(
    __location: *mut pair<string, _Args1>,
    __args: *const string,
    __args_3: *mut _Args1,
) -> *mut pair<string, _Args1> {
    __Cr_construct_at_T_string_ref_T_35_a468b::<_Args1>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_bc013<T: Copy>(
    __location: *mut pair<T, bool>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, bool> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, bool>>(
        __location,
        pair::<T, bool>::__Cr_new_piecewise_construct_t_T_tuple_213_9013b(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_801f7<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_vector_a38e9<U, allocator<U>>>>(
        __location,
        pair::<T, __Cr_vector_a38e9<U, allocator<U>>>::__Cr_new_piecewise_construct_t_T_tuple_213_ec685(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_u32_ref_ref_t(
    __location: *mut pair<u32, SmallVector_u8_8>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<u32, SmallVector_u8_8> {
    construct_at_T_piecewise_construct_t_tuple_u32_ref_tuple_35(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_52823<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
    __location: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
    __args: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
) -> *mut pair<T, base_SmallVector_fb147<U, N, M>> {
    __Cr_construct_at_T_T_35_4c233::<T, U, N, M, K>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_a01ff(
    __location: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
    __args: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
) -> *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo> {
    __Cr_construct_at_T_T_35_10cdf(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_u32_ref(
    __location: *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo>,
    __args: u32,
    __args_3: *mut Zone,
) -> *mut pair<u32, RegallocBlockInfo_RegallocLoopInfo> {
    __Cr_construct_at_T_T_35_d9053::<pair<u32, RegallocBlockInfo_RegallocLoopInfo>>(
        __location,
        pair::<u32, RegallocBlockInfo_RegallocLoopInfo>::new_u32_ref_Zone_ptr_ref_155(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_d5843<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(
        __location,
        pair::<T, U>::__Cr_new_piecewise_construct_t_T_tuple_213_b4523(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_07bbb<T: Copy>(
    __location: *mut pair<T, bool>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, bool> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, bool>>(
        __location,
        pair::<T, bool>::__Cr_new_piecewise_construct_t_T_tuple_213_94b91(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_88331<T: Copy>(
    __location: *mut pair<T, string>,
    __args: *mut pair<T, string>,
) -> *mut pair<T, string> {
    __Cr_construct_at_T_T_35_d8aa7::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_b6307<T: Copy, U: Copy>(
    __location: *mut pair<T, weak_ptr<U>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, weak_ptr<U>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, weak_ptr<U>>>(
        __location,
        pair::<T, weak_ptr<U>>::__Cr_new_piecewise_construct_t_T_tuple_213_479bb(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_e5583<T: Copy>(
    __location: *mut pair<T, usize>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, usize> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, usize>>(
        __location,
        pair::<T, usize>::__Cr_new_piecewise_construct_t_T_tuple_213_75809(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_3190f<T: Copy>(
    __location: *mut pair<T, usize>,
    __args: pair<T, usize>,
) -> *mut pair<T, usize> {
    __Cr_construct_at_T_T_35_2e41d::<T>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_pair_const_Vector_const_u32_Tree_ptr_ptr(
    __location: *mut pair_const_Vector_const_u32_Tree_ptr,
    __args: base_Vector_02473<u32>,
    __args_3: *mut Tree,
) -> *mut pair_const_Vector_const_u32_Tree_ptr {
    __Cr_construct_at_T_T_35_d9053::<pair_const_Vector_const_u32_Tree_ptr>(
        __location,
        pair_const_Vector_const_u32_Tree_ptr::new_Vector_u32_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Builtin_ref<T: Copy>(
    __location: *mut pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
    __args: Builtin,
    __args_3: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> *mut pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>> {
    construct_at_Builtin_ref::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_27009<T: Copy, U: Copy>(
    __location: *mut pair<T, U>,
    __args: *const T,
    __args_3: U,
) -> *mut pair<T, U> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, U>>(__location, pair::<T, U>::__Cr_new_T_T_155_d0c1f(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_T_T_i32_ref_43<T: Copy>(
    __location: *mut pair<T, usize>,
    __args: T,
    __args_3: i32,
) -> *mut pair<T, usize> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, usize>>(
        __location,
        pair::<T, usize>::__Cr_new_T_i32_ref_155_2f429(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_pair_1e97_ptr<T: Copy>(
    __location: *mut pair<InstructionOperand, *mut Assessment>,
    __args: pair<InstructionOperand, *mut T>,
) -> *mut pair<InstructionOperand, *mut Assessment> {
    __Cr_construct_at_T_T_35_d9053::<pair<InstructionOperand, *mut Assessment>>(
        __location,
        pair::<InstructionOperand, *mut Assessment>::__Cr_new_T_185_233ad::<T>(__args),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_dcccb<T: Copy, U: Copy>(
    __location: *mut pair<T, ZoneVector<U>>,
    __args: *mut pair<T, ZoneVector<U>>,
) -> *mut pair<T, ZoneVector<U>> {
    __Cr_construct_at_T_T_35_8190b::<T, U>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_AllocateOp_pt(
    __location: *mut pair<*const AllocateOp, *const AllocateOp>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *const AllocateOp>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const AllocateOp, *const AllocateOp> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const AllocateOp, *const AllocateOp>>(
        __location,
        pair::<*const AllocateOp, *const AllocateOp>::__Cr_new_piecewise_construct_t_T_tuple_213_e9e31(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_BlockIndex_re(
    __location: *mut pair_const_BlockIndex_035c,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut BlockIndex>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_BlockIndex_035c {
    __Cr_construct_at_T_T_35_d9053::<pair_const_BlockIndex_035c>(
        __location,
        pair_const_BlockIndex_035c::new_piecewise_construct_t_tuple_BlockIndex_ref_tupl(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_90ed1(
    __location: *mut pair_const_BlockIndex_035c,
    __args: *mut pair_const_BlockIndex_035c,
) -> *mut pair_const_BlockIndex_035c {
    __Cr_construct_at_T_T_35_8e901(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_18331<T: Copy, U: Copy>(
    __location: *mut pair<*const T, *const U>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const T, *const U> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const T, *const U>>(
        __location,
        pair::<*const T, *const U>::__Cr_new_piecewise_construct_t_T_tuple_213_d1295(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_OpIndex_ref_Zone_ptr_ref_43(
    __location: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    __args: OpIndex,
    __args_3: *mut Zone,
) -> *mut pair_const_OpIndex_ZoneVector_OpIndex {
    __Cr_construct_at_T_T_35_d9053::<pair_const_OpIndex_ZoneVector_OpIndex>(
        __location,
        pair_const_OpIndex_ZoneVector_OpIndex::new_OpIndex_ref_Zone_ptr_ref_155(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_54697<T: Copy, U: Copy>(
    __location: *mut pair<T, ZoneVector<*mut U>>,
    __args: T,
    __args_3: *mut ZoneVector<*mut U>,
) -> *mut pair<T, ZoneVector<*mut U>> {
    __Cr_construct_at_T_T_T_35_7838d::<T, U>(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_1f871(
    __location: *mut pair<OpIndex, BaseData>,
    __args: *mut pair<OpIndex, BaseData>,
) -> *mut pair<OpIndex, BaseData> {
    __Cr_construct_at_T_T_35_368fd(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_OpIndex_ref_BaseData_ref_43(
    __location: *mut pair<OpIndex, BaseData>,
    __args: OpIndex,
    __args_3: *mut BaseData,
) -> *mut pair<OpIndex, BaseData> {
    construct_at_OpIndex_ref(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_OpIndex_ref_r(
    __location: *mut pair<OpIndex, BlockIndex>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const OpIndex>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<OpIndex, BlockIndex> {
    __Cr_construct_at_T_T_35_d9053::<pair<OpIndex, BlockIndex>>(
        __location,
        pair::<OpIndex, BlockIndex>::new_piecewise_construct_t_tuple_OpIndex_ref_tuple_2(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_T_tuple_ref_43_f4d47<T: Copy>(
    __location: *mut pair<T, OpIndex>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const T>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<T, OpIndex> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, OpIndex>>(
        __location,
        pair::<T, OpIndex>::__Cr_new_piecewise_construct_t_T_tuple_213_63a9d(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_pair_const_NodeBase_ptr_NodeInfo_ptr(
    __location: *mut pair<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const NodeBase>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const NodeBase, MaglevGraphLabeller_NodeInfo> {
    __Cr_construct_at_T_T_35_d9053::<pair<*const NodeBase, MaglevGraphLabeller_NodeInfo>>(
        __location,
        pair::<*const NodeBase, MaglevGraphLabeller_NodeInfo>::new_piecewise_construct_t_tuple_NodeBase_ptr_ref_tu(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_SourceId_ref_<T: Copy>(
    __location: *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>> {
    construct_at_T_piecewise_construct_t_ref_tuple_SourceId_ref_::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__875b1<T: Copy>(
    __location: *mut pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_String16_ref_tupl_3c50f::<T>(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_piecewise_construct_t_ref_tuple_String16_ref__b5d57<T: Copy>(
    __location: *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const String16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>> {
    __Cr_construct_at_T_piecewise_construct_t_tuple_String16_ref_tupl_08827::<T>(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_T_T_mutrtcvoid_ref_43<T: Copy, U: Copy>(
    __location: *mut pair<*mut T, *mut U>,
    __args: *mut T,
    __args_3: *mut *mut rt::c_void,
) -> *mut pair<*mut T, *mut U> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut T, *mut U>>(
        __location,
        pair::<*mut T, *mut U>::new_T_mutrtcvoid_ref_155(__args, __args_3),
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_Scope_ptr_ref(
    __location: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut Scope>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut Scope, flat_hash_set_string_view_8258> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Scope, flat_hash_set_string_view_8258>>(
        __location,
        pair::<*mut Scope, flat_hash_set_string_view_8258>::new_piecewise_construct_t_tuple_Scope_ptr_ref_tuple(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_2bfa7(
    __location: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
    __args: *mut pair<*mut Scope, flat_hash_set_string_view_8258>,
) -> *mut pair<*mut Scope, flat_hash_set_string_view_8258> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Scope, flat_hash_set_string_view_8258>>(
        __location,
        pair::<*mut Scope, flat_hash_set_string_view_8258>::__Cr_new_T_ed393(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_a0aa7<T: Copy, U: Copy>(
    __location: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
    __args: *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
) -> *mut pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>> {
    __Cr_construct_at_T_T_35_d9053::<pair<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>(
        __location,
        pair::<T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>::__Cr_new_T_bfefb(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_09563<T: Copy>(
    __location: *mut pair<string, T>,
    __args: *mut pair<string, T>,
) -> *mut pair<string, T> {
    __Cr_construct_at_T_T_35_7bbb1::<T>(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_string_string_ptr<const N: usize, const M: usize>(
    __location: *mut pair<string, string>,
    __args: *const [i8; N],
    __args_3: *const [i8; M],
) -> *mut pair<string, string> {
    construct_at_pair_string_string_ptr::<N, M>(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_pair_ParallelWorkItem_MutablePage_ptr_ptr<T: Copy>(
    __location: *mut pair<ParallelWorkItem, *mut MutablePage>,
    __args: ParallelWorkItem,
    __args_3: *mut T,
) -> *mut pair<ParallelWorkItem, *mut MutablePage> {
    __Cr_construct_at_T_T_35_d9053::<pair<ParallelWorkItem, *mut MutablePage>>(
        __location,
        pair::<ParallelWorkItem, *mut MutablePage>::new_ParallelWorkItem_ref::<T>(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_pair_6e40_ptr<T: Copy, U: Copy>(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut T,
    __args_3: *mut U,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::__Cr_new_T_T_155_da54b::<T, U>(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_08219<_Tp: Copy>(__location: *mut _Tp, __args: *mut _Tp) -> *mut _Tp {
    __Cr_construct_at_T_T_35_5e0b1::<_Tp>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_bd54d(
    __location: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    __args: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
) -> *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    __Cr_construct_at_T_T_35_c00fb(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Block_ptr_ref(
    __location: *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>,
    __args: *mut Block,
    __args_3: *mut TurboshaftGraphBuildingInterface_BlockPhis,
) -> *mut pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis> {
    construct_at_Block_ptr_ref(__location, __args, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_BasicBlock_pt(
    __location: *mut pair_BasicBlock_ptr_MaybeSnapshot,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut BasicBlock>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_BasicBlock_ptr_MaybeSnapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_BasicBlock_ptr_MaybeSnapshot>(
        __location,
        pair_BasicBlock_ptr_MaybeSnapshot::__Cr_new_piecewise_construct_t_tuple_BasicBlock_ptr_ref__3128b(
            __args, __args_3, __args_4,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Abort_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Abort,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Abort_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AllocateElementsArray_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AllocateElementsArray,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AllocateElementsArray_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AllocationBlock_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AllocationBlock,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AllocationBlock_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ArgumentsElements_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ArgumentsElements,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ArgumentsElements_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ArgumentsLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ArgumentsLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ArgumentsLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssertInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssertInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssertInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssertPeeled_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssertPeeled,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssertPeeled_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssertRangeFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssertRangeFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssertRangeFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssertRangeInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssertRangeInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssertRangeInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssumeMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssumeMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssumeMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_AssumeType_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut AssumeType,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_AssumeType_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BigIntBinaryOperation_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BigIntBinaryOperation,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BigIntBinaryOperation_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BigIntCompare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BigIntCompare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BigIntCompare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BigIntNegate_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BigIntNegate,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BigIntNegate_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfFloat64Compare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfFloat64Compare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfFloat64Compare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfFloat64IsHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfFloat64IsHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfFloat64IsHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfFloat64IsUndefinedOrHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfFloat64IsUndefinedOrHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfFloat64IsUndefinedOrHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfFloat64ToBooleanTrue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfFloat64ToBooleanTrue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfFloat64ToBooleanTrue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfHoleyFloat64ToBooleanTrue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfHoleyFloat64ToBooleanTrue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfHoleyFloat64ToBooleanTrue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfInt32BitwiseAndNonZero_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfInt32BitwiseAndNonZero,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfInt32BitwiseAndNonZero_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfInt32Compare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfInt32Compare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfInt32Compare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfInt32ToBooleanTrue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfInt32ToBooleanTrue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfInt32ToBooleanTrue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfIntPtrToBooleanTrue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfIntPtrToBooleanTrue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfIntPtrToBooleanTrue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfJSReceiver_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfJSReceiver,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfJSReceiver_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfReferenceEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfReferenceEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfReferenceEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfRootConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfRootConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfRootConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfToBooleanTrue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfToBooleanTrue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfToBooleanTrue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfTypedArrayBounds_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfTypedArrayBounds,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfTypedArrayBounds_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfUint32Compare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfUint32Compare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfUint32Compare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfUndefinedOrNull_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfUndefinedOrNull,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfUndefinedOrNull_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BranchIfUndetectable_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BranchIfUndetectable,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BranchIfUndetectable_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BuiltinStringFromCharCode_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BuiltinStringFromCharCode,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BuiltinStringFromCharCode_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Call_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Call,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Call_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallBuiltin_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallBuiltin,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallBuiltin_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallForwardVarargs_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallForwardVarargs,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallForwardVarargs_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallKnownApiFunction_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallKnownApiFunction,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallKnownApiFunction_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallKnownBuiltin_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallKnownBuiltin,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallKnownBuiltin_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallKnownJSFunction_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallKnownJSFunction,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallKnownJSFunction_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallRuntime_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallRuntime,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallRuntime_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallSelf_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallSelf,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallSelf_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallWithArrayLike_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallWithArrayLike,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallWithArrayLike_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CallWithSpread_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CallWithSpread,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CallWithSpread_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeFloat64ToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeFloat64ToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeFloat64ToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeInt32ToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeInt32ToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeInt32ToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeInt32ToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeInt32ToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeInt32ToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeIntPtrToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeIntPtrToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeIntPtrToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeUint32ToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeUint32ToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeUint32ToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ChangeUint32ToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ChangeUint32ToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ChangeUint32ToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckCacheIndicesNotCleared_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckCacheIndicesNotCleared,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckCacheIndicesNotCleared_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckConstructResult_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckConstructResult,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckConstructResult_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckDerivedConstructResult_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckDerivedConstructResult,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckDerivedConstructResult_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckDetectableCallable_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckDetectableCallable,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckDetectableCallable_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckDynamicValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckDynamicValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckDynamicValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckFloat64IsSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckFloat64IsSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckFloat64IsSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckFloat64SameValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckFloat64SameValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckFloat64SameValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckHeapObject_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckHeapObject,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckHeapObject_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckHoleyFloat64IsSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckHoleyFloat64IsSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckHoleyFloat64IsSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckHoleyFloat64NotHoleOrUndefined_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckHoleyFloat64NotHoleOrUndefined,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckHoleyFloat64NotHoleOrUndefined_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckHomomorphicMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckHomomorphicMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckHomomorphicMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckInstanceType_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckInstanceType,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckInstanceType_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckInt32Condition_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckInt32Condition,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckInt32Condition_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckInt32IsSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckInt32IsSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckInt32IsSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckIntPtrIsSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckIntPtrIsSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckIntPtrIsSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckJSDataViewBounds_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckJSDataViewBounds,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckJSDataViewBounds_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckJSReceiverOrNullOrUndefined_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckJSReceiverOrNullOrUndefined,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckJSReceiverOrNullOrUndefined_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckMaglevType_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckMaglevType,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckMaglevType_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckMaps_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckMaps,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckMaps_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckMapsWithAlreadyLoadedMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckMapsWithAlreadyLoadedMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckMapsWithAlreadyLoadedMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckMapsWithMigration_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckMapsWithMigration,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckMapsWithMigration_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckMapsWithMigrationAndDeopt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckMapsWithMigrationAndDeopt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckMapsWithMigrationAndDeopt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckNotHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckNotHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckNotHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckNotUndefined_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckNotUndefined,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckNotUndefined_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckNumber_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckNumber,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckNumber_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckStringOrOddball_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckStringOrOddball,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckStringOrOddball_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckStringOrStringWrapper_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckStringOrStringWrapper,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckStringOrStringWrapper_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckSymbol_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckSymbol,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckSymbol_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckTypedArrayBounds_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckTypedArrayBounds,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckTypedArrayBounds_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckTypedArrayValid_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckTypedArrayValid,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckTypedArrayValid_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckUint32IsSmi_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckUint32IsSmi,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckUint32IsSmi_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckValueEqualsInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckValueEqualsInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckValueEqualsInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckValueEqualsString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckValueEqualsString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckValueEqualsString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedFloat64ToSmiSizedInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedFloat64ToSmiSizedInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedFloat64ToSmiSizedInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedFloat64ToUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedFloat64ToUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedFloat64ToUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedHoleyFloat64ToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedHoleyFloat64ToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedHoleyFloat64ToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedHoleyFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedHoleyFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedHoleyFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedHoleyFloat64ToSmiSizedInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedHoleyFloat64ToSmiSizedInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedHoleyFloat64ToSmiSizedInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedHoleyFloat64ToUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedHoleyFloat64ToUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedHoleyFloat64ToUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedInt32ToUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedInt32ToUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedInt32ToUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedIntPtrToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedIntPtrToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedIntPtrToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedIntPtrToUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedIntPtrToUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedIntPtrToUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedInternalizedString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedInternalizedString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedInternalizedString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedNumberOrOddballToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedNumberOrOddballToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedNumberOrOddballToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedNumberOrOddballToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedNumberOrOddballToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedNumberOrOddballToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedNumberOrOddballToUint8Clamped_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedNumberOrOddballToUint8Clamped,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedNumberOrOddballToUint8Clamped_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedNumberToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedNumberToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedNumberToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedNumberToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedNumberToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedNumberToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedObjectToIndex_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedObjectToIndex,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedObjectToIndex_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiDecrement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiDecrement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiDecrement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiIncrement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiIncrement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiIncrement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiSizedInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiSizedInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiSizedInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiTagFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiTagFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiTagFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiTagHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiTagHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiTagHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiTagInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiTagInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiTagInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiTagIntPtr_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiTagIntPtr,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiTagIntPtr_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiTagUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiTagUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiTagUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedSmiUntag_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedSmiUntag,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedSmiUntag_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckedUint32ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckedUint32ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckedUint32ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CheckpointedJump_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CheckpointedJump,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CheckpointedJump_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConsStringMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConsStringMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConsStringMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConstantGapMove_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConstantGapMove,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConstantGapMove_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Construct_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Construct,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Construct_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConstructForwardVarargs_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConstructForwardVarargs,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConstructForwardVarargs_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConstructWithSpread_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConstructWithSpread,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConstructWithSpread_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConvertHoleToUndefined_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConvertHoleToUndefined,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConvertHoleToUndefined_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ConvertReceiver_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ConvertReceiver,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ConvertReceiver_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateArrayLiteral_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateArrayLiteral,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateArrayLiteral_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateClosure_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateClosure,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateClosure_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateFastArrayElements_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateFastArrayElements,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateFastArrayElements_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateFunctionContext_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateFunctionContext,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateFunctionContext_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateObjectLiteral_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateObjectLiteral,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateObjectLiteral_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateRegExpLiteral_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateRegExpLiteral,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateRegExpLiteral_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateShallowArrayLiteral_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateShallowArrayLiteral,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateShallowArrayLiteral_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CreateShallowObjectLiteral_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut CreateShallowObjectLiteral,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_CreateShallowObjectLiteral_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Dead_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Dead,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Dead_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DeadValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut DeadValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_DeadValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DebugBreak_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut DebugBreak,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_DebugBreak_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DefineKeyedOwnGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut DefineKeyedOwnGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_DefineKeyedOwnGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DefineNamedOwnGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut DefineNamedOwnGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_DefineNamedOwnGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DeleteProperty_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut DeleteProperty,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_DeleteProperty_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Deopt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Deopt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Deopt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_EnsureWritableFastElements_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut EnsureWritableFastElements,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_EnsureWritableFastElements_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ExtendPropertiesBackingStore_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ExtendPropertiesBackingStore,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ExtendPropertiesBackingStore_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_FastCreateClosure_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut FastCreateClosure,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_FastCreateClosure_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Abs_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Abs,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Abs_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Add_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Add,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Add_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Compare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Compare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Compare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Constant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Constant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Constant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64CountLeadingZeros_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64CountLeadingZeros,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64CountLeadingZeros_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Divide_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Divide,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Divide_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Exponentiate_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Exponentiate,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Exponentiate_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Ieee754Binary_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Ieee754Binary,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Ieee754Binary_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Ieee754Unary_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Ieee754Unary,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Ieee754Unary_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Max_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Max,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Max_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Min_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Min,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Min_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Modulus_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Modulus,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Modulus_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Multiply_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Multiply,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Multiply_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Negate_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Negate,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Negate_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Round_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Round,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Round_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64RoundToFloat32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64RoundToFloat32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64RoundToFloat32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64SameValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64SameValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64SameValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64SpeculateSafeAdd_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64SpeculateSafeAdd,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64SpeculateSafeAdd_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Sqrt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Sqrt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Sqrt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64Subtract_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64Subtract,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64Subtract_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64ToBoolean_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64ToBoolean,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64ToBoolean_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64ToSilencedFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64ToSilencedFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64ToSilencedFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64ToString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64ToString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64ToString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64ToTagged_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64ToTagged,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64ToTagged_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Float64ToUint8Clamped_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Float64ToUint8Clamped,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Float64ToUint8Clamped_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ForInNext_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ForInNext,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ForInNext_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ForInPrepare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ForInPrepare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ForInPrepare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_FulfillPromise_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut FulfillPromise,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_FulfillPromise_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_FunctionEntryStackCheck_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut FunctionEntryStackCheck,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_FunctionEntryStackCheck_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GapMove_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GapMove,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GapMove_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GeneratorRestoreRegister_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GeneratorRestoreRegister,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GeneratorRestoreRegister_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GeneratorStore_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GeneratorStore,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GeneratorStore_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericAdd_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericAdd,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericAdd_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericBitwiseAnd_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericBitwiseAnd,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericBitwiseAnd_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericBitwiseNot_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericBitwiseNot,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericBitwiseNot_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericBitwiseOr_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericBitwiseOr,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericBitwiseOr_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericBitwiseXor_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericBitwiseXor,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericBitwiseXor_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericDecrement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericDecrement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericDecrement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericDivide_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericDivide,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericDivide_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericExponentiate_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericExponentiate,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericExponentiate_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericGreaterThan_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericGreaterThan,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericGreaterThan_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericGreaterThanOrEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericGreaterThanOrEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericGreaterThanOrEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericIncrement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericIncrement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericIncrement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericLessThan_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericLessThan,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericLessThan_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericLessThanOrEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericLessThanOrEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericLessThanOrEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericModulus_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericModulus,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericModulus_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericMultiply_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericMultiply,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericMultiply_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericNegate_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericNegate,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericNegate_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericShiftLeft_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericShiftLeft,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericShiftLeft_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericShiftRight_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericShiftRight,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericShiftRight_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericShiftRightLogical_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericShiftRightLogical,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericShiftRightLogical_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericStrictEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericStrictEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericStrictEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GenericSubtract_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GenericSubtract,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GenericSubtract_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GetContinuationPreservedEmbedderData_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GetContinuationPreservedEmbedderData,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GetContinuationPreservedEmbedderData_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GetIterator_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GetIterator,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GetIterator_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GetKeyedGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GetKeyedGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GetKeyedGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GetSecondReturnedValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GetSecondReturnedValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GetSecondReturnedValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_GetTemplateObject_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut GetTemplateObject,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_GetTemplateObject_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HandleNoHeapWritesInterrupt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HandleNoHeapWritesInterrupt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HandleNoHeapWritesInterrupt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HasInPrototypeChain_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HasInPrototypeChain,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HasInPrototypeChain_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HeapConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HeapConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HeapConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HoleyFloat64Constant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HoleyFloat64Constant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HoleyFloat64Constant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HoleyFloat64IsUndefinedOrHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HoleyFloat64IsUndefinedOrHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HoleyFloat64IsUndefinedOrHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_HoleyFloat64ToTagged_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut HoleyFloat64ToTagged,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_HoleyFloat64ToTagged_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Identity_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Identity,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Identity_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_InitialValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut InitialValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_InitialValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32AbsWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32AbsWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32AbsWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Add_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Add,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Add_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32AddWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32AddWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32AddWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32BitwiseAnd_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32BitwiseAnd,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32BitwiseAnd_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32BitwiseNot_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32BitwiseNot,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32BitwiseNot_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32BitwiseOr_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32BitwiseOr,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32BitwiseOr_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32BitwiseXor_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32BitwiseXor,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32BitwiseXor_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Compare_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Compare,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Compare_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Constant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Constant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Constant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32CountLeadingZeros_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32CountLeadingZeros,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32CountLeadingZeros_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Decrement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Decrement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Decrement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32DecrementWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32DecrementWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32DecrementWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Divide_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Divide,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Divide_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32DivideWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32DivideWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32DivideWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Increment_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Increment,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Increment_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32IncrementWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32IncrementWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32IncrementWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ModulusWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ModulusWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ModulusWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Multiply_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Multiply,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Multiply_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32MultiplyOverflownBits_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32MultiplyOverflownBits,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32MultiplyOverflownBits_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32MultiplyWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32MultiplyWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32MultiplyWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32NegateWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32NegateWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32NegateWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ShiftLeft_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ShiftLeft,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ShiftLeft_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ShiftRight_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ShiftRight,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ShiftRight_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ShiftRightLogical_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ShiftRightLogical,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ShiftRightLogical_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32Subtract_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32Subtract,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32Subtract_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32SubtractWithOverflow_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32SubtractWithOverflow,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32SubtractWithOverflow_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ToBoolean_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ToBoolean,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ToBoolean_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ToNumber_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ToNumber,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ToNumber_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ToString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ToString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ToString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Int32ToUint8Clamped_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Int32ToUint8Clamped,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Int32ToUint8Clamped_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_IntPtrConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut IntPtrConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_IntPtrConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_IntPtrToBoolean_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut IntPtrToBoolean,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_IntPtrToBoolean_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_IntPtrToNumber_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut IntPtrToNumber,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_IntPtrToNumber_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Jump_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Jump,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Jump_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_JumpLoop_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut JumpLoop,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_JumpLoop_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadContextSlot_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadContextSlot,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadContextSlot_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadContextSlotNoCells_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadContextSlotNoCells,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadContextSlotNoCells_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDataViewByteLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDataViewByteLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDataViewByteLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDataViewDataPointer_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDataViewDataPointer,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDataViewDataPointer_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDictionaryField_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDictionaryField,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDictionaryField_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDoubleConstantTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDoubleConstantTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDoubleConstantTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDoubleDataViewElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDoubleDataViewElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDoubleDataViewElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadDoubleTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadDoubleTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadDoubleTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadEnumCacheLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadEnumCacheLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadEnumCacheLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadFixedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadFixedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadFixedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadFixedDoubleArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadFixedDoubleArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadFixedDoubleArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadGlobal_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadGlobal,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadGlobal_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadHoleyFixedDoubleArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadHoleyFixedDoubleArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadHoleyFixedDoubleArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadInt32DataViewElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadInt32DataViewElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadInt32DataViewElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadNamedFromSuperGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadNamedFromSuperGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadNamedFromSuperGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadNamedGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadNamedGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadNamedGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadSignedIntConstantTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadSignedIntConstantTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadSignedIntConstantTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadSignedIntTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadSignedIntTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadSignedIntTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadTaggedField_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadTaggedField,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadTaggedField_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadTaggedFieldByFieldIndex_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadTaggedFieldByFieldIndex,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadTaggedFieldByFieldIndex_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadTypedArrayLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadTypedArrayLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadTypedArrayLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadUint32DataViewElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadUint32DataViewElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadUint32DataViewElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadUnsignedIntConstantTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadUnsignedIntConstantTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadUnsignedIntConstantTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LoadUnsignedIntTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LoadUnsignedIntTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LoadUnsignedIntTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_LogicalNot_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut LogicalNot,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_LogicalNot_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MajorGCForCompilerTesting_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut MajorGCForCompilerTesting,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_MajorGCForCompilerTesting_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MapPrototypeGet_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut MapPrototypeGet,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_MapPrototypeGet_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MapPrototypeGetInt32Key_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut MapPrototypeGetInt32Key,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_MapPrototypeGetInt32Key_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MaybeGrowFastElements_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut MaybeGrowFastElements,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_MaybeGrowFastElements_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MigrateMapIfNeeded_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut MigrateMapIfNeeded,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_MigrateMapIfNeeded_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_NewConsString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut NewConsString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_NewConsString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_NumberToString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut NumberToString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_NumberToString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ObjectIsArray_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ObjectIsArray,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ObjectIsArray_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ProcessWasmArgument_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ProcessWasmArgument,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ProcessWasmArgument_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ReduceInterruptBudgetForLoop_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ReduceInterruptBudgetForLoop,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ReduceInterruptBudgetForLoop_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ReduceInterruptBudgetForReturn_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ReduceInterruptBudgetForReturn,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ReduceInterruptBudgetForReturn_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_RegisterInput_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut RegisterInput,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_RegisterInput_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_RestLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut RestLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_RestLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Retain_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Retain,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Retain_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Return_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Return,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Return_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ReturnedValue_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ReturnedValue,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ReturnedValue_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_RootConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut RootConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_RootConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SetContinuationPreservedEmbedderData_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SetContinuationPreservedEmbedderData,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SetContinuationPreservedEmbedderData_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SetKeyedGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SetKeyedGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SetKeyedGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SetNamedGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SetNamedGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SetNamedGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SetPendingMessage_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SetPendingMessage,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SetPendingMessage_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SetPrototypeHas_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SetPrototypeHas,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SetPrototypeHas_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SmiConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SmiConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SmiConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SmiToString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut SmiToString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_SmiToString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreContextSlotWithWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreContextSlotWithWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreContextSlotWithWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreDoubleConstantTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreDoubleConstantTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreDoubleConstantTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreDoubleDataViewElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreDoubleDataViewElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreDoubleDataViewElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreDoubleTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreDoubleTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreDoubleTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFixedArrayElementNoWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFixedArrayElementNoWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFixedArrayElementNoWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFixedArrayElementWithWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFixedArrayElementWithWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFixedArrayElementWithWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFixedDoubleArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFixedDoubleArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFixedDoubleArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFixedDoubleArrayHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFixedDoubleArrayHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFixedDoubleArrayHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFixedHoleyDoubleArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFixedHoleyDoubleArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFixedHoleyDoubleArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreFloat64ContextCell_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreFloat64ContextCell,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreFloat64ContextCell_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreGlobal_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreGlobal,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreGlobal_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreInArrayLiteralGeneric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreInArrayLiteralGeneric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreInArrayLiteralGeneric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreInt32ContextCell_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreInt32ContextCell,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreInt32ContextCell_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreInt32DataViewElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreInt32DataViewElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreInt32DataViewElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreIntConstantTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreIntConstantTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreIntConstantTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreIntTypedArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreIntTypedArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreIntTypedArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreSmiContextCell_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreSmiContextCell,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreSmiContextCell_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreTaggedFieldNoWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreTaggedFieldNoWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreTaggedFieldNoWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreTaggedFieldWithWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreTaggedFieldWithWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreTaggedFieldWithWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StoreTrustedPointerFieldWithWriteBarrier_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StoreTrustedPointerFieldWithWriteBarrier,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StoreTrustedPointerFieldWithWriteBarrier_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringAt_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringAt,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringAt_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringConcat_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringConcat,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringConcat_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringIndexOf_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringIndexOf,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringIndexOf_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringLocaleCompareIntl_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringLocaleCompareIntl,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringLocaleCompareIntl_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringSlice_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringSlice,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringSlice_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_StringSubstring_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut StringSubstring,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_StringSubstring_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Switch_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Switch,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Switch_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TaggedCountLeadingZeros_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TaggedCountLeadingZeros,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TaggedCountLeadingZeros_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TaggedEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TaggedEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TaggedEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TaggedIndexConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TaggedIndexConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TaggedIndexConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TaggedNotEqual_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TaggedNotEqual,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TaggedNotEqual_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TestInstanceOf_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TestInstanceOf,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TestInstanceOf_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TestTypeOf_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TestTypeOf,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TestTypeOf_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TestUndetectable_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TestUndetectable,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TestUndetectable_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Throw_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Throw,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Throw_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ThrowIfNotCallable_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ThrowIfNotCallable,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ThrowIfNotCallable_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ThrowIfNotSuperConstructor_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ThrowIfNotSuperConstructor,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ThrowIfNotSuperConstructor_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ThrowReferenceErrorIfTdzHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ThrowReferenceErrorIfTdzHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ThrowReferenceErrorIfTdzHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ThrowSuperAlreadyCalledIfNotTdzHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ThrowSuperAlreadyCalledIfNotTdzHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ThrowSuperNotCalledIfTdzHole_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ThrowSuperNotCalledIfTdzHole,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ThrowSuperNotCalledIfTdzHole_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToBoolean_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToBoolean,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToBoolean_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToBooleanLogicalNot_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToBooleanLogicalNot,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToBooleanLogicalNot_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToName_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToName,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToName_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToNumberOrNumeric_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToNumberOrNumeric,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToNumberOrNumeric_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToObject_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToObject,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToObject_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_ToString_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut ToString,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_ToString_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TransitionAndStoreArrayElement_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TransitionAndStoreArrayElement,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TransitionAndStoreArrayElement_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TransitionElementsKind_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TransitionElementsKind,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TransitionElementsKind_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TransitionElementsKindOrCheckMap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TransitionElementsKindOrCheckMap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TransitionElementsKindOrCheckMap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Trap_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Trap,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Trap_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateCheckedNumberAsSafeIntToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateCheckedNumberAsSafeIntToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateCheckedNumberAsSafeIntToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateCheckedNumberOrOddballToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateCheckedNumberOrOddballToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateCheckedNumberOrOddballToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateFloat64AsSafeIntToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateFloat64AsSafeIntToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateFloat64AsSafeIntToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateHoleyFloat64AsSafeIntToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateHoleyFloat64AsSafeIntToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateHoleyFloat64AsSafeIntToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateHoleyFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateHoleyFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateHoleyFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateUint32ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateUint32ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateUint32ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateUnsafeNumberAsSafeIntToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateUnsafeNumberAsSafeIntToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateUnsafeNumberAsSafeIntToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TruncateUnsafeNumberOrOddballToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TruncateUnsafeNumberOrOddballToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TruncateUnsafeNumberOrOddballToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TrustedConstant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TrustedConstant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TrustedConstant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_TurbofanStaticAssert_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut TurbofanStaticAssert,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_TurbofanStaticAssert_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Uint32Constant_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Uint32Constant,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Uint32Constant_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Uint32ToNumber_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Uint32ToNumber,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Uint32ToNumber_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Uint32ToUint8Clamped_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut Uint32ToUint8Clamped,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_Uint32ToUint8Clamped_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeFloat64ToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeFloat64ToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeFloat64ToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeHoleyFloat64ToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeHoleyFloat64ToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeHoleyFloat64ToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeHoleyFloat64ToInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeHoleyFloat64ToInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeHoleyFloat64ToInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeInt32ToUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeInt32ToUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeInt32ToUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeNumberOrOddballToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeNumberOrOddballToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeNumberOrOddballToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeNumberOrOddballToHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeNumberOrOddballToHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeNumberOrOddballToHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeNumberToFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeNumberToFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeNumberToFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiTagFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiTagFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiTagFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiTagHoleyFloat64_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiTagHoleyFloat64,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiTagHoleyFloat64_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiTagInt32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiTagInt32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiTagInt32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiTagIntPtr_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiTagIntPtr,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiTagIntPtr_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiTagUint32_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiTagUint32,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiTagUint32_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnsafeSmiUntag_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnsafeSmiUntag,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnsafeSmiUntag_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnwrapStringWrapper_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UnwrapStringWrapper,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UnwrapStringWrapper_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UpdateJSArrayLength_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut UpdateJSArrayLength,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_UpdateJSArrayLength_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_VirtualObject_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut VirtualObject,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_VirtualObject_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_WeakMapPrototypeGet_ptr_ref(
    __location: *mut pair_NodeBase_ptr_Snapshot,
    __args: *mut WeakMapPrototypeGet,
    __args_3: SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
) -> *mut pair_NodeBase_ptr_Snapshot {
    __Cr_construct_at_T_T_35_d9053::<pair_NodeBase_ptr_Snapshot>(
        __location,
        pair_NodeBase_ptr_Snapshot::new_WeakMapPrototypeGet_ptr_ref(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_piecewise_construct_t_ref_tuple_Phi_ptr_ref_r(
    __location: *mut pair<*mut ValueNode, *mut ValueNode>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut Phi>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut ValueNode, *mut ValueNode> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut ValueNode, *mut ValueNode>>(
        __location,
        pair::<*mut ValueNode, *mut ValueNode>::new_piecewise_construct_t_tuple_Phi_ptr_ref_tuple_2(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_03d7d<T: Copy, U: Copy>(
    __location: *mut shared_ptr<T, U>,
    __args: shared_ptr<T, U>,
) -> *mut shared_ptr<T, U> {
    __Cr_construct_at_T_T_35_d9053::<shared_ptr<T, U>>(__location, shared_ptr::<T, U>::__Cr_new_T_d58d3(__args))
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_5f1db<T: Copy>(
    __location: *mut shared_ptr<T, *mut T>,
    __args: *mut shared_ptr<T, *mut T>,
) -> *mut shared_ptr<T, *mut T> {
    __Cr_construct_at_T_T_35_d9053::<shared_ptr<T, *mut T>>(
        __location,
        shared_ptr::<T, *mut T>::__Cr_new_T_8c1f9(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_4aae7<T: Copy>(
    __location: *mut shared_ptr<T, *mut T>,
) -> *mut shared_ptr<T, *mut T> {
    __Cr_construct_at_T_T_35_d9053::<shared_ptr<T, *mut T>>(__location, shared_ptr::<T, *mut T>::__Cr_new_2f63b())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_string_ptr_i8_ptr_ref_43_b15e7(
    __location: *mut string,
    __args: *mut i8,
) -> *mut string {
    construct_at_string_string_ptr_string_ptr_i8_ptr_allocator_i8_ref_35(__location, __args, rt::zeroed!(allocator<i8>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_string_ptr_i8_array_ref_43<const N: usize>(
    __location: *mut string,
    __args: *const [i8; N],
) -> *mut string {
    construct_at_string_string_ptr_string_ptr_i8_ptr_allocator_i8_ref_35(
        __location,
        __args as *const i8,
        rt::zeroed!(allocator<i8>),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_string_ptr_i8_ptr_ref_43_04af1(
    __location: *mut string,
    __args: *const i8,
) -> *mut string {
    construct_at_string_string_ptr_string_ptr_i8_ptr_allocator_i8_ref_35(__location, __args, rt::zeroed!(allocator<i8>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_string_ptr_string_view_ref_43(
    __location: *mut string,
    __args: basic_string_view<i8, char_traits_i8>,
) -> *mut string {
    construct_at_string_string_ptr_string_view_ref(__location, __args, rt::zeroed!(allocator<i8>))
}

#[inline]
pub unsafe fn __construct_at_string_string_string_ptr(__location: *mut string, __args: *mut string) -> *mut string {
    construct_at_string_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_b1741<T: Copy>(
    __location: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
    __args: *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
) -> *mut __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>> {
    __Cr_construct_at_T_T_35_0df2b::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_eb29f<T: Copy>(
    __location: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>(
        __location,
        __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_aef17<T: Copy>(
    __location: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>(
        __location,
        __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157(),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_0c375<T: Copy>(
    __location: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
    __args: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>,
) -> *mut __Cr_unique_ptr_80a71<[T; 0], *mut T> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_unique_ptr_80a71<[T; 0], *mut T>>(
        __location,
        __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_new_T_79e49(__args),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_105d5<T: Copy>(
    __location: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args: *mut T,
) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>(
        __location,
        __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_165(__args),
    )
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn __construct_at_unique_ptr_SetupGlobalTask_ptr<T: Copy>(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut T,
) -> *mut unique_ptr_SetupGlobalTask {
    __Cr_construct_at_T_T_35_d9053::<unique_ptr_SetupGlobalTask>(
        __location,
        unique_ptr_SetupGlobalTask::new_165(__args as *mut InspectorIsolateData_SetupGlobalTask),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_1e265<T: Copy>(
    __location: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) -> *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>> {
    __Cr_construct_at_T_T_35_c5f85::<T>(__location, __args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_0_ref_T_43_3edb1<_Args1: Copy, T: Copy>(
    __location: *mut __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>,
    __args: in_place_index_t<0>,
    __args_3: _Args1,
) -> *mut __Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_variant_38731<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>>(
        __location,
        __Cr_variant_38731::<_Args1, T, __variant_detail___union_39f7b<0, _Args1, T, 1, 2>>::new_in_place_index_t_0(
            __args, __args_3,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_1_ref_T_43_a61c3<T: Copy, _Args1: Copy>(
    __location: *mut __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>,
    __args: in_place_index_t<1>,
    __args_3: _Args1,
) -> *mut __Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_variant_38731<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>>(
        __location,
        __Cr_variant_38731::<T, _Args1, __variant_detail___union_39f7b<0, T, _Args1, 1, 2>>::new_in_place_index_t_1(
            __args, __args_3,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_0_ref_ElementOfImplCorpusTyp_dbdbd<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    __args: in_place_index_t<0>,
    __args_3: ElementOfImplCorpusType,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_construct_at_T_T_35_d9053::<
        __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >(
        __location,
        __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::new_in_place_index_t_0(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_1_ref_list_ff33_ref_43_e9a9d<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    __args: in_place_index_t<1>,
    __args_3: *mut list_ff33,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_1_list_ff33_ref_35_fea2f::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_2_ref_list_tuple_i8_ref_43_4c245<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    __args: in_place_index_t<2>,
    __args_3: *mut list_tuple_i8,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_construct_at_T_in_place_index_t_2_list_tuple_i8_ref_35_2cba7::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_in_place_index_t_3_ref_T_43_71765<T: Copy>(
    __location: *mut __Cr_variant_f03ad<
        ElementOfImplCorpusType,
        list_ff33,
        list_tuple_i8,
        __Cr_vector_a38e9<T, allocator<T>>,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___base_0c6d9<
                    1,
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_d70fb<
                        0,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_c1de9<
                            1,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_8360d<
                                2,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    __args: in_place_index_t<3>,
    __args_3: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_variant_f03ad<
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    __Cr_vector_a38e9<T, allocator<T>>,
    __variant_detail___copy_assignment_c92f9<
        __variant_detail___traits_3951b<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
        >,
        __variant_detail___copy_constructor_f4995<
            __variant_detail___traits_3951b<
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
            >,
            __variant_detail___base_0c6d9<
                1,
                ElementOfImplCorpusType,
                list_ff33,
                list_tuple_i8,
                __Cr_vector_a38e9<T, allocator<T>>,
                __variant_detail___union_d70fb<
                    0,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                    __variant_detail___union_c1de9<
                        1,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_8360d<
                            2,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                        >,
                    >,
                >,
            >,
        >,
    >,
> {
    __Cr_construct_at_T_T_35_d9053::<
        __Cr_variant_f03ad<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >(
        __location,
        __Cr_variant_f03ad::<
            ElementOfImplCorpusType,
            list_ff33,
            list_tuple_i8,
            __Cr_vector_a38e9<T, allocator<T>>,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<
                    ElementOfImplCorpusType,
                    list_ff33,
                    list_tuple_i8,
                    __Cr_vector_a38e9<T, allocator<T>>,
                >,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                    >,
                    __variant_detail___base_0c6d9<
                        1,
                        ElementOfImplCorpusType,
                        list_ff33,
                        list_tuple_i8,
                        __Cr_vector_a38e9<T, allocator<T>>,
                        __variant_detail___union_d70fb<
                            0,
                            list_ff33,
                            list_tuple_i8,
                            __Cr_vector_a38e9<T, allocator<T>>,
                            __variant_detail___union_c1de9<
                                1,
                                list_ff33,
                                list_tuple_i8,
                                __Cr_vector_a38e9<T, allocator<T>>,
                                __variant_detail___union_8360d<
                                    2,
                                    list_tuple_i8,
                                    __Cr_vector_a38e9<T, allocator<T>>,
                                    __variant_detail___union_79a2d<3, __Cr_vector_a38e9<T, allocator<T>>, 4>,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::new_in_place_index_t_3(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_928a3<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_construct_at_T_T_35_c5733::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_0f5c5<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    __Cr_construct_at_T_T_35_f990d::<T>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_91163<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_vector_a38e9<T, allocator<T>>>(
        __location,
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(__args),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_fa047<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: *const T,
    __args_3: *const T,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_construct_at_T_T_T_35_67ead::<T>(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_34b7f<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>> {
    __Cr_construct_at_T_T_35_d9053::<__Cr_vector_a38e9<T, allocator<T>>>(
        __location,
        __Cr_vector_a38e9::<T, allocator<T>>::new(),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_T_43_e36c3<T: Copy>(
    __location: *mut __Cr_vector_a38e9<T, allocator<T>>,
    __args: __wrap_iter<*const T>,
    __args_3: __wrap_iter<*const T>,
) -> *mut __Cr_vector_a38e9<T, allocator<T>>
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_construct_at_T_T_T_35_40ef5::<T>(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_24a75<T: Copy>(
    __location: *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
    __args: OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
) -> *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>> {
    __Cr_construct_at_T_T_35_d9053::<OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>>(
        __location,
        OnceAction_IgnoreIncomingArguments::<ReturnAction_OnceImpl<T, T>>::new(__args),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at_InstantiationInfo_ptr_string_ref_fn_ref_fn_ref_<T: Copy, U: Copy>(
    __location: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator<U>)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo<U>)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U> {
    construct_at_InstantiationInfo_ptr_string_ref_fn_ref_fn_ref_::<T, U>(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at_InstantiationInfo_ptr_InstantiationInfo_ref_43<T: Copy, U: Copy>(
    __location: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    __args: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
) -> *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U> {
    construct_at_InstantiationInfo_ptr_InstantiationInfo_ref_35::<T, U>(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_16b49(__location: *mut u32) -> *mut u32 {
    __Cr_construct_at_T_T_35_d9053::<u32>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_u8_ptr(__location: *mut u8, __args: i8) -> *mut u8 {
    __Cr_construct_at_T_T_35_d9053::<u8>(__location, __args as u8)
}

#[inline]
pub unsafe fn __Cr___construct_at_T_43_b0a81(__location: *mut u8) -> *mut u8 {
    __Cr_construct_at_T_T_35_d9053::<u8>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_u32_ptr(__location: *mut u32, __args: i32) -> *mut u32 {
    __Cr_construct_at_T_T_35_d9053::<u32>(__location, __args as u32)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_b8135<T: Copy>(
    __location: *mut Global<T>,
    __args: *mut Global<T>,
) -> *mut Global<T> {
    __Cr_construct_at_T_T_35_0f8b3::<T>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_Isolate_ptr_ref_T_43<T: Copy>(
    __location: *mut Global<T>,
    __args: *mut Isolate,
    __args_3: Local<T>,
) -> *mut Global<T> {
    __Cr_construct_at_T_T_35_d9053::<Global<T>>(__location, Global::<T>::new_Isolate_ptr_T_367(__args, __args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MicrotasksScope_ptr(
    __location: *mut MicrotasksScope,
    __args: *mut Isolate,
    __args_3: *mut MicrotaskQueue,
    __args_4: MicrotasksScope_Type,
) -> *mut MicrotasksScope {
    construct_at_MicrotasksScope_c4ba(
        __location,
        __args,
        __args_3 as *mut crate::include::v8_microtask_queue::MicrotaskQueue,
        __args_4,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_DiscriminatedUnion_f0d8_ptr<_Args0: Copy, const N: usize>(
    __location: *mut DiscriminatedUnion_f0d8,
    __args: _Args0,
) -> *mut DiscriminatedUnion_f0d8 {
    construct_at_DiscriminatedUnion_f0d8_ptr::<_Args0, N>(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MutexGuard_ptr(
    __location: *mut LockGuard<Mutex>,
    __args: *mut Mutex,
) -> *mut LockGuard<Mutex> {
    __Cr_construct_at_T_T_35_d9053::<LockGuard<Mutex>>(__location, LockGuard::<Mutex>::new(__args))
}

#[inline]
pub unsafe fn __construct_at_37c0(
    __location: *mut OS_SharedLibraryAddress,
    __args: *const [i8; 128],
    __args_3: *mut usize,
    __args_4: *const usize,
) -> *mut OS_SharedLibraryAddress {
    construct_at_f871(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4817(
    __location: *mut OS_SharedLibraryAddress,
    __args: *mut OS_SharedLibraryAddress,
) -> *mut OS_SharedLibraryAddress {
    construct_at_ff99(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Chunk_ptr_T_usize_ref_usize_ref_43<T: Copy>(
    __location: *mut ChunkedStream_Chunk<T>,
    __args: *const T,
    __args_3: usize,
    __args_4: usize,
) -> *mut ChunkedStream_Chunk<T> {
    __Cr_construct_at_T_T_35_d9053::<ChunkedStream_Chunk<T>>(
        __location,
        ChunkedStream_Chunk::<T>::new_T(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_Chunk_ptr_Chunk_ref_43_cfd8b<T: Copy>(
    __location: *mut ChunkedStream_Chunk<T>,
    __args: *mut ChunkedStream_Chunk<T>,
) -> *mut ChunkedStream_Chunk<T> {
    __Cr_construct_at_T_T_35_d9053::<ChunkedStream_Chunk<T>>(__location, ChunkedStream_Chunk::<T>::new(__args))
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __Cr___construct_at_Chunk_ptr_Chunk_ref_43_beebb<T: Copy>(
    __location: *mut Collector_Chunk<T>,
    __args: *mut Collector_Chunk<T>,
) -> *mut Collector_Chunk<T> {
    construct_at_Chunk_ptr::<T>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CoverageBlock_ptr(
    __location: *mut CoverageBlock,
    __args: i32,
    __args_3: i32,
    __args_4: u32,
) -> *mut CoverageBlock {
    __Cr_construct_at_T_T_35_d9053::<CoverageBlock>(__location, CoverageBlock::new_i32(__args, __args_3, __args_4))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_CoverageScript_ptr(
    __location: *mut CoverageScript,
    __args: Handle<Script>,
) -> *mut CoverageScript {
    __Cr_construct_at_T_T_35_d9053::<CoverageScript>(__location, CoverageScript::new(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnresolvedForwardRef_ptr<T: Copy>(
    __location: *mut Deserializer_UnresolvedForwardRef<T>,
    __args: Handle<HeapObject>,
    __args_3: i32,
    __args_4: Deserializer_ReferenceDescriptor<T>,
) -> *mut Deserializer_UnresolvedForwardRef<T> {
    __Cr_construct_at_T_T_35_d9053::<Deserializer_UnresolvedForwardRef<T>>(
        __location,
        Deserializer_UnresolvedForwardRef::<T>::new(__args, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_43_dfd7d<T: Copy>(
    __location: *mut DirectHandleUnchecked<T>,
) -> *mut DirectHandleUnchecked<T> {
    __Cr_construct_at_T_T_35_d9053::<DirectHandleUnchecked<T>>(__location, DirectHandleUnchecked::<T>::new())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_T_Isolate_ptr_ref_43<T: Copy>(
    __location: *mut Handle<T>,
    __args: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    __args_3: *mut crate::src::execution::isolate::Isolate,
) -> *mut Handle<T> {
    __Cr_construct_at_T_T_35_d9053::<Handle<T>>(
        __location,
        Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_JsonContinuation_ptr<T: Copy>(
    __location: *mut JsonParser_JsonContinuation<T>,
    __args: *mut JsonParser_JsonContinuation<T>,
) -> *mut JsonParser_JsonContinuation<T> {
    __Cr_construct_at_T_T_35_d9053::<JsonParser_JsonContinuation<T>>(
        __location,
        JsonParser_JsonContinuation::<T>::new(__args),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_T_43_d172d<T: Copy>(__location: *mut LocalUnchecked<T>) -> *mut LocalUnchecked<T> {
    __Cr_construct_at_T_T_35_d9053::<LocalUnchecked<T>>(__location, LocalUnchecked::<T>::new())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MainAllocator_ptr_Heap_ptr_ref_T_InGCTag_ref_43<T: Copy>(
    __location: *mut MainAllocator,
    __args: *mut Heap,
    __args_3: *mut T,
    __args_4: MainAllocator_InGCTag,
) -> *mut MainAllocator {
    construct_at_MainAllocator_MainAllocator_ptr(__location, __args, __args_3 as *mut SpaceWithLinearArea, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_MainAllocator_ptr_LocalHeap_ptr_ref_T_StrongAli<T: Copy>(
    __location: *mut MainAllocator,
    __args: *mut LocalHeap,
    __args_3: *mut T,
    __args_4: StrongAlias<IsNewGenerationTag, bool>,
) -> *mut MainAllocator {
    construct_at_MainAllocator_MainAllocator_ptr_LocalHeap_ptr(
        __location,
        __args,
        __args_3 as *mut SpaceWithLinearArea,
        __args_4,
        std::ptr::null_mut::<LinearAllocationArea>(),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BlockState_ptr<T: Copy>(
    __location: *mut ParserBase_BlockState<T>,
    __args: *mut *mut crate::src::ast::scopes::Scope,
    __args_3: *mut crate::src::ast::scopes::Scope,
) -> *mut ParserBase_BlockState<T> {
    __Cr_construct_at_T_T_35_d9053::<ParserBase_BlockState<T>>(
        __location,
        ParserBase_BlockState::<T>::new_Scope_ptr_ptr(__args, __args_3),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __construct_at_PersistentHandlesScope_ptr(
    __location: *mut PersistentHandlesScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    construct_at_03cf(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Position_ptr(__location: *mut Position, __args: *mut ProfileNode) -> *mut Position {
    __Cr_construct_at_T_T_35_d9053::<Position>(__location, Position::new(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Zone_ptr_ref<T: Copy>(
    __location: *mut RecyclingZoneAllocator<T>,
    __args: *mut Zone,
) -> *mut RecyclingZoneAllocator<T> {
    __Cr_construct_at_T_T_35_d9053::<RecyclingZoneAllocator<T>>(__location, RecyclingZoneAllocator::<T>::new(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_RwxMemoryWriteScope_ptr<const N: usize>(
    __location: *mut RwxMemoryWriteScope,
    __args: *const [i8; N],
) -> *mut RwxMemoryWriteScope {
    __Cr_construct_at_T_T_35_d9053::<RwxMemoryWriteScope>(__location, RwxMemoryWriteScope::new(__args as *const i8))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_Tagged_ea67_ptr<T: Copy>(
    __location: *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
    __args: internal_Tagged_c3d49<T, Tagged_HeapObject>,
) -> *mut internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject> {
    __Cr_construct_at_T_T_35_d9053::<internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>>(
        __location,
        internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<T>(__args),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_UnparkedScope_ptr(
    __location: *mut UnparkedScope,
    __args: *mut LocalHeap,
) -> *mut UnparkedScope {
    __Cr_construct_at_T_T_35_d9053::<UnparkedScope>(__location, UnparkedScope::new(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_Isolate_ptr_ref_43<const N: u16>(
    __location: *mut VMState<N>,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut VMState<N> {
    __Cr_construct_at_T_T_35_d9053::<VMState<N>>(__location, VMState::<N>::new(__args))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_T_i32_ref_Zone_ptr_ref_43<T: Copy>(
    __location: *mut ZoneList<T>,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut ZoneList<T> {
    __Cr_construct_at_T_T_35_d9053::<ZoneList<T>>(__location, ZoneList::<T>::new_i32(__args, __args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr<T: Copy, U: Copy>(
    __location: *mut SnapshotTable_SnapshotData<T, U>,
    __args: *mut SnapshotTable_SnapshotData<T, U>,
    __args_3: usize,
) -> *mut SnapshotTable_SnapshotData<T, U> {
    __Cr_construct_at_T_T_35_d9053::<SnapshotTable_SnapshotData<T, U>>(
        __location,
        SnapshotTable_SnapshotData::<T, U>::new(__args, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_Type_ptr_T_43_6e637<const N: usize>(
    __location: *mut Type,
    __args: *mut FloatType<N>,
) -> *mut Type {
    __Cr_construct_at_T_T_35_d9053::<Type>(__location, (*__args).base)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_Type_ptr_T_43_4e191<const N: usize>(
    __location: *mut Type,
    __args: *mut WordType<N>,
) -> *mut Type {
    __Cr_construct_at_T_T_35_d9053::<Type>(__location, (*__args).base)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_SpillSlotInfo_ptr(
    __location: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __args: i32,
    __args_3: u32,
    __args_4: bool,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __Cr_construct_at_T_T_35_d9053::<StraightForwardRegisterAllocator_SpillSlotInfo>(
        __location,
        StraightForwardRegisterAllocator_SpillSlotInfo::new(__args as u32, __args_3, __args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_c55db(
    __location: *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __args: *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
    __args_3: i32,
) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
    __Cr_construct_at_T_T_35_d9053::<SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>(
        __location,
        SubgraphBase_Label::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::new_T_i32::<
            Subgraph_MaglevGraphBuilder,
        >(__args as *mut SubgraphBase_3fd1, __args_3),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___construct_at_Label_ptr_MaglevSubGraphBuilder_ptr_ref_i32_ref_31b2b(
    __location: *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __args: *mut MaglevGraphBuilder_MaglevSubGraphBuilder,
    __args_3: i32,
    __args_4: std__initializer_list_Variable_ptr_efc17,
) -> *mut SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder> {
    __Cr_construct_at_T_T_35_d9053::<SubgraphBase_Label<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>>(__location, SubgraphBase_Label::<MaglevGraphBuilder_MaglevSubGraphBuilder, MaglevGraphBuilder>::new_T_i32_initializer_list_Variable_ptr::<Subgraph_MaglevGraphBuilder>(__args as *mut SubgraphBase_3fd1, __args_3, __args_4))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_BFEntry_ptr<T: Copy>(
    __location: *mut FilterGroupsCompileVisitor_BFEntry,
    __args: *mut T,
) -> *mut FilterGroupsCompileVisitor_BFEntry {
    __Cr_construct_at_T_T_35_d9053::<FilterGroupsCompileVisitor_BFEntry>(
        __location,
        FilterGroupsCompileVisitor_BFEntry::new(__args as *mut Tree),
    )
}

#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_5e1af<T: Copy, U: Copy>(
    __location: *mut *mut T,
    __args: *mut U,
) -> *mut *mut T {
    __Cr_construct_at_T_T_35_6a03d::<T, U>(__location, __args)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __construct_at_Instruction_ptr(
    __location: *mut Instruction,
    __args: *mut Instruction,
) -> *mut Instruction {
    construct_at_Instruction_ptr(__location, __args)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_911bf<T: Copy>(
    __location: *mut Stack<T>,
    __args: *const Stack<T>,
) -> *mut Stack<T>
where
    __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>:
        rt::Destroy,
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    __Cr_construct_at_T_T_35_ac407::<T>(__location, __args)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___construct_at_T_T_43_85fed<T: Copy>(
    __location: *mut Stack<T>,
    __args: *mut Stack<T>,
) -> *mut Stack<T> {
    __Cr_construct_at_T_T_35_25735::<T>(__location, __args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_EntryBuilder_ptr(
    __location: *mut DebugSideTableBuilder_EntryBuilder,
    __args: i32,
    __args_3: i32,
    __args_4: *mut __Cr_vector_Value_ee7f6,
) -> *mut DebugSideTableBuilder_EntryBuilder {
    construct_at_EntryBuilder_ptr(__location, __args, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_WasmTag_ptr(
    __location: *mut WasmTag,
    __args: *const Signature<ValueType>,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    __Cr_construct_at_T_T_35_d9053::<WasmTag>(__location, WasmTag::new(__args, __args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_WasmWrapperHandle_ptr(
    __location: *mut WasmWrapperHandle,
    __args: usize,
    __args_3: usize,
) -> *mut WasmWrapperHandle {
    construct_at_972b(__location, __args, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_01f2f<T: Copy>(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    __Cr_construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_4a7ab::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_15f17<T: Copy>(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    __Cr_construct_at_DefaultJobState_ptr_DefaultPlatform_ptr_ref_uni_c1e11::<T>(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __construct_at_String16_ptr<const N: usize>(
    __location: *mut String16,
    __args: *const [i8; N],
) -> *mut String16 {
    construct_at_String16_String16_ptr_String16_ptr_i8_ptr_35(__location, __args as *const i8)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_Payload(__loc: *mut Payload) { Payload::dtor(__loc); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_f7edd<T: Copy>(__loc: *mut BasicPersistent<T, StrongPersistentPolicy>) {
    BasicPersistent::<T, StrongPersistentPolicy>::internal_dtor_5e6fd(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_5f13d<T: Copy>(__loc: *mut BasicPersistent<T, WeakPersistentPolicy>) {
    BasicPersistent::<T, WeakPersistentPolicy>::internal_dtor_04591(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_c4af1<T: Copy>(__loc: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>) {
    DictionaryEntry::<__Cr_vector_a38e9<T, allocator<T>>>::internal_dtor_bced5(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_5bb27<T: Copy, U: Copy>(__loc: *mut __hash_node<T, U>) {
    __hash_node::<T, U>::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_6f259<T: Copy>(__loc: *mut __list_node<T>) { __list_node::<T>::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_2bb2f<T: Copy>(__loc: *mut __Cr_list_f801f<T, allocator<T>>) {
    __Cr_list_f801f::<T, allocator<T>>::__Cr_dtor_abdb5(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_b3c31<T: Copy, U: Copy>(__loc: *mut pair<T, Global<U>>) {
    pair::<T, Global<U>>::__Cr_dtor_b03bf(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_d9b1b<T: Copy>(__loc: *mut pair<T, __Cr_unique_ptr_Task_abff1>) {
    pair::<T, __Cr_unique_ptr_Task_abff1>::__Cr_dtor_23b77(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_5c081<T: Copy, U: Copy>(__loc: *mut pair<T, shared_ptr<U, *mut U>>) {
    pair::<T, shared_ptr<U, *mut U>>::__Cr_dtor_b382b(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_bd15d<T: Copy>(__loc: *mut pair<T, string>) {
    pair::<T, string>::__Cr_dtor_8fd1f(__loc);
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_5edf1<T: Copy>(__loc: *mut pair<T, unique_ptr_InstanceTypeTree>) {
    pair::<T, unique_ptr_InstanceTypeTree>::__Cr_dtor_d1401(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_e1303<T: Copy, U: Copy>(__loc: *mut pair<T, __Cr_vector_a38e9<U, allocator<U>>>) {
    pair::<T, __Cr_vector_a38e9<U, allocator<U>>>::__Cr_dtor_8cf73(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_89ad5<T: Copy, U: Copy>(__loc: *mut pair<T, weak_ptr<U>>) {
    pair::<T, weak_ptr<U>>::__Cr_dtor_ed655(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_45c5b<T: Copy, U: Copy, const N: usize, const M: usize>(
    __loc: *mut pair<T, base_SmallVector_fb147<U, N, M>>,
) {
    pair::<T, base_SmallVector_fb147<U, N, M>>::__Cr_dtor_2b49d(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_5f2f3<T: Copy>(__loc: *mut pair<i32, ParallelMoveResolver_GapMoveTargets<T>>) {
    pair::<i32, ParallelMoveResolver_GapMoveTargets<T>>::__Cr_dtor_4ee1f(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_0147b(__loc: *mut pair<i32, ParallelMoveResolver_Register_1_GapMoveTargets>) {
    pair::<i32, ParallelMoveResolver_Register_1_GapMoveTargets>::__Cr_dtor_dea81(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_42137(__loc: *mut pair<i32, String16>) {
    pair::<i32, String16>::__Cr_dtor_547fd(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_629db<T: Copy>(__loc: *mut pair<pair<i32, String16>, T>) {
    pair::<pair<i32, String16>, T>::__Cr_dtor_7f1ab(__loc);
}

#[cfg(feature = "shell")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_46b2f<T: Copy>(__loc: *mut pair<pair<string, i32>, Global<T>>) {
    pair::<pair<string, i32>, Global<T>>::__Cr_dtor_1d89d(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_a8363<T: Copy>(__loc: *mut pair<string, T>) {
    pair::<string, T>::__Cr_dtor_aa801(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_7a2c9(__loc: *mut pair<string, Value>) {
    pair::<string, Value>::__Cr_dtor_5a50b(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_74923(__loc: *mut pair<string, string>) {
    pair::<string, string>::__Cr_dtor_2e9b7(__loc);
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __destroy_at_pair_const_string_Entry_ptr<T: Copy>(__loc: *mut pair<string, SelectorRegistry_Entry<T>>) {
    pair::<string, SelectorRegistry_Entry<T>>::__Cr_dtor_cd9e1(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_9a64d(__loc: *mut pair<string, unique_ptr_MoveOnlyAny>) {
    pair::<string, unique_ptr_MoveOnlyAny>::__Cr_dtor_acb0d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d9c8(__loc: *mut pair<string, unique_ptr_SyncPointState>) {
    pair::<string, unique_ptr_SyncPointState>::__Cr_dtor_d8208(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_ce3b9<T: Copy>(__loc: *mut pair<string, __Cr_vector_a38e9<T, allocator<T>>>) {
    pair::<string, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_dtor_55309(__loc);
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_a3667(__loc: *mut pair<string, JsonValue>) {
    pair::<string, JsonValue>::__Cr_dtor_3f12b(__loc);
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_36b79<T: Copy>(__loc: *mut pair<vector_const_Type_ptr, T>) {
    pair::<vector_const_Type_ptr, T>::__Cr_dtor_d792f(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_85ff7(__loc: *mut pair_const_BlockIndex_035c) {
    pair_const_BlockIndex_035c::__Cr_dtor_37511(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_27d21<T: Copy, U: Copy>(
    __loc: *mut pair<
        T,
        set<U, __Cr_less_755af<U>, allocator<U>, __Cr___tree_16ad7<U, __Cr_less_755af<U>, allocator<U>>>,
    >,
) {
    pair::<T, set<U, __Cr_less_755af<U>, allocator<U>, __Cr___tree_16ad7<U, __Cr_less_755af<U>, allocator<U>>>>::__Cr_dtor_157a9(__loc);
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_f4b79<T: Copy>(__loc: *mut pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>) {
    pair::<SourceId, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_dtor_38f89(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_b7a77<T: Copy>(__loc: *mut pair<String16, __Cr_vector_a38e9<T, allocator<T>>>) {
    pair::<String16, __Cr_vector_a38e9<T, allocator<T>>>::__Cr_dtor_a7c8d(__loc);
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_b4bb5(__loc: *mut pair<*mut Scope, flat_hash_set_string_view_8258>) {
    pair::<*mut Scope, flat_hash_set_string_view_8258>::__Cr_dtor_c3893(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_efe9f(
    __loc: *mut pair<*mut crate::src::execution::isolate::Isolate, vector_PooledVirtualMemory>,
) {
    pair::<*mut crate::src::execution::isolate::Isolate, vector_PooledVirtualMemory>::__Cr_dtor_e741d(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_e48cd(
    __loc: *mut pair<*mut crate::src::execution::isolate::Isolate, vector_PooledPage>,
) {
    pair::<*mut crate::src::execution::isolate::Isolate, vector_PooledPage>::__Cr_dtor_0ed73(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_bebc5(__loc: *mut pair<*mut MutablePage, unique_ptr_TypedSlots>) {
    pair::<*mut MutablePage, unique_ptr_TypedSlots>::__Cr_dtor_a25e3(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_a33a5<T: Copy, U: Copy>(__loc: *mut shared_ptr<T, U>) {
    shared_ptr::<T, U>::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_ptr(__loc: *mut string) { string::__Cr_dtor_8796b(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_32499<T: Copy>(__loc: *mut __Cr_unique_ptr_80a71<[T; 0], *mut T>) {
    __Cr_unique_ptr_80a71::<[T; 0], *mut T>::__Cr_dtor_1d923(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_66fe3<T: Copy>(
    __loc: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) {
    __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::__Cr_dtor_e449d(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_T_58_95701<T: Copy>(__loc: *mut __Cr_vector_a38e9<T, allocator<T>>) {
    __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __destroy_at_vector_Chunk_ptr<T: Copy>(
    __loc: *mut __Cr_vector_a38e9<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>,
) {
    __Cr_vector_a38e9::<ChunkedStream_Chunk<T>, allocator<ChunkedStream_Chunk<T>>>::__Cr_dtor_89c23(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_c62b3<_Tp: Copy, T: Copy>(__loc: *mut _Tp) {
    ((**(__loc as *const *const Matcher_vtable<T, _Tp>)).destroy)(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_7705f<T: Copy>(
    __loc: *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>,
) {
    OnceAction_IgnoreIncomingArguments::<ReturnAction_OnceImpl<T, T>>::dtor(__loc);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __destroy_at_InstantiationInfo_ptr<T: Copy, U: Copy>(
    __loc: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
) {
    ParameterizedTestSuiteInfo_InstantiationInfo::<T, U>::dtor(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_T_58_a9fdd<T: Copy>(__loc: *mut Global<T>) { Global::<T>::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SharedLibraryAddress(__loc: *mut OS_SharedLibraryAddress) {
    OS_SharedLibraryAddress::dtor(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___destroy_at_Chunk_ptr_58_939e7<T: Copy>(__loc: *mut ChunkedStream_Chunk<T>) {
    ChunkedStream_Chunk::<T>::dtor(__loc);
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __Cr___destroy_at_Chunk_ptr_58_5fed9<T: Copy>(__loc: *mut Collector_Chunk<T>) {
    Collector_Chunk::<T>::dtor(__loc);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __destroy_at_JsonContinuation_ptr<T: Copy>(__loc: *mut JsonParser_JsonContinuation<T>) {
    JsonParser_JsonContinuation::<T>::dtor(__loc);
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __destroy_at_TorqueMessage_ptr(__loc: *mut TorqueMessage) { TorqueMessage::dtor(__loc); }
