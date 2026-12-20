// Copyright 2019 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::absl::functional::internal::function_ref::{
    invoke_object, invoke_object_3, invoke_object_bool, invoke_object_build_virtual_arguments_object_closure,
    invoke_object_execute_while_parked_closure, invoke_object_reduce_result, invoke_object_ref, invoke_object_ref_2,
    invoke_object_usize, invoke_object_value_node, invoke_object_void_ptr_reduce_result, invoke_object_void_ptr_ref,
    invoke_object_void_ptr_void,
};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::api::api::RetryCustomAllocateClosure;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::hashing::hash;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{CreateArgumentsType, WasmCodePointer};
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::AllocateOp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
use crate::src::execution::isolate::{DeinitClosure, Isolate};
use crate::src::heap::base::stack::IteratePointersForTestingClosure;
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
use crate::src::heap::cppgc_internal::heap::FinalizeGarbageCollectionClosure;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::VisitLocalRootsClosure;
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocatorOutOfLineAllocateImplClosure, ObjectAllocatorOutOfLineAllocateImplClosure_2,
};
use crate::src::heap::cppgc_js::cpp_heap::CollectGarbageForTestingClosure;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
use crate::src::heap::heap::{
    AllocateExternalBackingStoreClosure, CollectGarbageWithRetryClosure, HeapCollectGarbageClosure,
    MarkReachableObjectsClosure,
};
use crate::src::heap::heap_allocator::AllocateRawSlowPathClosure;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    SleepInSafepointClosure,
};
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::parked_scope::{
    ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
use crate::src::heap::safepoint::{EnterGlobalSafepointScopeClosure, LockMutexClosure};
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
use crate::src::maglev::maglev_graph_builder::{
    BuildForOfNextFallbackClosure, BuildForOfNextFallbackClosure_2, BuildForOfNextFallbackClosure_3,
    MaglevGraphBuilder, MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
    MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2, MaglevGraphBuilderTryBuildElementAccessOnStringClosure,
    MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2, MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3, MaglevGraphBuilderTryBuildNewConsStringClosure,
    MaglevGraphBuilderTryBuildNewConsStringClosure_2, MaglevGraphBuilderTryBuildNewConsStringClosure_3,
    MaglevGraphBuilderTryBuildNewConsStringClosure_4, MaglevGraphBuilderTryBuildNewConsStringClosure_5,
    MaglevGraphBuilderTryBuildNewConsStringClosure_6, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    MaglevGraphBuilderTryReduceArrayForEachClosure, MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure, MaglevGraphBuilderTryReduceArrayMapClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure_3, MaglevGraphBuilderTryReduceArrayMapClosure_4,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    MaglevGraphBuilderTryReduceGetIteratorClosure, MaglevGraphBuilderTryReduceGetIteratorClosure_2,
    MaglevGraphBuilderTryReduceGetIteratorClosure_3, MaglevGraphBuilderTryReduceGetIteratorClosure_4,
    MaglevGraphBuilderTryReduceGetIteratorClosure_5, MaglevGraphBuilderTryReduceGetIteratorClosure_6,
    MaglevGraphBuilderTryReduceReflectGetClosure, MaglevGraphBuilderTryReduceReflectGetClosure_2,
    MaglevGraphBuilderTryReduceReflectGetClosure_3, MaglevGraphBuilderTryReduceReflectHasClosure,
    MaglevGraphBuilderTryReduceReflectHasClosure_2, MaglevGraphBuilderTryReduceReflectHasClosure_3,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, TryBuildNamedAccessClosure,
    TryReduceArrayIteratorForOfNextClosure, TryReduceArrayIteratorForOfNextClosure_2,
    TryReduceArrayIteratorForOfNextClosure_3, TryReduceCollectionIteratorPrototypeNextClosure,
    VisitDefineKeyedOwnPropertyClosure, VisitSetKeyedPropertyClosure, VisitSetPrivateFieldClosure,
};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer, VisitCallClosure};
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
use crate::src::maglev::maglev_loop_peeler::RemovePeeledBodyValuesFromBackedgeKNAsClosure;
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, BranchResult, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
    MaglevReducerBuildFloat64SignClosure_3, MaglevReducerBuildFloat64SignClosure_4, MaglevReducerBuildInt32MaxClosure,
    MaglevReducerBuildInt32MaxClosure_2, MaglevReducerBuildInt32MinClosure, MaglevReducerBuildInt32MinClosure_2,
    MaglevReducerBuildInt32SignClosure, MaglevReducerBuildInt32SignClosure_2, MaglevReducerBuildInt32SignClosure_3,
    MaglevReducerBuildInt32SignClosure_4, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope,
    MaglevReducerTryReduceArrayPrototypeAtClosure, MaglevReducerTryReduceArrayPrototypeAtClosure_2,
    MaglevReducerTryReduceArrayPrototypeAtClosure_3, MaglevReducerTryReduceArrayPrototypeAtClosure_4,
    MaglevReducerTryReduceArrayPrototypeAtClosure_5, MaglevReducerTryReduceArrayPrototypeAtClosure_6,
    MaglevReducerTryReduceStringPrototypeCharAtClosure, MaglevReducerTryReduceStringPrototypeCharAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCharCodeAtClosure, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCodePointAtClosure, MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2,
    MaglevReducerTryReduceStringPrototypeSliceClosure, MaglevReducerTryReduceStringPrototypeSliceClosure_2,
    ReduceResult, TryWithArrayIterationArgsClosure, TryWithArrayIterationArgsClosure_2,
};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::objects::ObjectHasher;
use crate::src::objects::string::{ExternalString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::profiler::heap_profiler::{QueryObjectsClosure, TakeSnapshotClosure, WriteSnapshotToDiskAfterGCClosure};
use crate::src::regexp::x64::regexp_macro_assembler_x64::{SkipUntilBitInTableClosure, SkipUntilOneOfMasked3Closure};
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentForClosure, IterateWasmFXRootsClosure};
use crate::src::wasm::turboshaft_graph_interface::{
    ContBindClosure, ResumeClosure, ResumeHandlerClosure, TurboshaftGraphBuildingInterfaceSuspendClosure,
    TurboshaftGraphBuildingInterfaceSuspendClosure_2, TurboshaftGraphBuildingInterfaceSwitchClosure,
    UnpackResumeReturnsClosure,
};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NewNativeModuleClosure;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

pub unsafe fn invoke_object_plain_iterate_pointers_for_testing_closure(p0: usize) {
    invoke_object_ref_2::<IteratePointersForTestingClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_finalize_garbage_collection_closure(p0: usize) {
    invoke_object_ref_2::<FinalizeGarbageCollectionClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_local_roots_closure(p0: usize) {
    invoke_object_ref_2::<VisitLocalRootsClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_collect_garbage_for_testing_closure(p0: usize) {
    invoke_object_ref_2::<CollectGarbageForTestingClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_collect_garbage_closure(p0: usize) {
    invoke_object_ref_2::<HeapCollectGarbageClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_mark_reachable_objects_closure(p0: usize) {
    invoke_object_ref_2::<MarkReachableObjectsClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_background_thread_while_parked_closure_2(p0: usize) {
    invoke_object_ref::<ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_background_thread_while_parked_closure(p0: usize) {
    invoke_object_ref::<ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_3(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_2(p0: usize) {
    invoke_object_execute_while_parked_closure::<ParkedWaitClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_4(p0: usize) {
    invoke_object_execute_while_parked_closure::<ParkedJoinClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_7(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_8(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_6(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<LockMutexClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_while_parked_closure_5(p0: usize) {
    invoke_object_ref::<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_3(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_4(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<DeinitClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_execute_main_thread_while_parked_closure_2(p0: usize) {
    invoke_object_ref::<ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_sleep_in_safepoint_closure(p0: usize) {
    invoke_object_ref_2::<SleepInSafepointClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_take_snapshot_closure(p0: usize) {
    invoke_object_ref_2::<TakeSnapshotClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_write_snapshot_to_disk_after_gc_closure(p0: usize) {
    invoke_object_ref_2::<WriteSnapshotToDiskAfterGCClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_query_objects_closure(p0: usize) {
    invoke_object_ref_2::<QueryObjectsClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_erase_if_closure(p0: usize, p1: *const ctrl_t, p2: *mut rt::c_void) {
    invoke_object_void_ptr_ref::<*const ctrl_t, *mut rt::c_void, HashtableFreeFunctionsAccessEraseIfClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const HeapObjectHeader>, *const HeapObjectHeader, true, 0, *const HeapObjectHeader>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_2(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const HeapObjectHeader>, *mut HeapObjectHeader, true, 0, *mut HeapObjectHeader>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_3(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const AstRawString>, *const AstRawString, true, 0, *const AstRawString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_4(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const Instruction>, *const Instruction, true, 0, *const Instruction>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_5(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const AllocateOp>, *const AllocateOp, true, 0, *const AllocateOp>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_6(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const PackNode>, *const PackNode, true, 0, *const PackNode>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_7(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const BasicBlock>, *const BasicBlock, true, 0, *const BasicBlock>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_8(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*const NodeBase>, *const NodeBase, true, 0, *const NodeBase>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_9(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut HeapObjectHeader>, *mut HeapObjectHeader, true, 0, *mut HeapObjectHeader>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_10(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut Isolate>, *mut Isolate, true, 0, *mut Isolate>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_11(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NormalPage>, *mut NormalPage, true, 0, *mut NormalPage>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_12(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut Block>, *mut Block, true, 0, *mut Block>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_13(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut BasicBlock>, *mut BasicBlock, true, 0, *mut BasicBlock>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_14(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut DeoptFrame>, *mut DeoptFrame, true, 0, *mut DeoptFrame>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_15(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut InlinedAllocation>, *mut InlinedAllocation, true, 0, *mut InlinedAllocation>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_16(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut LoadTaggedField>, *mut LoadTaggedField, true, 0, *mut LoadTaggedField>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_17(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Abort, true, 0, *mut Abort>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_18(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AllocateElementsArray, true, 0, *mut AllocateElementsArray>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_19(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AllocationBlock, true, 0, *mut AllocationBlock>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_20(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ArgumentsElements, true, 0, *mut ArgumentsElements>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_21(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ArgumentsLength, true, 0, *mut ArgumentsLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_22(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssertInt32, true, 0, *mut AssertInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_23(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssertPeeled, true, 0, *mut AssertPeeled>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_24(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssertRangeFloat64, true, 0, *mut AssertRangeFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_25(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssertRangeInt32, true, 0, *mut AssertRangeInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_26(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssumeMap, true, 0, *mut AssumeMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_27(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut AssumeType, true, 0, *mut AssumeType>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_28(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BigIntBinaryOperation, true, 0, *mut BigIntBinaryOperation>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_29(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BigIntCompare, true, 0, *mut BigIntCompare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_30(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BigIntNegate, true, 0, *mut BigIntNegate>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_31(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64Compare, true, 0, *mut BranchIfFloat64Compare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfFloat64IsHole, true, 0, *mut BranchIfFloat64IsHole>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_33(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfFloat64IsUndefinedOrHole,
        true,
        0,
        *mut BranchIfFloat64IsUndefinedOrHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_34(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfFloat64ToBooleanTrue,
        true,
        0,
        *mut BranchIfFloat64ToBooleanTrue,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_35(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfHoleyFloat64ToBooleanTrue,
        true,
        0,
        *mut BranchIfHoleyFloat64ToBooleanTrue,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_36(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfInt32BitwiseAndNonZero,
        true,
        0,
        *mut BranchIfInt32BitwiseAndNonZero,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_37(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfInt32Compare, true, 0, *mut BranchIfInt32Compare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_38(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfInt32ToBooleanTrue,
        true,
        0,
        *mut BranchIfInt32ToBooleanTrue,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_39(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfIntPtrToBooleanTrue,
        true,
        0,
        *mut BranchIfIntPtrToBooleanTrue,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_40(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfJSReceiver, true, 0, *mut BranchIfJSReceiver>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_41(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfReferenceEqual, true, 0, *mut BranchIfReferenceEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_42(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfRootConstant, true, 0, *mut BranchIfRootConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_43(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfSmi, true, 0, *mut BranchIfSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_44(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfToBooleanTrue, true, 0, *mut BranchIfToBooleanTrue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_45(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BranchIfTypedArrayBounds,
        true,
        0,
        *mut BranchIfTypedArrayBounds,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_46(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfUint32Compare, true, 0, *mut BranchIfUint32Compare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_47(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfUndefinedOrNull, true, 0, *mut BranchIfUndefinedOrNull>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_48(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut BranchIfUndetectable, true, 0, *mut BranchIfUndetectable>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_49(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BuiltinStringFromCharCode,
        true,
        0,
        *mut BuiltinStringFromCharCode,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_50(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        true,
        0,
        *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_51(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Call, true, 0, *mut Call>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_52(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallBuiltin, true, 0, *mut CallBuiltin>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_53(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallForwardVarargs, true, 0, *mut CallForwardVarargs>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_54(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallKnownApiFunction, true, 0, *mut CallKnownApiFunction>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_55(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallKnownBuiltin, true, 0, *mut CallKnownBuiltin>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_56(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallKnownJSFunction, true, 0, *mut CallKnownJSFunction>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_57(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallRuntime, true, 0, *mut CallRuntime>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_58(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallSelf, true, 0, *mut CallSelf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_59(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallWithArrayLike, true, 0, *mut CallWithArrayLike>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_60(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CallWithSpread, true, 0, *mut CallWithSpread>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_61(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ChangeFloat64ToHoleyFloat64,
        true,
        0,
        *mut ChangeFloat64ToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_62(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ChangeInt32ToFloat64, true, 0, *mut ChangeInt32ToFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_63(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ChangeInt32ToHoleyFloat64,
        true,
        0,
        *mut ChangeInt32ToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_64(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ChangeIntPtrToFloat64, true, 0, *mut ChangeIntPtrToFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_65(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ChangeUint32ToFloat64, true, 0, *mut ChangeUint32ToFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_66(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ChangeUint32ToHoleyFloat64,
        true,
        0,
        *mut ChangeUint32ToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_67(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckCacheIndicesNotCleared,
        true,
        0,
        *mut CheckCacheIndicesNotCleared,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_68(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckConstructResult, true, 0, *mut CheckConstructResult>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_69(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckDerivedConstructResult,
        true,
        0,
        *mut CheckDerivedConstructResult,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_70(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckDetectableCallable, true, 0, *mut CheckDetectableCallable>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_71(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckDynamicValue, true, 0, *mut CheckDynamicValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_72(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckFloat64IsSmi, true, 0, *mut CheckFloat64IsSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_73(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckFloat64SameValue, true, 0, *mut CheckFloat64SameValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_74(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckHeapObject, true, 0, *mut CheckHeapObject>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_75(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckHoleyFloat64IsSmi, true, 0, *mut CheckHoleyFloat64IsSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_76(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckHoleyFloat64NotHoleOrUndefined,
        true,
        0,
        *mut CheckHoleyFloat64NotHoleOrUndefined,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_77(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckHomomorphicMap, true, 0, *mut CheckHomomorphicMap>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_78(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckInstanceType, true, 0, *mut CheckInstanceType>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_79(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckInt32Condition, true, 0, *mut CheckInt32Condition>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_80(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckInt32IsSmi, true, 0, *mut CheckInt32IsSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_81(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckIntPtrIsSmi, true, 0, *mut CheckIntPtrIsSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_82(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckJSDataViewBounds, true, 0, *mut CheckJSDataViewBounds>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_83(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckJSReceiverOrNullOrUndefined,
        true,
        0,
        *mut CheckJSReceiverOrNullOrUndefined,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_84(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckMaglevType, true, 0, *mut CheckMaglevType>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_85(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckMaps, true, 0, *mut CheckMaps>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_86(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckMapsWithAlreadyLoadedMap,
        true,
        0,
        *mut CheckMapsWithAlreadyLoadedMap,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_87(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckMapsWithMigration, true, 0, *mut CheckMapsWithMigration>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_88(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckMapsWithMigrationAndDeopt,
        true,
        0,
        *mut CheckMapsWithMigrationAndDeopt,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_89(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckNotHole, true, 0, *mut CheckNotHole>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_90(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckNotUndefined, true, 0, *mut CheckNotUndefined>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_91(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckNumber, true, 0, *mut CheckNumber>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_92(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckSmi, true, 0, *mut CheckSmi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_93(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckString, true, 0, *mut CheckString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_94(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckStringOrOddball, true, 0, *mut CheckStringOrOddball>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_95(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckStringOrStringWrapper,
        true,
        0,
        *mut CheckStringOrStringWrapper,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_96(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckSymbol, true, 0, *mut CheckSymbol>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_97(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckTypedArrayBounds, true, 0, *mut CheckTypedArrayBounds>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_98(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckTypedArrayValid, true, 0, *mut CheckTypedArrayValid>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_99(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckUint32IsSmi, true, 0, *mut CheckUint32IsSmi>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_100(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckValue, true, 0, *mut CheckValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_101(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckValueEqualsInt32, true, 0, *mut CheckValueEqualsInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_102(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckValueEqualsString, true, 0, *mut CheckValueEqualsString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_103(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedFloat64ToInt32, true, 0, *mut CheckedFloat64ToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_104(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedFloat64ToSmiSizedInt32,
        true,
        0,
        *mut CheckedFloat64ToSmiSizedInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_105(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedFloat64ToUint32, true, 0, *mut CheckedFloat64ToUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_106(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedHoleyFloat64ToFloat64,
        true,
        0,
        *mut CheckedHoleyFloat64ToFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_107(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedHoleyFloat64ToInt32,
        true,
        0,
        *mut CheckedHoleyFloat64ToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_108(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedHoleyFloat64ToSmiSizedInt32,
        true,
        0,
        *mut CheckedHoleyFloat64ToSmiSizedInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_109(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedHoleyFloat64ToUint32,
        true,
        0,
        *mut CheckedHoleyFloat64ToUint32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_110(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedInt32ToUint32, true, 0, *mut CheckedInt32ToUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_111(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedIntPtrToInt32, true, 0, *mut CheckedIntPtrToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_112(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedIntPtrToUint32, true, 0, *mut CheckedIntPtrToUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_113(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedInternalizedString,
        true,
        0,
        *mut CheckedInternalizedString,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_114(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedNumberOrOddballToFloat64,
        true,
        0,
        *mut CheckedNumberOrOddballToFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_115(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedNumberOrOddballToHoleyFloat64,
        true,
        0,
        *mut CheckedNumberOrOddballToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_116(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedNumberOrOddballToUint8Clamped,
        true,
        0,
        *mut CheckedNumberOrOddballToUint8Clamped,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_117(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedNumberToFloat64, true, 0, *mut CheckedNumberToFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_118(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedNumberToInt32, true, 0, *mut CheckedNumberToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_119(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedObjectToIndex, true, 0, *mut CheckedObjectToIndex>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_120(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiDecrement, true, 0, *mut CheckedSmiDecrement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_121(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiIncrement, true, 0, *mut CheckedSmiIncrement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_122(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiSizedInt32, true, 0, *mut CheckedSmiSizedInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_123(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagFloat64, true, 0, *mut CheckedSmiTagFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_124(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CheckedSmiTagHoleyFloat64,
        true,
        0,
        *mut CheckedSmiTagHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_125(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagInt32, true, 0, *mut CheckedSmiTagInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_126(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagIntPtr, true, 0, *mut CheckedSmiTagIntPtr>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_127(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiTagUint32, true, 0, *mut CheckedSmiTagUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_128(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedSmiUntag, true, 0, *mut CheckedSmiUntag>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_129(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckedUint32ToInt32, true, 0, *mut CheckedUint32ToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_130(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CheckpointedJump, true, 0, *mut CheckpointedJump>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_131(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConsStringMap, true, 0, *mut ConsStringMap>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_132(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConstantGapMove, true, 0, *mut ConstantGapMove>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_133(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Construct, true, 0, *mut Construct>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_134(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConstructForwardVarargs, true, 0, *mut ConstructForwardVarargs>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_135(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConstructWithSpread, true, 0, *mut ConstructWithSpread>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_136(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConvertHoleToUndefined, true, 0, *mut ConvertHoleToUndefined>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_137(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ConvertReceiver, true, 0, *mut ConvertReceiver>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_138(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateArrayLiteral, true, 0, *mut CreateArrayLiteral>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_139(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateClosure, true, 0, *mut CreateClosure>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_140(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateFastArrayElements, true, 0, *mut CreateFastArrayElements>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_141(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateFunctionContext, true, 0, *mut CreateFunctionContext>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_142(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateObjectLiteral, true, 0, *mut CreateObjectLiteral>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_143(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut CreateRegExpLiteral, true, 0, *mut CreateRegExpLiteral>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_144(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CreateShallowArrayLiteral,
        true,
        0,
        *mut CreateShallowArrayLiteral,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_145(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut CreateShallowObjectLiteral,
        true,
        0,
        *mut CreateShallowObjectLiteral,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_146(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Dead, true, 0, *mut Dead>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_147(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut DeadValue, true, 0, *mut DeadValue>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_148(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut DebugBreak, true, 0, *mut DebugBreak>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_149(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut DefineKeyedOwnGeneric, true, 0, *mut DefineKeyedOwnGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_150(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut DefineNamedOwnGeneric, true, 0, *mut DefineNamedOwnGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_151(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut DeleteProperty, true, 0, *mut DeleteProperty>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_152(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Deopt, true, 0, *mut Deopt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_153(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut EnsureWritableFastElements,
        true,
        0,
        *mut EnsureWritableFastElements,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_154(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ExtendPropertiesBackingStore,
        true,
        0,
        *mut ExtendPropertiesBackingStore,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_155(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut FastCreateClosure, true, 0, *mut FastCreateClosure>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_156(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Abs, true, 0, *mut Float64Abs>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_157(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Add, true, 0, *mut Float64Add>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_158(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Compare, true, 0, *mut Float64Compare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_159(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Constant, true, 0, *mut Float64Constant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_160(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Float64CountLeadingZeros,
        true,
        0,
        *mut Float64CountLeadingZeros,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_161(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Divide, true, 0, *mut Float64Divide>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_162(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Exponentiate, true, 0, *mut Float64Exponentiate>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_163(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Ieee754Binary, true, 0, *mut Float64Ieee754Binary>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_164(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Ieee754Unary, true, 0, *mut Float64Ieee754Unary>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_165(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Max, true, 0, *mut Float64Max>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_166(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Min, true, 0, *mut Float64Min>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_167(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Modulus, true, 0, *mut Float64Modulus>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_168(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Multiply, true, 0, *mut Float64Multiply>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_169(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Negate, true, 0, *mut Float64Negate>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_170(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Round, true, 0, *mut Float64Round>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_171(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64RoundToFloat32, true, 0, *mut Float64RoundToFloat32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_172(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64SameValue, true, 0, *mut Float64SameValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_173(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64SpeculateSafeAdd, true, 0, *mut Float64SpeculateSafeAdd>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_174(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Sqrt, true, 0, *mut Float64Sqrt>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_175(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64Subtract, true, 0, *mut Float64Subtract>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_176(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64ToBoolean, true, 0, *mut Float64ToBoolean>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_177(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Float64ToSilencedFloat64,
        true,
        0,
        *mut Float64ToSilencedFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_178(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64ToString, true, 0, *mut Float64ToString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_179(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64ToTagged, true, 0, *mut Float64ToTagged>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_180(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Float64ToUint8Clamped, true, 0, *mut Float64ToUint8Clamped>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_181(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ForInNext, true, 0, *mut ForInNext>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_182(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ForInPrepare, true, 0, *mut ForInPrepare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_183(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut FulfillPromise, true, 0, *mut FulfillPromise>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_184(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut FunctionEntryStackCheck, true, 0, *mut FunctionEntryStackCheck>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_185(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GapMove, true, 0, *mut GapMove>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_186(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut GeneratorRestoreRegister,
        true,
        0,
        *mut GeneratorRestoreRegister,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_187(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GeneratorStore, true, 0, *mut GeneratorStore>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_188(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericAdd, true, 0, *mut GenericAdd>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_189(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericBitwiseAnd, true, 0, *mut GenericBitwiseAnd>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_190(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericBitwiseNot, true, 0, *mut GenericBitwiseNot>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_191(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericBitwiseOr, true, 0, *mut GenericBitwiseOr>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_192(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericBitwiseXor, true, 0, *mut GenericBitwiseXor>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_193(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericDecrement, true, 0, *mut GenericDecrement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_194(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericDivide, true, 0, *mut GenericDivide>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_195(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericEqual, true, 0, *mut GenericEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_196(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericExponentiate, true, 0, *mut GenericExponentiate>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_197(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericGreaterThan, true, 0, *mut GenericGreaterThan>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_198(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut GenericGreaterThanOrEqual,
        true,
        0,
        *mut GenericGreaterThanOrEqual,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_199(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericIncrement, true, 0, *mut GenericIncrement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_200(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericLessThan, true, 0, *mut GenericLessThan>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_201(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericLessThanOrEqual, true, 0, *mut GenericLessThanOrEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_202(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericModulus, true, 0, *mut GenericModulus>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_203(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericMultiply, true, 0, *mut GenericMultiply>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_204(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericNegate, true, 0, *mut GenericNegate>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_205(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericShiftLeft, true, 0, *mut GenericShiftLeft>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_206(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericShiftRight, true, 0, *mut GenericShiftRight>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_207(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut GenericShiftRightLogical,
        true,
        0,
        *mut GenericShiftRightLogical,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_208(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericStrictEqual, true, 0, *mut GenericStrictEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_209(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GenericSubtract, true, 0, *mut GenericSubtract>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_210(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut GetContinuationPreservedEmbedderData,
        true,
        0,
        *mut GetContinuationPreservedEmbedderData,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_211(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GetIterator, true, 0, *mut GetIterator>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_212(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GetKeyedGeneric, true, 0, *mut GetKeyedGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_213(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GetSecondReturnedValue, true, 0, *mut GetSecondReturnedValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_214(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut GetTemplateObject, true, 0, *mut GetTemplateObject>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_215(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut HandleNoHeapWritesInterrupt,
        true,
        0,
        *mut HandleNoHeapWritesInterrupt,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_216(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut HasInPrototypeChain, true, 0, *mut HasInPrototypeChain>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_217(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut HeapConstant, true, 0, *mut HeapConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_218(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut HoleyFloat64Constant, true, 0, *mut HoleyFloat64Constant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_219(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut HoleyFloat64IsUndefinedOrHole,
        true,
        0,
        *mut HoleyFloat64IsUndefinedOrHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_220(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut HoleyFloat64ToTagged, true, 0, *mut HoleyFloat64ToTagged>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_221(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Identity, true, 0, *mut Identity>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_222(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut InitialValue, true, 0, *mut InitialValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_223(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32AbsWithOverflow, true, 0, *mut Int32AbsWithOverflow>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_224(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Add, true, 0, *mut Int32Add>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_225(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32AddWithOverflow, true, 0, *mut Int32AddWithOverflow>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_226(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32BitwiseAnd, true, 0, *mut Int32BitwiseAnd>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_227(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32BitwiseNot, true, 0, *mut Int32BitwiseNot>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_228(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32BitwiseOr, true, 0, *mut Int32BitwiseOr>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_229(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32BitwiseXor, true, 0, *mut Int32BitwiseXor>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_230(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Compare, true, 0, *mut Int32Compare>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_231(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Constant, true, 0, *mut Int32Constant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_232(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32CountLeadingZeros, true, 0, *mut Int32CountLeadingZeros>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_233(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Decrement, true, 0, *mut Int32Decrement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_234(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32DecrementWithOverflow,
        true,
        0,
        *mut Int32DecrementWithOverflow,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_235(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Divide, true, 0, *mut Int32Divide>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_236(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32DivideWithOverflow, true, 0, *mut Int32DivideWithOverflow>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_237(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Increment, true, 0, *mut Int32Increment>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_238(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32IncrementWithOverflow,
        true,
        0,
        *mut Int32IncrementWithOverflow,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_239(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32ModulusWithOverflow,
        true,
        0,
        *mut Int32ModulusWithOverflow,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_240(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Multiply, true, 0, *mut Int32Multiply>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_241(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32MultiplyOverflownBits,
        true,
        0,
        *mut Int32MultiplyOverflownBits,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_242(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32MultiplyWithOverflow,
        true,
        0,
        *mut Int32MultiplyWithOverflow,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_243(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32NegateWithOverflow, true, 0, *mut Int32NegateWithOverflow>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_244(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ShiftLeft, true, 0, *mut Int32ShiftLeft>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_245(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ShiftRight, true, 0, *mut Int32ShiftRight>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_246(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ShiftRightLogical, true, 0, *mut Int32ShiftRightLogical>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_247(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32Subtract, true, 0, *mut Int32Subtract>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_248(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut Int32SubtractWithOverflow,
        true,
        0,
        *mut Int32SubtractWithOverflow,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_249(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ToBoolean, true, 0, *mut Int32ToBoolean>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_250(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ToNumber, true, 0, *mut Int32ToNumber>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_251(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ToString, true, 0, *mut Int32ToString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_252(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Int32ToUint8Clamped, true, 0, *mut Int32ToUint8Clamped>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_253(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut IntPtrConstant, true, 0, *mut IntPtrConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_254(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut IntPtrToBoolean, true, 0, *mut IntPtrToBoolean>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_255(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut IntPtrToNumber, true, 0, *mut IntPtrToNumber>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_256(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Jump, true, 0, *mut Jump>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_257(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut JumpLoop, true, 0, *mut JumpLoop>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_258(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadContextSlot, true, 0, *mut LoadContextSlot>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_259(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadContextSlotNoCells, true, 0, *mut LoadContextSlotNoCells>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_260(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadDataViewByteLength, true, 0, *mut LoadDataViewByteLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_261(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadDataViewDataPointer, true, 0, *mut LoadDataViewDataPointer>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_262(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadDictionaryField, true, 0, *mut LoadDictionaryField>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_263(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadDoubleConstantTypedArrayElement,
        true,
        0,
        *mut LoadDoubleConstantTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_264(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadDoubleDataViewElement,
        true,
        0,
        *mut LoadDoubleDataViewElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_265(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadDoubleTypedArrayElement,
        true,
        0,
        *mut LoadDoubleTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_266(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadEnumCacheLength, true, 0, *mut LoadEnumCacheLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_267(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadFixedArrayElement, true, 0, *mut LoadFixedArrayElement>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_268(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadFixedDoubleArrayElement,
        true,
        0,
        *mut LoadFixedDoubleArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_269(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadFloat64, true, 0, *mut LoadFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_270(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadGlobal, true, 0, *mut LoadGlobal>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_271(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadHoleyFixedDoubleArrayElement,
        true,
        0,
        *mut LoadHoleyFixedDoubleArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_272(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadInt32, true, 0, *mut LoadInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_273(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadInt32DataViewElement,
        true,
        0,
        *mut LoadInt32DataViewElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_274(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadNamedFromSuperGeneric,
        true,
        0,
        *mut LoadNamedFromSuperGeneric,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_275(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadNamedGeneric, true, 0, *mut LoadNamedGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_276(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadSignedIntConstantTypedArrayElement,
        true,
        0,
        *mut LoadSignedIntConstantTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_277(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadSignedIntTypedArrayElement,
        true,
        0,
        *mut LoadSignedIntTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_278(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadTaggedField, true, 0, *mut LoadTaggedField>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_279(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadTaggedFieldByFieldIndex,
        true,
        0,
        *mut LoadTaggedFieldByFieldIndex,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_280(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LoadTypedArrayLength, true, 0, *mut LoadTypedArrayLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_281(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadUint32DataViewElement,
        true,
        0,
        *mut LoadUint32DataViewElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_282(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadUnsignedIntConstantTypedArrayElement,
        true,
        0,
        *mut LoadUnsignedIntConstantTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_283(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut LoadUnsignedIntTypedArrayElement,
        true,
        0,
        *mut LoadUnsignedIntTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_284(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut LogicalNot, true, 0, *mut LogicalNot>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_285(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut MajorGCForCompilerTesting,
        true,
        0,
        *mut MajorGCForCompilerTesting,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_286(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut MapPrototypeGet, true, 0, *mut MapPrototypeGet>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_287(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut MapPrototypeGetInt32Key, true, 0, *mut MapPrototypeGetInt32Key>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_288(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut MaybeGrowFastElements, true, 0, *mut MaybeGrowFastElements>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_289(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut MigrateMapIfNeeded, true, 0, *mut MigrateMapIfNeeded>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_290(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut NewConsString, true, 0, *mut NewConsString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_291(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut NumberToString, true, 0, *mut NumberToString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_292(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ObjectIsArray, true, 0, *mut ObjectIsArray>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_293(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ProcessWasmArgument, true, 0, *mut ProcessWasmArgument>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_294(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ReduceInterruptBudgetForLoop,
        true,
        0,
        *mut ReduceInterruptBudgetForLoop,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_295(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ReduceInterruptBudgetForReturn,
        true,
        0,
        *mut ReduceInterruptBudgetForReturn,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_296(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut RegisterInput, true, 0, *mut RegisterInput>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_297(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut RestLength, true, 0, *mut RestLength>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_298(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Retain, true, 0, *mut Retain>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_299(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Return, true, 0, *mut Return>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_300(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ReturnedValue, true, 0, *mut ReturnedValue>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_301(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut RootConstant, true, 0, *mut RootConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_302(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut SetContinuationPreservedEmbedderData,
        true,
        0,
        *mut SetContinuationPreservedEmbedderData,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_303(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SetKeyedGeneric, true, 0, *mut SetKeyedGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_304(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SetNamedGeneric, true, 0, *mut SetNamedGeneric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_305(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SetPendingMessage, true, 0, *mut SetPendingMessage>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_306(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SetPrototypeHas, true, 0, *mut SetPrototypeHas>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_307(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SmiConstant, true, 0, *mut SmiConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_308(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut SmiToString, true, 0, *mut SmiToString>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_309(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreContextSlotWithWriteBarrier,
        true,
        0,
        *mut StoreContextSlotWithWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_310(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreDoubleConstantTypedArrayElement,
        true,
        0,
        *mut StoreDoubleConstantTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_311(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreDoubleDataViewElement,
        true,
        0,
        *mut StoreDoubleDataViewElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_312(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreDoubleTypedArrayElement,
        true,
        0,
        *mut StoreDoubleTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_313(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreFixedArrayElementNoWriteBarrier,
        true,
        0,
        *mut StoreFixedArrayElementNoWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_314(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreFixedArrayElementWithWriteBarrier,
        true,
        0,
        *mut StoreFixedArrayElementWithWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_315(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreFixedDoubleArrayElement,
        true,
        0,
        *mut StoreFixedDoubleArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_316(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreFixedDoubleArrayHole,
        true,
        0,
        *mut StoreFixedDoubleArrayHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_317(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreFixedHoleyDoubleArrayElement,
        true,
        0,
        *mut StoreFixedHoleyDoubleArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_318(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreFloat64, true, 0, *mut StoreFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_319(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreFloat64ContextCell, true, 0, *mut StoreFloat64ContextCell>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_320(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreGlobal, true, 0, *mut StoreGlobal>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_321(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreInArrayLiteralGeneric,
        true,
        0,
        *mut StoreInArrayLiteralGeneric,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_322(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreInt32, true, 0, *mut StoreInt32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_323(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreInt32ContextCell, true, 0, *mut StoreInt32ContextCell>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_324(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreInt32DataViewElement,
        true,
        0,
        *mut StoreInt32DataViewElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_325(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreIntConstantTypedArrayElement,
        true,
        0,
        *mut StoreIntConstantTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_326(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreIntTypedArrayElement,
        true,
        0,
        *mut StoreIntTypedArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_327(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreMap, true, 0, *mut StoreMap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_328(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StoreSmiContextCell, true, 0, *mut StoreSmiContextCell>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_329(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreTaggedFieldNoWriteBarrier,
        true,
        0,
        *mut StoreTaggedFieldNoWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_330(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreTaggedFieldWithWriteBarrier,
        true,
        0,
        *mut StoreTaggedFieldWithWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_331(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut StoreTrustedPointerFieldWithWriteBarrier,
        true,
        0,
        *mut StoreTrustedPointerFieldWithWriteBarrier,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_332(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringAt, true, 0, *mut StringAt>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_333(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringConcat, true, 0, *mut StringConcat>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_334(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringEqual, true, 0, *mut StringEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_335(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringIndexOf, true, 0, *mut StringIndexOf>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_336(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringLength, true, 0, *mut StringLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_337(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringLocaleCompareIntl, true, 0, *mut StringLocaleCompareIntl>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_338(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringSlice, true, 0, *mut StringSlice>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_339(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut StringSubstring, true, 0, *mut StringSubstring>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_340(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Switch, true, 0, *mut Switch>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_341(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TaggedCountLeadingZeros, true, 0, *mut TaggedCountLeadingZeros>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_342(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TaggedEqual, true, 0, *mut TaggedEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_343(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TaggedIndexConstant, true, 0, *mut TaggedIndexConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_344(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TaggedNotEqual, true, 0, *mut TaggedNotEqual>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_345(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TestInstanceOf, true, 0, *mut TestInstanceOf>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_346(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TestTypeOf, true, 0, *mut TestTypeOf>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_347(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TestUndetectable, true, 0, *mut TestUndetectable>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_348(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Throw, true, 0, *mut Throw>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_349(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ThrowIfNotCallable, true, 0, *mut ThrowIfNotCallable>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_350(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ThrowIfNotSuperConstructor,
        true,
        0,
        *mut ThrowIfNotSuperConstructor,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_351(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ThrowReferenceErrorIfTdzHole,
        true,
        0,
        *mut ThrowReferenceErrorIfTdzHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_352(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        true,
        0,
        *mut ThrowSuperAlreadyCalledIfNotTdzHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_353(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut ThrowSuperNotCalledIfTdzHole,
        true,
        0,
        *mut ThrowSuperNotCalledIfTdzHole,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_354(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToBoolean, true, 0, *mut ToBoolean>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_355(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToBooleanLogicalNot, true, 0, *mut ToBooleanLogicalNot>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_356(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToName, true, 0, *mut ToName>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_357(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToNumberOrNumeric, true, 0, *mut ToNumberOrNumeric>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_358(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToObject, true, 0, *mut ToObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_359(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut ToString, true, 0, *mut ToString>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_360(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TransitionAndStoreArrayElement,
        true,
        0,
        *mut TransitionAndStoreArrayElement,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_361(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TransitionElementsKind, true, 0, *mut TransitionElementsKind>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_362(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TransitionElementsKindOrCheckMap,
        true,
        0,
        *mut TransitionElementsKindOrCheckMap,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_363(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Trap, true, 0, *mut Trap>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_364(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateCheckedNumberAsSafeIntToInt32,
        true,
        0,
        *mut TruncateCheckedNumberAsSafeIntToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_365(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateCheckedNumberOrOddballToInt32,
        true,
        0,
        *mut TruncateCheckedNumberOrOddballToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_366(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateFloat64AsSafeIntToInt32,
        true,
        0,
        *mut TruncateFloat64AsSafeIntToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_367(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TruncateFloat64ToInt32, true, 0, *mut TruncateFloat64ToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_368(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateHoleyFloat64AsSafeIntToInt32,
        true,
        0,
        *mut TruncateHoleyFloat64AsSafeIntToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_369(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateHoleyFloat64ToInt32,
        true,
        0,
        *mut TruncateHoleyFloat64ToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_370(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TruncateUint32ToInt32, true, 0, *mut TruncateUint32ToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_371(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateUnsafeNumberAsSafeIntToInt32,
        true,
        0,
        *mut TruncateUnsafeNumberAsSafeIntToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_372(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut TruncateUnsafeNumberOrOddballToInt32,
        true,
        0,
        *mut TruncateUnsafeNumberOrOddballToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_373(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TrustedConstant, true, 0, *mut TrustedConstant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_374(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut TurbofanStaticAssert, true, 0, *mut TurbofanStaticAssert>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_375(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Uint32Constant, true, 0, *mut Uint32Constant>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_376(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Uint32ToNumber, true, 0, *mut Uint32ToNumber>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_377(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut Uint32ToUint8Clamped, true, 0, *mut Uint32ToUint8Clamped>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_378(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeFloat64ToHoleyFloat64,
        true,
        0,
        *mut UnsafeFloat64ToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_379(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeFloat64ToInt32, true, 0, *mut UnsafeFloat64ToInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_380(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeHoleyFloat64ToFloat64,
        true,
        0,
        *mut UnsafeHoleyFloat64ToFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_381(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeHoleyFloat64ToInt32,
        true,
        0,
        *mut UnsafeHoleyFloat64ToInt32,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_382(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeInt32ToUint32, true, 0, *mut UnsafeInt32ToUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_383(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeNumberOrOddballToFloat64,
        true,
        0,
        *mut UnsafeNumberOrOddballToFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_384(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeNumberOrOddballToHoleyFloat64,
        true,
        0,
        *mut UnsafeNumberOrOddballToHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_385(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeNumberToFloat64, true, 0, *mut UnsafeNumberToFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_386(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagFloat64, true, 0, *mut UnsafeSmiTagFloat64>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_387(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<
        HashEqHash<*mut NodeBase>,
        *mut UnsafeSmiTagHoleyFloat64,
        true,
        0,
        *mut UnsafeSmiTagHoleyFloat64,
    >(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_388(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagInt32, true, 0, *mut UnsafeSmiTagInt32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_389(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagIntPtr, true, 0, *mut UnsafeSmiTagIntPtr>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_390(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeSmiTagUint32, true, 0, *mut UnsafeSmiTagUint32>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_391(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnsafeSmiUntag, true, 0, *mut UnsafeSmiUntag>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_392(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UnwrapStringWrapper, true, 0, *mut UnwrapStringWrapper>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_393(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut UpdateJSArrayLength, true, 0, *mut UpdateJSArrayLength>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_394(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut VirtualObject, true, 0, *mut VirtualObject>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_395(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut NodeBase>, *mut WeakMapPrototypeGet, true, 0, *mut WeakMapPrototypeGet>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_hash_eq_hash_396(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut Phi>, *mut Phi, true, 0, *mut Phi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_397(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut ValueNode>, *mut Phi, true, 0, *mut Phi>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_398(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut ValueNode>, *mut ValueNode, true, 0, *mut ValueNode>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_hash_eq_hash_399(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashEqHash<*mut VirtualObject>, *mut VirtualObject, true, 0, *mut VirtualObject>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_string_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<StringHash, string_view, true, 0, string_view>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_i32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<i32>, i32, true, 0, i32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_op_index_pair(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<pair<OpIndex, i32>>, pair<OpIndex, i32>, true, 0, pair<OpIndex, i32>>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_u32(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<u32>, u32, true, 0, u32>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_usize(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<usize>, usize, true, 0, usize>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_wasm_code_pointer(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<WasmCodePointer>, WasmCodePointer, true, 0, WasmCodePointer>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_block_index(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<BlockIndex>, BlockIndex, true, 0, BlockIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_memory_address(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<MemoryAddress>, MemoryAddress, true, 0, *const MemoryAddress>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_op_index_hash(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<OpIndex>, OpIndex, true, 0, OpIndex>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_string(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<V<String>>, V<String>, true, 0, V<String>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_none(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<V<None_>>, V<None_>, true, 0, V<None_>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_field(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<Hash<ObjectField>, ObjectField, true, 0, ObjectField>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_base_page(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<hash<*mut BasePage>, *mut BasePage, false, 8, *mut BasePage>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_mutable_page(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<HashMutablePage, *mut MutablePage, false, 8, *mut MutablePage>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, Tagged<CppGCManagedBase>, false, 8, Tagged<CppGCManagedBase>>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_object_hasher_2(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, Tagged<CppHeapExternalObject>, false, 8, Tagged<CppHeapExternalObject>>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_object_hasher_3(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, Tagged<ExternalString>, false, 8, Tagged<ExternalString>>(
        rt::same_bytes(p0),
        p1,
    )
}

pub unsafe fn invoke_object_plain_object_hasher_4(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, TaggedHeapObject, false, 8, TaggedHeapObject>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_5(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, Tagged<JSObject>, false, 8, Tagged<JSObject>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_object_hasher_6(p0: usize, p1: usize) -> usize {
    invoke_object_usize::<ObjectHasher, Tagged<String>, false, 8, Tagged<String>>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_retry_custom_allocate_closure(p0: usize) -> bool {
    invoke_object::<bool, RetryCustomAllocateClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_wasm_stack_entry_wrapper_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_build_wasm_stack_entry_wrapper_closure_2(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_out_of_line_allocate_impl_closure(p0: usize) -> bool {
    invoke_object_bool::<ObjectAllocatorOutOfLineAllocateImplClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_out_of_line_allocate_impl_closure_2(p0: usize) -> bool {
    invoke_object::<bool, ObjectAllocatorOutOfLineAllocateImplClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_new_js_dispatch_handle_closure(p0: usize) -> bool {
    invoke_object::<bool, NewJSDispatchHandleClosure<LocalFactory>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_new_js_dispatch_handle_closure_2(p0: usize) -> bool {
    invoke_object::<bool, NewJSDispatchHandleClosure<Factory>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_allocate_raw_slow_path_closure(p0: usize) -> bool {
    invoke_object::<bool, AllocateRawSlowPathClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_collect_garbage_with_retry_closure(p0: usize) -> bool {
    invoke_object::<bool, CollectGarbageWithRetryClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_allocate_external_backing_store_closure(p0: usize) -> bool {
    invoke_object_bool::<AllocateExternalBackingStoreClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_get_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<*mut BranchBuilder<MaglevGraphBuilder>, BranchResult, MaglevGraphBuilderTryReduceReflectGetClosure>(
        rt::same_bytes(p0),
        p1,
    ) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_get_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceReflectGetClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_get_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceReflectGetClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_has_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<*mut BranchBuilder<MaglevGraphBuilder>, BranchResult, MaglevGraphBuilderTryReduceReflectHasClosure>(
        rt::same_bytes(p0),
        p1,
    ) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_has_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceReflectHasClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_reflect_has_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceReflectHasClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_call_known_js_function_closure(p0: usize, p1: i32) -> ReduceResult {
    invoke_object_3::<i32, ReduceResult, MaglevGraphBuilderBuildCallKnownJSFunctionClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_build_call_known_js_function_closure_2(p0: usize, p1: i32) -> ReduceResult {
    invoke_object_3::<i32, ReduceResult, MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_construct_array_constructor_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result_3(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::UnmappedArguments as u8 }>,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object_build_virtual_arguments_object_closure::<{ CreateArgumentsType::RestParameter as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object_build_virtual_arguments_object_closure::<{ CreateArgumentsType::MappedArguments as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_build_virtual_arguments_object_closure::<{ CreateArgumentsType::UnmappedArguments as u8 }>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_5(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::UnmappedArguments as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_6(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::MappedArguments as u8 }>,
        ValueNode,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceGetIteratorClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceGetIteratorClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceGetIteratorClosure_4>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryReduceGetIteratorClosure_5,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryReduceGetIteratorClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_get_iterator_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryReduceGetIteratorClosure_6,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<*mut BranchBuilder<MaglevGraphBuilder>, BranchResult, TryReduceArrayIteratorForOfNextClosure_2>(
        rt::same_bytes(p0),
        p1,
    ) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, TryReduceArrayIteratorForOfNextClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, TryReduceArrayIteratorForOfNextClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_for_of_next_fallback_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<*mut BranchBuilder<MaglevGraphBuilder>, BranchResult, BuildForOfNextFallbackClosure_2>(
        rt::same_bytes(p0),
        p1,
    ) as i32
}

pub unsafe fn invoke_object_plain_build_for_of_next_fallback_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, BuildForOfNextFallbackClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_for_of_next_fallback_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, BuildForOfNextFallbackClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildNewConsStringClosure_4,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildNewConsStringClosure, ValueNode>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildNewConsStringClosure_5>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildNewConsStringClosure_6,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildNewConsStringClosure_2, ValueNode>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_new_cons_string_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildNewConsStringClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2, ValueNode>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_type_of_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, ValueNode>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_6(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_7(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_named_access_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryBuildNamedAccessClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_string_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_string_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_string_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildElementAccessOnStringClosure, RootConstant>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_typed_array_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure, RootConstant>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result(
    p0: usize,
) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result_2(
    p0: usize,
) -> ReduceResult {
    invoke_object_reduce_result::<MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure, RootConstant>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result_3(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result_2(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_branch_result(
    p0: usize,
    p1: *mut BranchBuilder<MaglevGraphBuilder>,
) -> i32 {
    invoke_object_3::<
        *mut BranchBuilder<MaglevGraphBuilder>,
        BranchResult,
        MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    >(rt::same_bytes(p0), p1) as i32
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_6(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_set_private_field_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, VisitSetPrivateFieldClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_set_keyed_property_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, VisitSetKeyedPropertyClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_visit_define_keyed_own_property_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, VisitDefineKeyedOwnPropertyClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_for_each_closure_lazy_deopt_frame_scope(
    p0: *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_value_node::<
        MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayForEachClosure,
    >(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn invoke_object_plain_try_reduce_array_for_each_closure_eager_deopt_frame_scope(
    p0: *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_value_node::<
        MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    >(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_reduce_result_void_ptr(
    p0: usize,
    p1: *mut ValueNode,
) -> ReduceResult {
    invoke_object_3::<*mut ValueNode, ReduceResult, MaglevGraphBuilderTryReduceArrayMapClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_reduce_result_value_node(
    p0: usize,
    p1: *mut ValueNode,
    p2: *mut ValueNode,
) -> ReduceResult {
    invoke_object_void_ptr_reduce_result::<MaglevGraphBuilderTryReduceArrayMapClosure_2>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_lazy_deopt_frame_scope(
    p0: *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_value_node::<
        MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayMapClosure_3,
    >(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn invoke_object_plain_try_reduce_array_map_closure_eager_deopt_frame_scope(
    p0: *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    invoke_object_value_node::<
        MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        MaglevGraphBuilderTryReduceArrayMapClosure_4,
    >(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn invoke_object_plain_try_reduce_collection_iterator_prototype_next_closure(
    p0: usize,
    p1: *mut ValueNode,
    p2: *mut ValueNode,
) -> ReduceResult {
    invoke_object_void_ptr_reduce_result::<TryReduceCollectionIteratorPrototypeNextClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_visit_call_closure(p0: usize, p1: i32) -> ReduceResult {
    invoke_object_3::<i32, ReduceResult, VisitCallClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_remove_peeled_body_values_from_backedge_knas_closure(
    p0: usize,
    p1: *mut ValueNode,
) -> bool {
    invoke_object_3::<*mut ValueNode, bool, RemovePeeledBodyValuesFromBackedgeKNAsClosure>(rt::same_bytes(p0), p1)
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_7(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_6(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_8(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_with_array_iteration_args_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_6(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_7(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_8(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_10(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_9(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_11(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_array_prototype_at_closure_12(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>>(rt::same_bytes(
        p0,
    ))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_max_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_min_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_6(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_7(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_int32_sign_closure_8(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_6(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_5(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_8(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_build_float64_sign_closure_7(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_at_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<
        MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
        RootConstant,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_2(p0: usize) -> ReduceResult {
    invoke_object_reduce_result::<MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>, RootConstant>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_4(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>>(
        rt::same_bytes(p0),
    )
}

pub unsafe fn invoke_object_plain_try_reduce_string_prototype_slice_closure_3(p0: usize) -> ReduceResult {
    invoke_object::<
        ReduceResult,
        MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    >(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_allocate_and_partially_commit_memory_closure(p0: usize) -> bool {
    invoke_object::<bool, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_try_allocate_and_partially_commit_memory_closure_2(p0: usize) -> bool {
    invoke_object::<bool, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_skip_until_one_of_masked3_closure(p0: usize, p1: u8, p2: u8) {
    invoke_object_void_ptr_void::<Register, Register, SkipUntilOneOfMasked3Closure>(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
    )
}

pub unsafe fn invoke_object_plain_skip_until_bit_in_table_closure(p0: usize, p1: u8, p2: u8) {
    invoke_object_void_ptr_void::<Register, Register, SkipUntilBitInTableClosure>(
        rt::same_bytes(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
    )
}

pub unsafe fn invoke_object_plain_iterate_wasm_fx_roots_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, IterateWasmFXRootsClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_get_buffer_size_and_alignment_for_closure_2(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, GetBufferSizeAndAlignmentForClosure<CanonicalValueType>>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_get_buffer_size_and_alignment_for_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, GetBufferSizeAndAlignmentForClosure<ValueType>>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_cont_bind_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, ContBindClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_unpack_resume_returns_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, UnpackResumeReturnsClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_resume_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, ResumeClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_resume_handler_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, ResumeHandlerClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_switch_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, TurboshaftGraphBuildingInterfaceSwitchClosure>(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn invoke_object_plain_suspend_closure(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, TurboshaftGraphBuildingInterfaceSuspendClosure>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_suspend_closure_2(p0: usize, p1: usize, p2: i32) {
    invoke_object_void_ptr_void::<usize, i32, TurboshaftGraphBuildingInterfaceSuspendClosure_2>(
        rt::same_bytes(p0),
        p1,
        p2,
    )
}

pub unsafe fn invoke_object_plain_new_native_module_closure(p0: usize) -> bool {
    invoke_object::<bool, NewNativeModuleClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_maglev_graph_builder_closure(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderClosure>(rt::same_bytes(p0))
}

pub unsafe fn invoke_object_plain_maglev_graph_builder_closure_2(p0: usize) -> ReduceResult {
    invoke_object::<ReduceResult, MaglevGraphBuilderClosure_2>(rt::same_bytes(p0))
}
