// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/source_location

use crate::include::cppgc::persistent;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::AllocateSeqTwoByteStringValue;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::maglev::maglev_assembler::{
    EmitEagerDeoptIfNotSmiValue, EmitEagerDeoptIfSmiValue, EmitEagerDeoptIfValue, EmitEagerDeoptValue,
    JumpToDeferredIfValue, JumpToDeferredIfValue_2, JumpToDeferredIfValue_3, JumpToDeferredIfValue_4, MaglevAssembler,
    ZoneLabelRef,
};
use crate::src::maglev::maglev_code_generator::{
    ContinueEmitMoveChainValue, ContinueEmitMoveChainValue_2, ContinueEmitMoveChainValue_3,
    ContinueEmitMoveChainValue_4, ContinueEmitMoveChainValue_5, ProcessValue, ProcessValue_2, ProcessValue_3,
    ProcessValue_4, ProcessValue_5, ProcessValue_6, StartEmitMoveChainValue, StartEmitMoveChainValue_2,
};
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
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node,
    NumberToString, ObjectIsArray, ProcessWasmArgument, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn,
    RegisterInput, RegisterSnapshot, RestLength, Retain, Return, ReturnedValue, RootConstant,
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
    UpdateJSArrayLength, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::objects::objects::ObjectConversion;
use std::ptr;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1028_VALUE, SOURCE_LOCATION_IMPL_1108_VALUE, SOURCE_LOCATION_IMPL_1109_VALUE,
    SOURCE_LOCATION_IMPL_1120_VALUE, SOURCE_LOCATION_IMPL_1138_VALUE, SOURCE_LOCATION_IMPL_1162_VALUE,
    SOURCE_LOCATION_IMPL_1192_VALUE, SOURCE_LOCATION_IMPL_1244_VALUE, SOURCE_LOCATION_IMPL_1286_VALUE,
    SOURCE_LOCATION_IMPL_1295_VALUE, SOURCE_LOCATION_IMPL_1318_VALUE, SOURCE_LOCATION_IMPL_1320_VALUE,
    SOURCE_LOCATION_IMPL_1334_VALUE, SOURCE_LOCATION_IMPL_1335_VALUE, SOURCE_LOCATION_IMPL_1342_VALUE,
    SOURCE_LOCATION_IMPL_1380_VALUE, SOURCE_LOCATION_IMPL_1387_VALUE, SOURCE_LOCATION_IMPL_1435_VALUE,
    SOURCE_LOCATION_IMPL_1477_VALUE, SOURCE_LOCATION_IMPL_1495_VALUE, SOURCE_LOCATION_IMPL_1499_VALUE,
    SOURCE_LOCATION_IMPL_1502_VALUE, SOURCE_LOCATION_IMPL_1544_VALUE, SOURCE_LOCATION_IMPL_1562_VALUE,
    SOURCE_LOCATION_IMPL_1571_VALUE, SOURCE_LOCATION_IMPL_1590_VALUE, SOURCE_LOCATION_IMPL_1591_VALUE,
    SOURCE_LOCATION_IMPL_1602_VALUE, SOURCE_LOCATION_IMPL_1614_VALUE, SOURCE_LOCATION_IMPL_1634_VALUE,
    SOURCE_LOCATION_IMPL_1644_VALUE, SOURCE_LOCATION_IMPL_1716_VALUE, SOURCE_LOCATION_IMPL_1740_VALUE,
    SOURCE_LOCATION_IMPL_1773_VALUE, SOURCE_LOCATION_IMPL_1774_VALUE, SOURCE_LOCATION_IMPL_1810_VALUE,
    SOURCE_LOCATION_IMPL_1816_VALUE, SOURCE_LOCATION_IMPL_1838_VALUE, SOURCE_LOCATION_IMPL_1870_VALUE,
    SOURCE_LOCATION_IMPL_1879_VALUE, SOURCE_LOCATION_IMPL_1909_VALUE, SOURCE_LOCATION_IMPL_1910_VALUE,
    SOURCE_LOCATION_IMPL_1939_VALUE, SOURCE_LOCATION_IMPL_1996_VALUE, SOURCE_LOCATION_IMPL_954_VALUE,
    SOURCE_LOCATION_IMPL_981_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::lib::memory::{ConstructAtValue, ConstructAtValue_2};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{Large, Small};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{GCed, Parent};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::{
    CallOnForegroundThreadValue, DefaultPlatformWithMockTime,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::cross_thread_persistent::{BasicCrossThreadPersistent, ToValue};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_collections_gen::{
    CallValue, CallValue_2, NextSkipHashTableHolesValue, TryLookupOrderedHashTableIndexValue,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_string_gen::CopyStringCharactersValue;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{
    AllocateOrderedHashTableWithCapacityValue, AllocateOrderedHashTableWithCapacityValue_2,
    AllocateOrderedHashTableWithCapacityValue_3, AllocateOrderedHashTableWithCapacityValue_4,
    AllocateOrderedHashTableWithCapacityValue_5, BuildFastLoopValue, CalculateNewElementsCapacityValue,
    CopyFixedArrayElementsValue, CopyFixedArrayElementsValue_2, ExtractFixedArrayValue, ExtractFixedArrayValue_2,
    ExtractFixedArrayValue_3, ExtractFixedDoubleArrayFillingHolesValue, ExtractFixedDoubleArrayFillingHolesValue_2,
    ExtractToFixedArrayValue, ExtractToFixedArrayValue_2, LookupBinaryValue, LookupBinaryValue_2, LookupLinearValue,
    LookupValue, NameDictionaryLookupValue, NameDictionaryLookupValue_2, NameDictionaryLookupValue_3,
    NameDictionaryLookupValue_4, NameDictionaryLookupValue_5,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{IntPtrT, RawPtrT, UintPtrT};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::traced_handles::{ClearWeaknessProcessor, ComputeWeaknessProcessor, RunValue};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::descriptor_array::DescriptorArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, SimpleNameDictionary};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hash_table::NameToIndexHashTable;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::String;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::transitions::TransitionArray;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_code_stub_assembler::{
    TestDictionaryAllocationValue, TestEntryToIndexValue, TestNameDictionaryLookupValue,
    TestNameDictionaryLookupValue_2, TestNameDictionaryLookupValue_3, TestNameDictionaryLookupValue_4,
    TestNameDictionaryLookupValue_5, TestNameDictionaryLookupValue_6,
};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    InterGenerationalPointerTestValue, TestBodyValue, TestBodyValue_2, TestBodyValue_3, TestBodyValue_4,
    TestRememberedSetInvalidationValue,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct source_location {
    pub __ptr: *const source_location_impl,
}

/// The names source_location::__impl, _M_file_name, _M_function_name, _M_line, and _M_column
/// are hard-coded in the compiler and must not be changed here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct source_location_impl {
    pub _m_file_name: *const i8,
    pub _m_function_name: *const i8,
    pub _m_line: u32,
    pub _m_column: u32,
}

pub static SOURCE_LOCATION_IMPL_504_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../include/cppgc/default-platform.h".as_ptr(), _m_function_name: c"virtual std::unique_ptr<cppgc::JobHandle> cppgc::DefaultPlatform::PostJob(cppgc::TaskPriority, std::unique_ptr<cppgc::JobTask>)".as_ptr(), _m_line: 51, _m_column: 26 });

pub static SOURCE_LOCATION_IMPL_714_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../include/cppgc/internal/persistent-node.h".as_ptr(),
    _m_function_name: c"PersistentNode *cppgc::internal::PersistentRegion::AllocateNode(void *, TraceRootCallback)"
        .as_ptr(),
    _m_line: 157,
    _m_column: 35,
});

pub static SOURCE_LOCATION_IMPL_746_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/baseline/baseline-assembler-inl.h".as_ptr(),
    _m_function_name: c"void v8::internal::baseline::BaselineAssembler::RecordComment(const char *)".as_ptr(),
    _m_line: 56,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_326_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/baseline/baseline-batch-compiler.cc".as_ptr(),
    _m_function_name: c"v8::internal::baseline::ConcurrentBaselineCompiler::ConcurrentBaselineCompiler(Isolate *)"
        .as_ptr(),
    _m_line: 196,
    _m_column: 47,
});

pub static SOURCE_LOCATION_IMPL_825_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/handler-table.cc".as_ptr(),
    _m_function_name: c"static int v8::internal::HandlerTable::EmitReturnTableStart(Assembler *)".as_ptr(),
    _m_line: 167,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_773_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/maglev-safepoint-table.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MaglevSafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
    _m_line: 178,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_525_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/safepoint-table.cc".as_ptr(),
    _m_function_name: c"void v8::internal::SafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
    _m_line: 489,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_824_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5407, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_106_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5419, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_804_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5435, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_447_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5451, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_393_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5523, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_352_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler-dispatcher/lazy-compile-dispatcher.cc".as_ptr(),
    _m_function_name: c"v8::internal::LazyCompileDispatcher::LazyCompileDispatcher(Isolate *, Platform *, size_t)"
        .as_ptr(),
    _m_line: 152,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_11_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler-dispatcher/lazy-compile-dispatcher.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::LazyCompileDispatcher::ScheduleIdleTaskFromAnyThread(const base::MutexGuard &)".as_ptr(),
    _m_line: 417,
    _m_column: 16,
});

pub static SOURCE_LOCATION_IMPL_318_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler-dispatcher/optimizing-compile-dispatcher.cc".as_ptr(),
    _m_function_name: c"void v8::internal::OptimizingCompileTaskExecutor::EnsureStarted()".as_ptr(),
    _m_line: 115,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_518_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 258,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_715_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 264,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_327_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 273,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_450_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 368,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_856_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/x64/code-generator-x64.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::compiler::CodeGenerator::AssembleArchDeoptBranch(Instruction *, BranchInfo *)".as_ptr(),
    _m_line: 8142,
    _m_column: 8,
});

pub static SOURCE_LOCATION_IMPL_77_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/x64/code-generator-x64.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleConstructFrame()".as_ptr(),
    _m_line: 8613,
    _m_column: 8,
});

pub static SOURCE_LOCATION_IMPL_875_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/code-assembler.cc".as_ptr(),
    _m_function_name: c"TNode<Context> v8::internal::compiler::CodeAssembler::GetJSContextParameter()".as_ptr(),
    _m_line: 519,
    _m_column: 10,
});

pub static SOURCE_LOCATION_IMPL_741_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/compiler/turboshaft/machine-lowering-reducer-inl.h".as_ptr(), _m_function_name: c"Uninitialized<SeqTwoByteString> v8::internal::compiler::turboshaft::MachineLoweringReducer<v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>>::AllocateSeqTwoByteString(uint32_t, AllocationType) [Next = v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>]".as_ptr(), _m_line: 4523, _m_column: 20 });

pub static SOURCE_LOCATION_IMPL_750_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _m_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = int]".as_ptr(), _m_line: 641, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_390_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _m_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = long]".as_ptr(), _m_line: 641, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_319_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::FutexEmulation::NotifyAsyncWaiter(FutexWaitListNode *)".as_ptr(),
    _m_line: 210,
    _m_column: 38,
});

pub static SOURCE_LOCATION_IMPL_366_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/isolate.cc".as_ptr(),
    _m_function_name: c"v8::internal::Isolate::Isolate(IsolateGroup *)".as_ptr(),
    _m_line: 4855,
    _m_column: 10,
});

pub static SOURCE_LOCATION_IMPL_347_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/isolate.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Isolate::RegisterMicrotaskQueue(MicrotaskQueue *)".as_ptr(),
    _m_line: 5118,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_640_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/extensions/gc-extension.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::GCExtension::GC(const v8::FunctionCallbackInfo<v8::Value> &)"
        .as_ptr(),
    _m_line: 314,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_19_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/handles/global-handles.cc".as_ptr(),
    _m_function_name: c"void v8::internal::GlobalHandles::PostGarbageCollectionProcessing(v8::GCCallbackFlags)"
        .as_ptr(),
    _m_line: 896,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_533_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _m_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ClearWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ClearWeaknessProcessor]".as_ptr(), _m_line: 498, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_523_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _m_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ComputeWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ComputeWeaknessProcessor]".as_ptr(), _m_line: 498, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_284_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/array-buffer-sweeper.cc".as_ptr(), _m_function_name: c"v8::internal::ArrayBufferSweeper::SweepingState::SweepingState(Heap *, ArrayBufferList, ArrayBufferList, ArrayBufferSweeper::SweepingType, ArrayBufferSweeper::TreatAllYoungAsPromoted, uint64_t)".as_ptr(), _m_line: 248, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_392_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/collection-barrier.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::CollectionBarrier::TryRequestGC(RequestedGCKind)".as_ptr(),
    _m_line: 118,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_96_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)".as_ptr(),
    _m_line: 683,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_455_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)".as_ptr(),
    _m_line: 694,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_338_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
    _m_function_name: c"static CagedHeap::Reservation cppgc::internal::CagedHeap::ReserveCagedHeap(PageAllocator &)"
        .as_ptr(),
    _m_line: 150,
    _m_column: 24,
});

pub static SOURCE_LOCATION_IMPL_283_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
    _m_function_name: c"static void cppgc::internal::CagedHeap::CommitAgeTable(PageAllocator &)".as_ptr(),
    _m_line: 226,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_693_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/gc-invoker.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::GCInvoker::GCInvokerImpl::GCTask::Post(GarbageCollector *, cppgc::TaskRunner *, GCConfig)".as_ptr(), _m_line: 52, _m_column: 15 });

pub static SOURCE_LOCATION_IMPL_655_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _m_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _m_line: 132, _m_column: 13 });

pub static SOURCE_LOCATION_IMPL_522_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _m_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _m_line: 134, _m_column: 13 });

pub static SOURCE_LOCATION_IMPL_221_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _m_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _m_line: 196, _m_column: 19 });

pub static SOURCE_LOCATION_IMPL_31_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _m_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _m_line: 230, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_129_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/persistent-node.cc".as_ptr(),
    _m_function_name: c"void cppgc::internal::PersistentRegionBase::RefillFreeList()".as_ptr(),
    _m_line: 70,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_836_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _m_line: 1463, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_67_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _m_line: 1466, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_189_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _m_function_name: c"virtual std::unique_ptr<JobHandle> v8::internal::(anonymous namespace)::CppgcPlatformAdapter::PostJob(TaskPriority, std::unique_ptr<JobTask>)".as_ptr(), _m_line: 194, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_645_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(),
    _m_function_name:
        c"virtual void v8::internal::(anonymous namespace)::CollectCustomSpaceStatisticsAtLastGCTask::Run()".as_ptr(),
    _m_line: 1307,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_138_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _m_function_name: c"void v8::internal::CppHeap::CollectCustomSpaceStatisticsAtLastGC(std::vector<cppgc::CustomSpaceIndex>, std::unique_ptr<CustomSpaceStatisticsReceiver>)".as_ptr(), _m_line: 1334, _m_column: 44 });

pub static SOURCE_LOCATION_IMPL_299_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::StressConcurrentAllocationTask::Schedule(Isolate *)".as_ptr(),
    _m_line: 5879,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_255_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::TaskOnContextDispose::TryPostJob(Heap *, size_t, GCEpoch)".as_ptr(),
    _m_line: 1691,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_449_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::TaskOnContextDispose::TryPostJob(Heap *, size_t, GCEpoch)".as_ptr(),
    _m_line: 1693,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_558_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Heap::ActivateMemoryReducerIfNeeded()".as_ptr(),
    _m_line: 3572,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_232_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Heap::MemoryPressureNotification(MemoryPressureLevel, bool)".as_ptr(),
    _m_line: 4010,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_173_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Heap::PostFinalizationRegistryCleanupTaskIfNeeded()".as_ptr(),
    _m_line: 7073,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_9_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/incremental-marking-job.cc".as_ptr(),
    _m_function_name: c"void v8::internal::IncrementalMarkingJob::ScheduleTask()".as_ptr(),
    _m_line: 67,
    _m_column: 32,
});

pub static SOURCE_LOCATION_IMPL_791_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/incremental-marking-job.cc".as_ptr(),
    _m_function_name: c"void v8::internal::IncrementalMarkingJob::ScheduleTask()".as_ptr(),
    _m_line: 69,
    _m_column: 32,
});

pub static SOURCE_LOCATION_IMPL_140_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/mark-compact.cc".as_ptr(), _m_function_name: c"size_t v8::internal::(anonymous namespace)::CreateAndExecuteEvacuationTasks(Heap *, MarkCompactCollector *, std::vector<std::pair<ParallelWorkItem, MutablePage *>>)".as_ptr(), _m_line: 4760, _m_column: 9 });

pub static SOURCE_LOCATION_IMPL_592_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/mark-compact.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MarkCompactCollector::ClearNonLiveReferences()".as_ptr(),
    _m_line: 3156,
    _m_column: 42,
});

pub static SOURCE_LOCATION_IMPL_630_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/mark-compact.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MarkCompactCollector::UpdatePointersAfterEvacuation()".as_ptr(),
    _m_line: 5574,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_540_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-balancer.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryBalancer::PostHeartbeatTask()".as_ptr(),
    _m_line: 105,
    _m_column: 37,
});

pub static SOURCE_LOCATION_IMPL_239_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryMeasurement::ScheduleGCTask(v8::MeasureMemoryExecution)".as_ptr(),
    _m_line: 330,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_102_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryMeasurement::ScheduleGCTask(v8::MeasureMemoryExecution)".as_ptr(),
    _m_line: 332,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_135_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryMeasurement::ScheduleReportingTask()".as_ptr(),
    _m_line: 272,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_341_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-pool.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryPool::PostDelayedReleaseTask(Isolate *, base::TimeDelta)".as_ptr(),
    _m_line: 504,
    _m_column: 29,
});

pub static SOURCE_LOCATION_IMPL_515_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-pool.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryPool::PostDelayedReleaseTask(Isolate *, base::TimeDelta)".as_ptr(),
    _m_line: 509,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_657_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-reducer.cc".as_ptr(),
    _m_function_name: c"void v8::internal::LimitBasedMemoryReducer::ScheduleTimer(base::TimeDelta)".as_ptr(),
    _m_line: 282,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_475_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-reducer.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryReducer::ScheduleTimer(double)".as_ptr(),
    _m_line: 248,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_637_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/minor-gc-job.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MinorGCJob::TryScheduleTask()".as_ptr(),
    _m_line: 149,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_377_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/safepoint.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::IsolateSafepoint::InitiateGlobalSafepointScope(Isolate *, PerClientSafepointData *)"
            .as_ptr(),
    _m_line: 107,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_247_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ScavengerCollector::CollectGarbage()".as_ptr(),
    _m_line: 1769,
    _m_column: 71,
});

pub static SOURCE_LOCATION_IMPL_493_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::ScavengerCollector::QuarantinedPageSweeper::StartSweeping(const PinnedObjects &&)".as_ptr(),
    _m_line: 1453,
    _m_column: 43,
});

pub static SOURCE_LOCATION_IMPL_717_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::Resume() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _m_line: 389, _m_column: 43 });

pub static SOURCE_LOCATION_IMPL_52_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _m_line: 356, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_751_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMinor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMinor]".as_ptr(), _m_line: 356, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_411_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/inspected-context.cc".as_ptr(), _m_function_name: c"static void v8_inspector::InspectedContext::WeakCallbackData::resetContext(const v8::WeakCallbackInfo<WeakCallbackData> &)".as_ptr(), _m_line: 45, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_409_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-console.cc".as_ptr(), _m_function_name: c"v8_inspector::V8Console::CommandLineAPIScope::CommandLineAPIScope(v8::Local<v8::Context>, v8::Local<v8::Object>, v8::Local<v8::Object>)".as_ptr(), _m_line: 1125, _m_column: 7 });

pub static SOURCE_LOCATION_IMPL_152_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-debugger.cc".as_ptr(),
    _m_function_name: c"v8_inspector::V8Debugger::V8Debugger(v8::Isolate *, V8InspectorImpl *)".as_ptr(),
    _m_line: 79,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_793_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(),
    _m_function_name:
        c"virtual void v8_inspector::V8HeapProfilerAgentImpl::collectGarbage(std::unique_ptr<CollectGarbageCallback>)"
            .as_ptr(),
    _m_line: 302,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_17_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(), _m_function_name: c"virtual void v8_inspector::V8HeapProfilerAgentImpl::takeHeapSnapshot(std::optional<bool>, std::optional<bool>, std::optional<bool>, std::optional<bool>, std::unique_ptr<TakeHeapSnapshotCallback>)".as_ptr(), _m_line: 381, _m_column: 16 });

pub static SOURCE_LOCATION_IMPL_781_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-inspector-impl.cc".as_ptr(),
    _m_function_name: c"protocol::Response v8_inspector::V8InspectorImpl::EvaluateScope::setTimeout(double)".as_ptr(),
    _m_line: 585,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_654_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-inspector-impl.cc".as_ptr(),
    _m_function_name: c"v8_inspector::V8InspectorImpl::V8InspectorImpl(v8::Isolate *, V8InspectorClient *)".as_ptr(),
    _m_line: 65,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_108_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-inspector-session-impl.cc".as_ptr(), _m_function_name: c"v8_inspector::V8InspectorSessionImpl::V8InspectorSessionImpl(V8InspectorImpl *, int, int, V8Inspector::ManagedChannel *, StringView, V8Inspector::ClientTrustLevel, std::shared_ptr<V8DebuggerBarrier>, V8EmbedderState)".as_ptr(), _m_line: 114, _m_column: 7 });

pub static SOURCE_LOCATION_IMPL_231_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/libplatform/default-job.cc".as_ptr(),
    _m_function_name: c"void v8::platform::DefaultJobState::CallOnWorkerThread(TaskPriority, std::unique_ptr<Task>)"
        .as_ptr(),
    _m_line: 217,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_111_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _m_function_name: c"virtual void v8::platform::DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, double, const SourceLocation &)".as_ptr(), _m_line: 241, _m_column: 40 });

pub static SOURCE_LOCATION_IMPL_792_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _m_function_name: c"virtual void v8::platform::DefaultPlatform::PostTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, const SourceLocation &)".as_ptr(), _m_line: 228, _m_column: 40 });

pub static SOURCE_LOCATION_IMPL_401_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/logging/metrics.cc".as_ptr(),
    _m_function_name: c"void v8::internal::metrics::Recorder::Delay(std::unique_ptr<Recorder::DelayedEventBase> &&)"
        .as_ptr(),
    _m_line: 56,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_66_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-assembler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::maglev::MaglevAssembler::ToBoolean(Register, CheckType, ZoneLabelRef, ZoneLabelRef, bool)"
            .as_ptr(),
    _m_line: 175,
    _m_column: 7,
});

pub static SOURCE_LOCATION_IMPL_527_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_471_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_33_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_331_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_176_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_513_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_72_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_480_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_47_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_376_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_574_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_254_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_293_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_596_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_339_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_809_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_605_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_38_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_769_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_236_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_608_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_445_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_672_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_263_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _m_line: 1171, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_699_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 1171, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_383_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_302_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_871_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_673_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_535_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_704_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_323_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_153_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_21_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_716_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_840_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_862_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_452_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_616_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"BlockProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::PreProcessBasicBlock(BasicBlock *)".as_ptr(), _m_line: 829, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_298_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Abort]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_279_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_90_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_172_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_473_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_668_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_30_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_870_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_587_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_667_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertEscapeAnalysisElided]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_762_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_396_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertPeeled]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_249_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_265_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_724_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_468_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_260_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_210_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_198_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_290_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_325_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_604_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_75_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_163_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_453_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_436_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_37_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfHoleyFloat64ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_632_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32BitwiseAndNonZero]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_827_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_531_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_465_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfIntPtrToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_258_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfJSReceiver]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_99_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfReferenceEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_713_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfRootConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_242_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_628_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_71_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfTypedArrayBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_548_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUint32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_133_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndefinedOrNull]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_132_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndetectable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_570_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_497_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_519_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_421_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_728_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_541_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_309_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_107_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_789_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_137_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_615_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_92_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_61_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_723_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_678_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_484_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_321_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_576_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_774_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_117_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_530_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_720_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_718_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_651_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_404_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_507_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_434_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_336_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_784_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_823_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_28_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_694_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_849_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_84_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_606_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_556_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_835_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckCacheIndicesNotCleared]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_787_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_271_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_204_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_610_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_171_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDetectableCallable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_815_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDynamicValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_4_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_642_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64SameValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_83_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_612_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_501_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64NotHoleOrUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_363_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHomomorphicMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_863_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_179_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32Condition]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_185_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_59_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckIntPtrIsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_805_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_582_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_29_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaglevType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_98_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithAlreadyLoadedMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_624_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_461_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_126_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_506_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_97_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_313_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_546_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_796_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_603_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_320_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_841_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_68_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_821_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_147_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_562_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_202_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_441_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_148_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_759_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_477_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_509_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_458_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_666_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_192_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_93_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_273_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_726_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_169_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_227_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_779_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_379_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_276_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_156_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_569_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_479_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_609_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_308_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_795_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_756_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_638_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_567_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_721_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_36_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_7_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_39_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_829_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_464_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_588_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_671_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_457_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_81_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_472_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_524_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_834_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_719_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_664_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_476_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_73_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_16_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_63_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_544_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_100_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_478_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_356_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_348_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_456_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_591_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_85_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_505_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_208_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_722_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_749_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckpointedJump]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_209_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_808_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_14_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstantGapMove]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_532_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_292_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_177_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_50_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_333_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_643_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_833_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_54_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_365_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_858_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_191_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_466_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_470_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_790_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_115_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_250_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_565_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_354_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_735_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_641_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_545_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_235_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_109_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_182_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_813_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_167_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_874_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_772_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_289_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Dead]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_285_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DebugBreak]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_15_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_199_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_233_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_581_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_691_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_613_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_224_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_802_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_256_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_12_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_94_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_659_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_69_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_406_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_262_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_869_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_838_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_422_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_407_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_412_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_537_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_297_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_844_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_40_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_432_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_757_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_381_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_589_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_370_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_460_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_48_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_843_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_812_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_346_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_8_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_826_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_41_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_579_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_397_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_810_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_702_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_753_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_454_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_859_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_580_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_622_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_712_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_364_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_743_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_658_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_228_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_768_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_212_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_520_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_614_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_754_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_492_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_175_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_711_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_873_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_636_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_340_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_419_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_690_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_560_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_217_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_830_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_408_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FulfillPromise]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_64_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FunctionEntryStackCheck]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_207_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GapMove]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_315_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_186_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_282_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorStore]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_819_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_692_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_161_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_660_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_123_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_860_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_670_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_736_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_32_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_700_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_601_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_797_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_739_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_369_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_653_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_503_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_661_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_758_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_584_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_551_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_35_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_395_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_771_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_307_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_788_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_164_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_112_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_767_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_872_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_166_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_850_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_291_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_586_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_400_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_121_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_553_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_861_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_680_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_510_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_857_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_371_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_223_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_274_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_211_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_344_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_459_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_3_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_448_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_557_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_49_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_594_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_76_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_599_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_345_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_301_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HandleNoHeapWritesInterrupt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_740_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_474_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_335_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_446_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_5_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_801_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_820_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_206_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_665_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_240_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_727_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_44_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_494_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_225_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_451_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_462_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_398_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_122_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_145_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_306_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_776_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_652_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_215_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_116_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_602_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_378_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_200_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_577_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_286_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_6_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_696_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_322_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_683_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_593_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_267_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_706_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_385_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_174_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_647_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_832_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_243_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_627_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_120_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_866_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_342_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_744_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_496_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_79_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_195_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_391_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_867_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_89_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_387_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_542_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_403_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_837_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_427_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_259_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_413_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_656_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_110_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_134_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_730_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_358_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_53_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_205_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_554_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_529_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_420_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_499_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_864_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_517_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_51_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_168_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_337_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_160_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_620_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_734_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_95_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_303_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_23_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_128_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::JumpLoop]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_101_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Jump]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_847_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_617_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_56_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_423_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_648_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_229_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_508_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_374_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_536_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_188_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_281_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_811_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_766_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_388_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_197_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_300_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_220_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_491_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_26_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_817_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_585_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_521_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_196_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_311_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_563_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_55_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_280_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_425_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_733_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_705_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_357_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_855_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_828_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_86_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_244_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_831_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_57_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_485_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_372_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_58_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_469_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_822_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_312_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_334_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_595_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_270_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_373_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_650_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_568_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_384_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_368_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_305_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_375_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_252_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_157_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MajorGCForCompilerTesting]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_708_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_65_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_184_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_18_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_287_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_800_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_150_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_316_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_74_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_631_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_575_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_725_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_248_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_738_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_343_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_433_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_159_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_268_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_543_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_10_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForReturn]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_760_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_214_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_146_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_761_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_410_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Retain]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_162_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Return]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_226_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_114_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_646_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_430_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_698_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_782_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_482_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_674_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_304_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_623_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_350_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_34_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_590_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_288_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_853_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_272_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_440_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_118_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreContextSlotWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_314_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_703_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleDataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_552_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_443_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementNoWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_130_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_729_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_697_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_190_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedHoleyDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_45_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64ContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_701_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_679_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_424_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_547_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_814_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_486_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32ContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_775_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_170_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_201_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_597_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_362_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_405_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreSmiContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_634_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldNoWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_70_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_688_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTrustedPointerFieldWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_330_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_353_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_429_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_361_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_87_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_755_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_296_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_534_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_528_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_550_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_42_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_43_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_105_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_538_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_851_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_136_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_539_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Switch]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_803_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_246_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_498_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_526_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_418_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_219_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_663_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_689_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_230_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_355_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_559_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_257_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_639_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_764_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_349_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotCallable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_104_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotSuperConstructor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_625_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowReferenceErrorIfTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_583_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_402_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperNotCalledIfTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_203_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Throw]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_275_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_245_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_329_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_748_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_426_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_745_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_677_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_414_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_865_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_687_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_389_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_142_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_416_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionAndStoreArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_359_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_380_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_500_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_848_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Trap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_216_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_629_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_619_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_686_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_218_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_238_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_489_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_669_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_842_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_277_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_852_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_131_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_511_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_778_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_278_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_463_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_187_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_571_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_125_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_710_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TurbofanStaticAssert]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_332_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_747_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_119_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_786_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_310_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_845_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_234_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_103_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_676_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_799_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_785_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_382_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_854_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_684_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_149_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_124_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_783_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_770_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_626_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_495_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_566_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_60_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_572_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_481_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_662_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_807_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_431_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_241_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_27_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_564_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_806_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_794_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_264_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_483_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_22_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_549_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_88_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_685_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_487_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_818_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_514_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_765_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_144_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(DoubleRegister, RegisterState &) const".as_ptr(), _m_line: 1084, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_394_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(Register, RegisterState &) const".as_ptr(), _m_line: 1060, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_143_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_516_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_709_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_194_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_13_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_317_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_251_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_417_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_780_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_816_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_621_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_763_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_490_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_165_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_180_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_181_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_512_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_151_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_846_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitCode()".as_ptr(),
    _m_line: 1860,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_46_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
    _m_line: 1939,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_633_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
    _m_line: 1964,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_444_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitMaterialisationsAndPushResults(const MoveVector &, bool) const".as_ptr(), _m_line: 689, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_561_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitPopMaterialisedResults(const MoveVector &, bool, Register) const".as_ptr(), _m_line: 713, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_695_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 598, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_324_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 601, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_675_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 607, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_798_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1013, _m_column: 16 });

pub static SOURCE_LOCATION_IMPL_437_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1026, _m_column: 14 });

pub static SOURCE_LOCATION_IMPL_868_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1069, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_360_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 978, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_742_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 998, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_20_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_682_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_141_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_644_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_158_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_62_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_707_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_752_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_649_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_439_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_435_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_386_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_253_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitDeferredCode()".as_ptr(),
    _m_line: 1901,
    _m_column: 10,
});

pub static SOURCE_LOCATION_IMPL_578_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitExceptionHandlerTrampolines()".as_ptr(),
    _m_line: 2000,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_598_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevCodeGenerator::EmitRetainedObjects()".as_ptr(),
    _m_line: 2026,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_415_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-concurrent-dispatcher.cc".as_ptr(),
    _m_function_name: c"v8::internal::maglev::MaglevConcurrentDispatcher::MaglevConcurrentDispatcher(Isolate *)"
        .as_ptr(),
    _m_line: 368,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_600_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-concurrent-dispatcher.cc".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevConcurrentDispatcher::AwaitCompileJobs()".as_ptr(),
    _m_line: 427,
    _m_column: 43,
});

pub static SOURCE_LOCATION_IMPL_139_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)::(lambda)::operator()(MaglevAssembler *, ZoneLabelRef, CheckedInternalizedString *, Register, Register) const".as_ptr(), _m_line: 7324, _m_column: 16 });

pub static SOURCE_LOCATION_IMPL_467_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)::(lambda)::operator()(MaglevAssembler *, ZoneLabelRef, CheckedInternalizedString *, Register, Register) const".as_ptr(), _m_line: 7337, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_154_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7808, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_428_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7827, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_213_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7314, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_82_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::StoreContextSlotWithWriteBarrier::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 4526, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_573_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/x64/maglev-assembler-x64-inl.h".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptStress(Label *)".as_ptr(),
    _m_line: 1105,
    _m_column: 3,
});

pub static SOURCE_LOCATION_IMPL_80_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/profiler/profile-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::CpuProfile::AddPath(base::TimeTicks, const ProfileStackTrace &, LineAndColumn, bool, base::TimeDelta, StateTag, EmbedderStateTag, const std::optional<uint64_t>, void *)".as_ptr(), _m_line: 679, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_127_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/profiler/tracing-cpu-profiler.cc".as_ptr(),
    _m_function_name: c"virtual void v8::internal::TracingCpuProfilerImpl::OnTraceDisabled()".as_ptr(),
    _m_line: 84,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_635_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/regexp/x64/regexp-macro-assembler-x64.h".as_ptr(),
    _m_function_name: c"virtual void v8::internal::regexp::RegExpMacroAssemblerX64::RecordComment(std::string_view)"
        .as_ptr(),
    _m_line: 123,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_193_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/baseline/x64/liftoff-assembler-x64-inl.h".as_ptr(), _m_function_name: c"void v8::internal::wasm::LiftoffAssembler::PatchPrepareStackFrame(int, SafepointTableBuilder *, bool, size_t, size_t)".as_ptr(), _m_line: 303, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_399_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(), _m_function_name: c"virtual bool v8::internal::wasm::AsyncStreamingProcessor::ProcessFunctionBody(base::Vector<const uint8_t>, uint32_t)".as_ptr(), _m_line: 3209, _m_column: 66 });

pub static SOURCE_LOCATION_IMPL_839_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
        .as_ptr(),
    _m_line: 3480,
    _m_column: 61,
});

pub static SOURCE_LOCATION_IMPL_155_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
        .as_ptr(),
    _m_line: 3485,
    _m_column: 56,
});

pub static SOURCE_LOCATION_IMPL_328_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerCachingAfterTimeout()".as_ptr(),
    _m_line: 4140,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_777_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerOutstandingCallbacks()".as_ptr(),
    _m_line: 4061,
    _m_column: 33,
});

pub static SOURCE_LOCATION_IMPL_269_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartBackgroundTask()".as_ptr(),
    _m_line: 2848,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_294_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartBackgroundTask()".as_ptr(),
    _m_line: 2851,
    _m_column: 53,
});

pub static SOURCE_LOCATION_IMPL_438_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartForegroundTask()".as_ptr(),
    _m_line: 2832,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_91_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/module-decoder.cc".as_ptr(), _m_function_name: c"WasmError v8::internal::wasm::ValidateFunctions(const WasmModule *, WasmEnabledFeatures, base::Vector<const uint8_t>, WasmDetectedFeatures *)".as_ptr(), _m_line: 584, _m_column: 71 });

pub static SOURCE_LOCATION_IMPL_261_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-instantiate.cc".as_ptr(),
    _m_function_name:
        c"static void v8::internal::wasm::(anonymous namespace)::WriteOutPGOTask::Schedule(std::weak_ptr<NativeModule>)"
            .as_ptr(),
    _m_line: 1024,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_731_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::wasm::WasmEngine::LogWrapperCode(WasmCode *)".as_ptr(),
    _m_line: 1466,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_618_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::WasmEngine::ClearWeakScriptHandle(Isolate *, std::unique_ptr<Address *>)".as_ptr(),
    _m_line: 572,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_266_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::WasmEngine::LogCode(base::Vector<WasmCode *>)".as_ptr(),
    _m_line: 1421,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_367_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::WasmEngine::TriggerGC(int8_t)".as_ptr(),
    _m_line: 1971,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_237_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-serialization.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::NativeModuleDeserializer::Read(Reader *)".as_ptr(),
    _m_line: 924,
    _m_column: 69,
});

pub static SOURCE_LOCATION_IMPL_732_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::Object::Conversion, v8::internal::Register, v8::internal::Register, v8::internal::maglev::ToNumberOrNumeric *, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::Object::Conversion, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::ToNumberOrNumeric *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_607_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::Register, v8::internal::Register, v8::internal::Register, v8::internal::Register, v8::internal::maglev::StoreContextSlotWithWriteBarrier *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::StoreContextSlotWithWriteBarrier *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_351_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::Register, v8::internal::Register, v8::internal::maglev::LoadContextSlot *, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::LoadContextSlot *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_611_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::XMMRegister, v8::internal::Register, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::XMMRegister &, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_442_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, int, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, int &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_24_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, v8::internal::Register, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_183_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Register, v8::internal::Register, v8::internal::Register, v8::internal::Register, v8::internal::maglev::HasInPrototypeChain *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::ZoneLabelRef), Args = <const v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::HasInPrototypeChain *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_178_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::maglev::ZoneLabelRef, v8::internal::Register, v8::internal::Register, v8::internal::Register), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_502_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ThrowReferenceErrorIfTdzHole *), Args = <v8::internal::maglev::ThrowReferenceErrorIfTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_488_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole *), Args = <v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_113_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ThrowSuperNotCalledIfTdzHole *), Args = <v8::internal::maglev::ThrowSuperNotCalledIfTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_222_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::Register, v8::internal::Register, v8::internal::maglev::Int32ModulusWithOverflow *), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_737_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::Register, v8::internal::Register, v8::internal::maglev::RegisterSnapshot), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::RegisterSnapshot &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_681_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::Register, v8::internal::maglev::Int32DivideWithOverflow *), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32DivideWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_295_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::Register, v8::internal::maglev::Int32ModulusWithOverflow *), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_78_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::FunctionEntryStackCheck *, v8::internal::Builtin, int), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::FunctionEntryStackCheck *, v8::internal::Builtin &, const int &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_555_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::Node *, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::Node *&, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

pub static SOURCE_LOCATION_IMPL_25_VALUE: rt::Const<source_location_impl> = rt::Const::new(unsafe {
    source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function, Args &&...) [Function = void (*)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::ZoneLabelRef, v8::internal::Register), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &>]".as_ptr(), _m_line: 261, _m_column: 5 }
});

impl source_location {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr: ptr::null() } }

    #[inline]
    pub unsafe fn line(self) -> u32 { if !self.__ptr.is_null() { (*self.__ptr)._m_line } else { 0 } }

    #[inline]
    pub unsafe fn file_name(self) -> *const i8 {
        if !self.__ptr.is_null() { (*self.__ptr)._m_file_name } else { rt::EMPTY.as_ptr() }
    }

    #[inline]
    pub unsafe fn function_name(self) -> *const i8 {
        if !self.__ptr.is_null() { (*self.__ptr)._m_function_name } else { rt::EMPTY.as_ptr() }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Parent as ToValue<StrongCrossThreadPersistentPolicy>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_597_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Parent as ToValue<WeakCrossThreadPersistentPolicy>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_113_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Parent as persistent::ToValue<StrongPersistentPolicy>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_14_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Parent as persistent::ToValue<WeakPersistentPolicy>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_366_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as CallValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_454_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as CallValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1335_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as CallValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_805_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as CallValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_813_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as NextSkipHashTableHolesValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1544_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as NextSkipHashTableHolesValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1138_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as TryLookupOrderedHashTableIndexValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_954_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as TryLookupOrderedHashTableIndexValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1996_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(RawPtrT as CopyStringCharactersValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_157_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(String as CopyStringCharactersValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_819_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as AllocateOrderedHashTableWithCapacityValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_412_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as AllocateOrderedHashTableWithCapacityValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_175_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as AllocateOrderedHashTableWithCapacityValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1495_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as AllocateOrderedHashTableWithCapacityValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1644_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashMap as AllocateOrderedHashTableWithCapacityValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1562_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as AllocateOrderedHashTableWithCapacityValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_436_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as AllocateOrderedHashTableWithCapacityValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_213_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as AllocateOrderedHashTableWithCapacityValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1614_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as AllocateOrderedHashTableWithCapacityValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_638_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashSet as AllocateOrderedHashTableWithCapacityValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1286_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedNameDictionary as AllocateOrderedHashTableWithCapacityValue_5: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1342_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedNameDictionary as AllocateOrderedHashTableWithCapacityValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1192_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedNameDictionary as AllocateOrderedHashTableWithCapacityValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1634_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedNameDictionary as AllocateOrderedHashTableWithCapacityValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_201_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(OrderedNameDictionary as AllocateOrderedHashTableWithCapacityValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_302_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractToFixedArrayValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1028_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractToFixedArrayValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_146_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractToFixedArrayValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_61_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractToFixedArrayValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1939_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractFixedArrayValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1591_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractFixedArrayValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1334_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractFixedArrayValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1740_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractFixedArrayValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1816_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractFixedArrayValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1435_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractFixedArrayValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_277_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractFixedDoubleArrayFillingHolesValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1590_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as ExtractFixedDoubleArrayFillingHolesValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_826_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractFixedDoubleArrayFillingHolesValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1108_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as ExtractFixedDoubleArrayFillingHolesValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_168_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as CalculateNewElementsCapacityValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1910_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as CalculateNewElementsCapacityValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1870_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as code_stub_assembler::CallValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1716_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(TransitionArray as code_stub_assembler::CallValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_300_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as BuildFastLoopValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_226_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(RawPtrT as BuildFastLoopValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1909_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(UintPtrT as BuildFastLoopValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1499_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as CopyFixedArrayElementsValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1477_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(IntPtrT as CopyFixedArrayElementsValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1320_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as CopyFixedArrayElementsValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1244_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(Smi as CopyFixedArrayElementsValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1109_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as LookupValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_279_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(TransitionArray as LookupValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_264_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as LookupBinaryValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1318_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as LookupBinaryValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_180_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(TransitionArray as LookupBinaryValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_660_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(TransitionArray as LookupBinaryValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1602_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as LookupLinearValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_721_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(TransitionArray as LookupLinearValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1838_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(GlobalDictionary as NameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1571_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(GlobalDictionary as NameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1120_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(GlobalDictionary as NameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_476_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(GlobalDictionary as NameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_587_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(GlobalDictionary as NameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_467_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameDictionary as NameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_262_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameDictionary as NameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1810_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameDictionary as NameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_981_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameDictionary as NameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1295_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameDictionary as NameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1162_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameToIndexHashTable as NameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1502_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameToIndexHashTable as NameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1879_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameToIndexHashTable as NameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1387_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameToIndexHashTable as NameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1774_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(NameToIndexHashTable as NameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_749_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(SimpleNameDictionary as NameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1380_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(SimpleNameDictionary as NameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_95_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(SimpleNameDictionary as NameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_449_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(SimpleNameDictionary as NameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_1773_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(SimpleNameDictionary as NameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_433_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer> as AllocateSeqTwoByteStringValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_327_VALUE);
rt::forward!(FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> as AllocateSeqTwoByteStringValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_741_VALUE);
#[cfg(feature = "builtins")]
rt::forward!(VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>> as AllocateSeqTwoByteStringValue: value() -> &'static rt::Const<source_location_impl> = &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_806_VALUE);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ClearWeaknessProcessor as RunValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_533_VALUE);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ComputeWeaknessProcessor as RunValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_523_VALUE);
rt::forward!(CheckValueEqualsString as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_527_VALUE);
rt::forward!(Deopt as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_471_VALUE);
rt::forward!(Int32DivideWithOverflow as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_33_VALUE);
rt::forward!(Int32ModulusWithOverflow as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_331_VALUE);
rt::forward!(ReduceInterruptBudgetForLoop as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_176_VALUE);
rt::forward!(TransitionElementsKindOrCheckMap as EmitEagerDeoptValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_513_VALUE);
rt::forward!(CheckJSDataViewBounds as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_72_VALUE);
rt::forward!(CheckNotHole as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_480_VALUE);
rt::forward!(CheckNotUndefined as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_47_VALUE);
rt::forward!(CheckNumber as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_376_VALUE);
rt::forward!(CheckTypedArrayValid as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_574_VALUE);
rt::forward!(CheckUint32IsSmi as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_254_VALUE);
rt::forward!(CheckValueEqualsString as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_293_VALUE);
rt::forward!(CheckedIntPtrToInt32 as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_596_VALUE);
rt::forward!(Int32AbsWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_339_VALUE);
rt::forward!(Int32AddWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_809_VALUE);
rt::forward!(Int32DecrementWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_605_VALUE);
rt::forward!(Int32DivideWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_38_VALUE);
rt::forward!(Int32IncrementWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_769_VALUE);
rt::forward!(Int32ModulusWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_236_VALUE);
rt::forward!(Int32MultiplyWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_608_VALUE);
rt::forward!(Int32NegateWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_445_VALUE);
rt::forward!(Int32SubtractWithOverflow as EmitEagerDeoptIfValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_672_VALUE);
rt::forward!(CheckSmi as EmitEagerDeoptIfNotSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_263_VALUE);
rt::forward!(CheckedSmiUntag as EmitEagerDeoptIfNotSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_699_VALUE);
rt::forward!(CheckHeapObject as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_383_VALUE);
rt::forward!(CheckInstanceType as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_302_VALUE);
rt::forward!(CheckJSReceiverOrNullOrUndefined as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_871_VALUE);
rt::forward!(CheckMapsWithMigrationAndDeopt as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_673_VALUE);
rt::forward!(CheckMapsWithMigration as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_535_VALUE);
rt::forward!(CheckMaps as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_704_VALUE);
rt::forward!(CheckStringOrOddball as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_323_VALUE);
rt::forward!(CheckStringOrStringWrapper as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_153_VALUE);
rt::forward!(CheckString as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_21_VALUE);
rt::forward!(CheckSymbol as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_716_VALUE);
rt::forward!(CheckValueEqualsString as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_840_VALUE);
rt::forward!(CheckedInternalizedString as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_862_VALUE);
rt::forward!(MaybeGrowFastElements as EmitEagerDeoptIfSmiValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_452_VALUE);
rt::forward!(Abort as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_298_VALUE);
rt::forward!(AllocateElementsArray as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_279_VALUE);
rt::forward!(AllocateElementsArray as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_90_VALUE);
rt::forward!(AllocationBlock as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_172_VALUE);
rt::forward!(AllocationBlock as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_473_VALUE);
rt::forward!(ArgumentsElements as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_668_VALUE);
rt::forward!(ArgumentsElements as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_30_VALUE);
rt::forward!(ArgumentsLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_870_VALUE);
rt::forward!(ArgumentsLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_587_VALUE);
rt::forward!(AssertEscapeAnalysisElided as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_667_VALUE);
rt::forward!(AssertInt32 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_762_VALUE);
rt::forward!(AssertPeeled as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_396_VALUE);
rt::forward!(AssertRangeFloat64 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_249_VALUE);
rt::forward!(AssertRangeInt32 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_265_VALUE);
rt::forward!(AssumeMap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_724_VALUE);
rt::forward!(AssumeType as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_468_VALUE);
rt::forward!(BigIntBinaryOperation as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_260_VALUE);
rt::forward!(BigIntBinaryOperation as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_210_VALUE);
rt::forward!(BigIntCompare as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_198_VALUE);
rt::forward!(BigIntCompare as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_290_VALUE);
rt::forward!(BigIntNegate as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_325_VALUE);
rt::forward!(BigIntNegate as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_604_VALUE);
rt::forward!(BranchIfFloat64Compare as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_75_VALUE);
rt::forward!(BranchIfFloat64IsHole as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_163_VALUE);
rt::forward!(BranchIfFloat64IsUndefinedOrHole as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_453_VALUE);
rt::forward!(BranchIfFloat64ToBooleanTrue as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_436_VALUE);
rt::forward!(BranchIfHoleyFloat64ToBooleanTrue as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_37_VALUE);
rt::forward!(BranchIfInt32BitwiseAndNonZero as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_632_VALUE);
rt::forward!(BranchIfInt32Compare as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_827_VALUE);
rt::forward!(BranchIfInt32ToBooleanTrue as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_531_VALUE);
rt::forward!(BranchIfIntPtrToBooleanTrue as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_465_VALUE);
rt::forward!(BranchIfJSReceiver as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_258_VALUE);
rt::forward!(BranchIfReferenceEqual as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_99_VALUE);
rt::forward!(BranchIfRootConstant as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_713_VALUE);
rt::forward!(BranchIfSmi as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_242_VALUE);
rt::forward!(BranchIfToBooleanTrue as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_628_VALUE);
rt::forward!(BranchIfTypedArrayBounds as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_71_VALUE);
rt::forward!(BranchIfUint32Compare as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_548_VALUE);
rt::forward!(BranchIfUndefinedOrNull as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_133_VALUE);
rt::forward!(BranchIfUndetectable as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_132_VALUE);
rt::forward!(BuiltinStringFromCharCode as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_570_VALUE);
rt::forward!(BuiltinStringFromCharCode as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_497_VALUE);
rt::forward!(BuiltinStringPrototypeCharCodeOrCodePointAt as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_519_VALUE);
rt::forward!(BuiltinStringPrototypeCharCodeOrCodePointAt as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_421_VALUE);
rt::forward!(CallBuiltin as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_728_VALUE);
rt::forward!(CallBuiltin as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_541_VALUE);
rt::forward!(CallForwardVarargs as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_309_VALUE);
rt::forward!(CallForwardVarargs as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_107_VALUE);
rt::forward!(CallKnownApiFunction as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_789_VALUE);
rt::forward!(CallKnownApiFunction as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_137_VALUE);
rt::forward!(CallKnownBuiltin as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_615_VALUE);
rt::forward!(CallKnownBuiltin as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_92_VALUE);
rt::forward!(CallKnownJSFunction as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_61_VALUE);
rt::forward!(CallKnownJSFunction as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_723_VALUE);
rt::forward!(CallRuntime as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_678_VALUE);
rt::forward!(CallRuntime as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_484_VALUE);
rt::forward!(CallSelf as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_321_VALUE);
rt::forward!(CallSelf as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_576_VALUE);
rt::forward!(CallWithArrayLike as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_774_VALUE);
rt::forward!(CallWithArrayLike as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_117_VALUE);
rt::forward!(CallWithSpread as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_530_VALUE);
rt::forward!(CallWithSpread as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_720_VALUE);
rt::forward!(Call as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_718_VALUE);
rt::forward!(Call as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_651_VALUE);
rt::forward!(ChangeFloat64ToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_404_VALUE);
rt::forward!(ChangeFloat64ToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_507_VALUE);
rt::forward!(ChangeInt32ToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_434_VALUE);
rt::forward!(ChangeInt32ToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_336_VALUE);
rt::forward!(ChangeInt32ToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_784_VALUE);
rt::forward!(ChangeInt32ToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_823_VALUE);
rt::forward!(ChangeIntPtrToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_28_VALUE);
rt::forward!(ChangeIntPtrToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_694_VALUE);
rt::forward!(ChangeUint32ToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_849_VALUE);
rt::forward!(ChangeUint32ToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_84_VALUE);
rt::forward!(ChangeUint32ToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_606_VALUE);
rt::forward!(ChangeUint32ToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_556_VALUE);
rt::forward!(CheckCacheIndicesNotCleared as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_835_VALUE);
rt::forward!(CheckConstructResult as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_787_VALUE);
rt::forward!(CheckConstructResult as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_271_VALUE);
rt::forward!(CheckDerivedConstructResult as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_204_VALUE);
rt::forward!(CheckDerivedConstructResult as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_610_VALUE);
rt::forward!(CheckDetectableCallable as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_171_VALUE);
rt::forward!(CheckDynamicValue as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_815_VALUE);
rt::forward!(CheckFloat64IsSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_4_VALUE);
rt::forward!(CheckFloat64SameValue as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_642_VALUE);
rt::forward!(CheckHeapObject as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_83_VALUE);
rt::forward!(CheckHoleyFloat64IsSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_612_VALUE);
rt::forward!(CheckHoleyFloat64NotHoleOrUndefined as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_501_VALUE);
rt::forward!(CheckHomomorphicMap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_363_VALUE);
rt::forward!(CheckInstanceType as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_863_VALUE);
rt::forward!(CheckInt32Condition as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_179_VALUE);
rt::forward!(CheckInt32IsSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_185_VALUE);
rt::forward!(CheckIntPtrIsSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_59_VALUE);
rt::forward!(CheckJSDataViewBounds as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_805_VALUE);
rt::forward!(CheckJSReceiverOrNullOrUndefined as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_582_VALUE);
rt::forward!(CheckMaglevType as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_29_VALUE);
rt::forward!(CheckMapsWithAlreadyLoadedMap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_98_VALUE);
rt::forward!(CheckMapsWithMigrationAndDeopt as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_624_VALUE);
rt::forward!(CheckMapsWithMigration as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_461_VALUE);
rt::forward!(CheckMaps as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_126_VALUE);
rt::forward!(CheckNotHole as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_506_VALUE);
rt::forward!(CheckNotUndefined as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_97_VALUE);
rt::forward!(CheckNumber as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_313_VALUE);
rt::forward!(CheckSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_546_VALUE);
rt::forward!(CheckStringOrOddball as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_796_VALUE);
rt::forward!(CheckStringOrStringWrapper as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_603_VALUE);
rt::forward!(CheckString as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_320_VALUE);
rt::forward!(CheckSymbol as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_841_VALUE);
rt::forward!(CheckTypedArrayBounds as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_68_VALUE);
rt::forward!(CheckTypedArrayValid as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_821_VALUE);
rt::forward!(CheckUint32IsSmi as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_147_VALUE);
rt::forward!(CheckValueEqualsInt32 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_562_VALUE);
rt::forward!(CheckValueEqualsString as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_202_VALUE);
rt::forward!(CheckValue as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_441_VALUE);
rt::forward!(CheckedFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_148_VALUE);
rt::forward!(CheckedFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_759_VALUE);
rt::forward!(CheckedFloat64ToSmiSizedInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_477_VALUE);
rt::forward!(CheckedFloat64ToSmiSizedInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_509_VALUE);
rt::forward!(CheckedFloat64ToUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_458_VALUE);
rt::forward!(CheckedFloat64ToUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_666_VALUE);
rt::forward!(CheckedHoleyFloat64ToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_192_VALUE);
rt::forward!(CheckedHoleyFloat64ToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_93_VALUE);
rt::forward!(CheckedHoleyFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_273_VALUE);
rt::forward!(CheckedHoleyFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_726_VALUE);
rt::forward!(CheckedHoleyFloat64ToSmiSizedInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_169_VALUE);
rt::forward!(CheckedHoleyFloat64ToSmiSizedInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_227_VALUE);
rt::forward!(CheckedHoleyFloat64ToUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_779_VALUE);
rt::forward!(CheckedHoleyFloat64ToUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_379_VALUE);
rt::forward!(CheckedInt32ToUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_276_VALUE);
rt::forward!(CheckedInt32ToUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_156_VALUE);
rt::forward!(CheckedIntPtrToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_569_VALUE);
rt::forward!(CheckedIntPtrToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_479_VALUE);
rt::forward!(CheckedIntPtrToUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_609_VALUE);
rt::forward!(CheckedIntPtrToUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_308_VALUE);
rt::forward!(CheckedInternalizedString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_795_VALUE);
rt::forward!(CheckedInternalizedString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_756_VALUE);
rt::forward!(CheckedNumberOrOddballToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_638_VALUE);
rt::forward!(CheckedNumberOrOddballToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_567_VALUE);
rt::forward!(CheckedNumberOrOddballToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_721_VALUE);
rt::forward!(CheckedNumberOrOddballToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_36_VALUE);
rt::forward!(CheckedNumberOrOddballToUint8Clamped as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_7_VALUE);
rt::forward!(CheckedNumberOrOddballToUint8Clamped as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_39_VALUE);
rt::forward!(CheckedNumberToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_829_VALUE);
rt::forward!(CheckedNumberToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_464_VALUE);
rt::forward!(CheckedNumberToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_588_VALUE);
rt::forward!(CheckedNumberToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_671_VALUE);
rt::forward!(CheckedObjectToIndex as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_457_VALUE);
rt::forward!(CheckedObjectToIndex as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_81_VALUE);
rt::forward!(CheckedSmiDecrement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_472_VALUE);
rt::forward!(CheckedSmiDecrement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_524_VALUE);
rt::forward!(CheckedSmiIncrement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_834_VALUE);
rt::forward!(CheckedSmiIncrement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_719_VALUE);
rt::forward!(CheckedSmiSizedInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_664_VALUE);
rt::forward!(CheckedSmiSizedInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_476_VALUE);
rt::forward!(CheckedSmiTagFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_73_VALUE);
rt::forward!(CheckedSmiTagFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_16_VALUE);
rt::forward!(CheckedSmiTagHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_63_VALUE);
rt::forward!(CheckedSmiTagHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_544_VALUE);
rt::forward!(CheckedSmiTagInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_100_VALUE);
rt::forward!(CheckedSmiTagInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_478_VALUE);
rt::forward!(CheckedSmiTagIntPtr as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_356_VALUE);
rt::forward!(CheckedSmiTagIntPtr as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_348_VALUE);
rt::forward!(CheckedSmiTagUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_456_VALUE);
rt::forward!(CheckedSmiTagUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_591_VALUE);
rt::forward!(CheckedSmiUntag as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_85_VALUE);
rt::forward!(CheckedSmiUntag as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_505_VALUE);
rt::forward!(CheckedUint32ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_208_VALUE);
rt::forward!(CheckedUint32ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_722_VALUE);
rt::forward!(CheckpointedJump as ProcessValue_5: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_749_VALUE);
rt::forward!(ConsStringMap as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_209_VALUE);
rt::forward!(ConsStringMap as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_808_VALUE);
rt::forward!(ConstantGapMove as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_14_VALUE);
rt::forward!(ConstructForwardVarargs as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_532_VALUE);
rt::forward!(ConstructForwardVarargs as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_292_VALUE);
rt::forward!(ConstructWithSpread as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_177_VALUE);
rt::forward!(ConstructWithSpread as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_50_VALUE);
rt::forward!(Construct as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_333_VALUE);
rt::forward!(Construct as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_643_VALUE);
rt::forward!(ConvertHoleToUndefined as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_833_VALUE);
rt::forward!(ConvertHoleToUndefined as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_54_VALUE);
rt::forward!(ConvertReceiver as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_365_VALUE);
rt::forward!(ConvertReceiver as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_858_VALUE);
rt::forward!(CreateArrayLiteral as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_191_VALUE);
rt::forward!(CreateArrayLiteral as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_466_VALUE);
rt::forward!(CreateClosure as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_470_VALUE);
rt::forward!(CreateClosure as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_790_VALUE);
rt::forward!(CreateFastArrayElements as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_115_VALUE);
rt::forward!(CreateFastArrayElements as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_250_VALUE);
rt::forward!(CreateFunctionContext as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_565_VALUE);
rt::forward!(CreateFunctionContext as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_354_VALUE);
rt::forward!(CreateObjectLiteral as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_735_VALUE);
rt::forward!(CreateObjectLiteral as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_641_VALUE);
rt::forward!(CreateRegExpLiteral as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_545_VALUE);
rt::forward!(CreateRegExpLiteral as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_235_VALUE);
rt::forward!(CreateShallowArrayLiteral as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_109_VALUE);
rt::forward!(CreateShallowArrayLiteral as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_182_VALUE);
rt::forward!(CreateShallowObjectLiteral as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_813_VALUE);
rt::forward!(CreateShallowObjectLiteral as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_167_VALUE);
rt::forward!(DeadValue as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_874_VALUE);
rt::forward!(DeadValue as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_772_VALUE);
rt::forward!(Dead as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_289_VALUE);
rt::forward!(DebugBreak as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_285_VALUE);
rt::forward!(DefineKeyedOwnGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_15_VALUE);
rt::forward!(DefineKeyedOwnGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_199_VALUE);
rt::forward!(DefineNamedOwnGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_233_VALUE);
rt::forward!(DefineNamedOwnGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_581_VALUE);
rt::forward!(DeleteProperty as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_691_VALUE);
rt::forward!(DeleteProperty as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_613_VALUE);
rt::forward!(Deopt as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_224_VALUE);
rt::forward!(EnsureWritableFastElements as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_802_VALUE);
rt::forward!(EnsureWritableFastElements as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_256_VALUE);
rt::forward!(ExtendPropertiesBackingStore as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_12_VALUE);
rt::forward!(ExtendPropertiesBackingStore as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_94_VALUE);
rt::forward!(FastCreateClosure as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_659_VALUE);
rt::forward!(FastCreateClosure as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_69_VALUE);
rt::forward!(Float64Abs as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_406_VALUE);
rt::forward!(Float64Abs as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_262_VALUE);
rt::forward!(Float64Add as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_869_VALUE);
rt::forward!(Float64Add as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_838_VALUE);
rt::forward!(Float64Compare as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_422_VALUE);
rt::forward!(Float64Compare as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_407_VALUE);
rt::forward!(Float64Constant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_412_VALUE);
rt::forward!(Float64Constant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_537_VALUE);
rt::forward!(Float64CountLeadingZeros as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_297_VALUE);
rt::forward!(Float64CountLeadingZeros as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_844_VALUE);
rt::forward!(Float64Divide as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_40_VALUE);
rt::forward!(Float64Divide as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_432_VALUE);
rt::forward!(Float64Exponentiate as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_757_VALUE);
rt::forward!(Float64Exponentiate as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_381_VALUE);
rt::forward!(Float64Ieee754Binary as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_589_VALUE);
rt::forward!(Float64Ieee754Binary as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_370_VALUE);
rt::forward!(Float64Ieee754Unary as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_460_VALUE);
rt::forward!(Float64Ieee754Unary as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_48_VALUE);
rt::forward!(Float64Max as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_843_VALUE);
rt::forward!(Float64Max as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_812_VALUE);
rt::forward!(Float64Min as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_346_VALUE);
rt::forward!(Float64Min as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_8_VALUE);
rt::forward!(Float64Modulus as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_826_VALUE);
rt::forward!(Float64Modulus as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_41_VALUE);
rt::forward!(Float64Multiply as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_579_VALUE);
rt::forward!(Float64Multiply as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_397_VALUE);
rt::forward!(Float64Negate as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_810_VALUE);
rt::forward!(Float64Negate as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_702_VALUE);
rt::forward!(Float64RoundToFloat32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_753_VALUE);
rt::forward!(Float64RoundToFloat32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_454_VALUE);
rt::forward!(Float64Round as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_859_VALUE);
rt::forward!(Float64Round as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_580_VALUE);
rt::forward!(Float64SameValue as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_622_VALUE);
rt::forward!(Float64SameValue as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_712_VALUE);
rt::forward!(Float64SpeculateSafeAdd as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_364_VALUE);
rt::forward!(Float64SpeculateSafeAdd as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_743_VALUE);
rt::forward!(Float64Sqrt as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_658_VALUE);
rt::forward!(Float64Sqrt as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_228_VALUE);
rt::forward!(Float64Subtract as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_768_VALUE);
rt::forward!(Float64Subtract as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_212_VALUE);
rt::forward!(Float64ToBoolean as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_520_VALUE);
rt::forward!(Float64ToBoolean as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_614_VALUE);
rt::forward!(Float64ToSilencedFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_754_VALUE);
rt::forward!(Float64ToSilencedFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_492_VALUE);
rt::forward!(Float64ToString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_175_VALUE);
rt::forward!(Float64ToString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_711_VALUE);
rt::forward!(Float64ToTagged as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_873_VALUE);
rt::forward!(Float64ToTagged as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_636_VALUE);
rt::forward!(Float64ToUint8Clamped as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_340_VALUE);
rt::forward!(Float64ToUint8Clamped as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_419_VALUE);
rt::forward!(ForInNext as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_690_VALUE);
rt::forward!(ForInNext as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_560_VALUE);
rt::forward!(ForInPrepare as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_217_VALUE);
rt::forward!(ForInPrepare as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_830_VALUE);
rt::forward!(FulfillPromise as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_408_VALUE);
rt::forward!(FunctionEntryStackCheck as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_64_VALUE);
rt::forward!(GapMove as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_207_VALUE);
rt::forward!(GeneratorRestoreRegister as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_315_VALUE);
rt::forward!(GeneratorRestoreRegister as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_186_VALUE);
rt::forward!(GeneratorStore as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_282_VALUE);
rt::forward!(GenericAdd as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_819_VALUE);
rt::forward!(GenericAdd as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_692_VALUE);
rt::forward!(GenericBitwiseAnd as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_161_VALUE);
rt::forward!(GenericBitwiseAnd as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_660_VALUE);
rt::forward!(GenericBitwiseNot as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_123_VALUE);
rt::forward!(GenericBitwiseNot as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_860_VALUE);
rt::forward!(GenericBitwiseOr as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_670_VALUE);
rt::forward!(GenericBitwiseOr as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_736_VALUE);
rt::forward!(GenericBitwiseXor as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_32_VALUE);
rt::forward!(GenericBitwiseXor as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_700_VALUE);
rt::forward!(GenericDecrement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_601_VALUE);
rt::forward!(GenericDecrement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_797_VALUE);
rt::forward!(GenericDivide as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_739_VALUE);
rt::forward!(GenericDivide as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_369_VALUE);
rt::forward!(GenericEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_653_VALUE);
rt::forward!(GenericEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_503_VALUE);
rt::forward!(GenericExponentiate as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_661_VALUE);
rt::forward!(GenericExponentiate as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_758_VALUE);
rt::forward!(GenericGreaterThanOrEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_584_VALUE);
rt::forward!(GenericGreaterThanOrEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_551_VALUE);
rt::forward!(GenericGreaterThan as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_35_VALUE);
rt::forward!(GenericGreaterThan as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_395_VALUE);
rt::forward!(GenericIncrement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_771_VALUE);
rt::forward!(GenericIncrement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_307_VALUE);
rt::forward!(GenericLessThanOrEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_788_VALUE);
rt::forward!(GenericLessThanOrEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_164_VALUE);
rt::forward!(GenericLessThan as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_112_VALUE);
rt::forward!(GenericLessThan as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_767_VALUE);
rt::forward!(GenericModulus as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_872_VALUE);
rt::forward!(GenericModulus as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_166_VALUE);
rt::forward!(GenericMultiply as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_850_VALUE);
rt::forward!(GenericMultiply as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_291_VALUE);
rt::forward!(GenericNegate as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_586_VALUE);
rt::forward!(GenericNegate as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_400_VALUE);
rt::forward!(GenericShiftLeft as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_121_VALUE);
rt::forward!(GenericShiftLeft as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_553_VALUE);
rt::forward!(GenericShiftRightLogical as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_861_VALUE);
rt::forward!(GenericShiftRightLogical as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_680_VALUE);
rt::forward!(GenericShiftRight as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_510_VALUE);
rt::forward!(GenericShiftRight as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_857_VALUE);
rt::forward!(GenericStrictEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_371_VALUE);
rt::forward!(GenericStrictEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_223_VALUE);
rt::forward!(GenericSubtract as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_274_VALUE);
rt::forward!(GenericSubtract as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_211_VALUE);
rt::forward!(GetContinuationPreservedEmbedderData as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_344_VALUE);
rt::forward!(GetContinuationPreservedEmbedderData as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_459_VALUE);
rt::forward!(GetIterator as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_3_VALUE);
rt::forward!(GetIterator as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_448_VALUE);
rt::forward!(GetKeyedGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_557_VALUE);
rt::forward!(GetKeyedGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_49_VALUE);
rt::forward!(GetSecondReturnedValue as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_594_VALUE);
rt::forward!(GetSecondReturnedValue as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_76_VALUE);
rt::forward!(GetTemplateObject as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_599_VALUE);
rt::forward!(GetTemplateObject as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_345_VALUE);
rt::forward!(HandleNoHeapWritesInterrupt as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_301_VALUE);
rt::forward!(HasInPrototypeChain as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_740_VALUE);
rt::forward!(HasInPrototypeChain as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_474_VALUE);
rt::forward!(HeapConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_335_VALUE);
rt::forward!(HeapConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_446_VALUE);
rt::forward!(HoleyFloat64Constant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_5_VALUE);
rt::forward!(HoleyFloat64Constant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_801_VALUE);
rt::forward!(HoleyFloat64IsUndefinedOrHole as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_820_VALUE);
rt::forward!(HoleyFloat64IsUndefinedOrHole as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_206_VALUE);
rt::forward!(HoleyFloat64ToTagged as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_665_VALUE);
rt::forward!(HoleyFloat64ToTagged as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_240_VALUE);
rt::forward!(Identity as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_727_VALUE);
rt::forward!(Identity as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_44_VALUE);
rt::forward!(InitialValue as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_494_VALUE);
rt::forward!(InitialValue as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_225_VALUE);
rt::forward!(InlinedAllocation as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_451_VALUE);
rt::forward!(InlinedAllocation as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_462_VALUE);
rt::forward!(Int32AbsWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_398_VALUE);
rt::forward!(Int32AbsWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_122_VALUE);
rt::forward!(Int32AddWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_145_VALUE);
rt::forward!(Int32AddWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_306_VALUE);
rt::forward!(Int32Add as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_776_VALUE);
rt::forward!(Int32Add as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_VALUE);
rt::forward!(Int32BitwiseAnd as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_652_VALUE);
rt::forward!(Int32BitwiseAnd as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_215_VALUE);
rt::forward!(Int32BitwiseNot as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_116_VALUE);
rt::forward!(Int32BitwiseNot as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_602_VALUE);
rt::forward!(Int32BitwiseOr as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_378_VALUE);
rt::forward!(Int32BitwiseOr as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_200_VALUE);
rt::forward!(Int32BitwiseXor as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_577_VALUE);
rt::forward!(Int32BitwiseXor as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_286_VALUE);
rt::forward!(Int32Compare as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_6_VALUE);
rt::forward!(Int32Compare as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_696_VALUE);
rt::forward!(Int32Constant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_322_VALUE);
rt::forward!(Int32Constant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_683_VALUE);
rt::forward!(Int32CountLeadingZeros as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_593_VALUE);
rt::forward!(Int32CountLeadingZeros as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_267_VALUE);
rt::forward!(Int32DecrementWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_706_VALUE);
rt::forward!(Int32DecrementWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_385_VALUE);
rt::forward!(Int32Decrement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_174_VALUE);
rt::forward!(Int32Decrement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_647_VALUE);
rt::forward!(Int32DivideWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_832_VALUE);
rt::forward!(Int32DivideWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_243_VALUE);
rt::forward!(Int32Divide as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_627_VALUE);
rt::forward!(Int32Divide as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_120_VALUE);
rt::forward!(Int32IncrementWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_866_VALUE);
rt::forward!(Int32IncrementWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_342_VALUE);
rt::forward!(Int32Increment as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_744_VALUE);
rt::forward!(Int32Increment as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_496_VALUE);
rt::forward!(Int32ModulusWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_79_VALUE);
rt::forward!(Int32ModulusWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_195_VALUE);
rt::forward!(Int32MultiplyOverflownBits as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_391_VALUE);
rt::forward!(Int32MultiplyOverflownBits as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_867_VALUE);
rt::forward!(Int32MultiplyWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_89_VALUE);
rt::forward!(Int32MultiplyWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_387_VALUE);
rt::forward!(Int32Multiply as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_542_VALUE);
rt::forward!(Int32Multiply as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_403_VALUE);
rt::forward!(Int32NegateWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_837_VALUE);
rt::forward!(Int32NegateWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_427_VALUE);
rt::forward!(Int32ShiftLeft as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_259_VALUE);
rt::forward!(Int32ShiftLeft as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_413_VALUE);
rt::forward!(Int32ShiftRightLogical as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_656_VALUE);
rt::forward!(Int32ShiftRightLogical as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_110_VALUE);
rt::forward!(Int32ShiftRight as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_134_VALUE);
rt::forward!(Int32ShiftRight as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_730_VALUE);
rt::forward!(Int32SubtractWithOverflow as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_358_VALUE);
rt::forward!(Int32SubtractWithOverflow as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_53_VALUE);
rt::forward!(Int32Subtract as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_205_VALUE);
rt::forward!(Int32Subtract as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_554_VALUE);
rt::forward!(Int32ToBoolean as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_529_VALUE);
rt::forward!(Int32ToBoolean as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_420_VALUE);
rt::forward!(Int32ToNumber as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_499_VALUE);
rt::forward!(Int32ToNumber as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_864_VALUE);
rt::forward!(Int32ToString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_517_VALUE);
rt::forward!(Int32ToString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_51_VALUE);
rt::forward!(Int32ToUint8Clamped as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_168_VALUE);
rt::forward!(Int32ToUint8Clamped as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_337_VALUE);
rt::forward!(IntPtrConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_160_VALUE);
rt::forward!(IntPtrConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_620_VALUE);
rt::forward!(IntPtrToBoolean as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_734_VALUE);
rt::forward!(IntPtrToBoolean as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_95_VALUE);
rt::forward!(IntPtrToNumber as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_303_VALUE);
rt::forward!(IntPtrToNumber as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_23_VALUE);
rt::forward!(JumpLoop as ProcessValue_5: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_128_VALUE);
rt::forward!(Jump as ProcessValue_5: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_101_VALUE);
rt::forward!(LoadContextSlotNoCells as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_847_VALUE);
rt::forward!(LoadContextSlotNoCells as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_617_VALUE);
rt::forward!(LoadContextSlot as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_56_VALUE);
rt::forward!(LoadContextSlot as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_423_VALUE);
rt::forward!(LoadDataViewByteLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_648_VALUE);
rt::forward!(LoadDataViewByteLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_229_VALUE);
rt::forward!(LoadDataViewDataPointer as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_508_VALUE);
rt::forward!(LoadDataViewDataPointer as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_374_VALUE);
rt::forward!(LoadDictionaryField as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_536_VALUE);
rt::forward!(LoadDictionaryField as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_188_VALUE);
rt::forward!(LoadDoubleConstantTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_281_VALUE);
rt::forward!(LoadDoubleConstantTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_811_VALUE);
rt::forward!(LoadDoubleDataViewElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_766_VALUE);
rt::forward!(LoadDoubleDataViewElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_388_VALUE);
rt::forward!(LoadDoubleTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_197_VALUE);
rt::forward!(LoadDoubleTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_300_VALUE);
rt::forward!(LoadEnumCacheLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_220_VALUE);
rt::forward!(LoadEnumCacheLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_491_VALUE);
rt::forward!(LoadFixedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_26_VALUE);
rt::forward!(LoadFixedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_817_VALUE);
rt::forward!(LoadFixedDoubleArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_585_VALUE);
rt::forward!(LoadFixedDoubleArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_521_VALUE);
rt::forward!(LoadFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_196_VALUE);
rt::forward!(LoadFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_311_VALUE);
rt::forward!(LoadGlobal as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_563_VALUE);
rt::forward!(LoadGlobal as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_55_VALUE);
rt::forward!(LoadHoleyFixedDoubleArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_280_VALUE);
rt::forward!(LoadHoleyFixedDoubleArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_425_VALUE);
rt::forward!(LoadInt32DataViewElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_733_VALUE);
rt::forward!(LoadInt32DataViewElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_705_VALUE);
rt::forward!(LoadInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_357_VALUE);
rt::forward!(LoadInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_855_VALUE);
rt::forward!(LoadNamedFromSuperGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_828_VALUE);
rt::forward!(LoadNamedFromSuperGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_86_VALUE);
rt::forward!(LoadNamedGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_244_VALUE);
rt::forward!(LoadNamedGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_831_VALUE);
rt::forward!(LoadSignedIntConstantTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_57_VALUE);
rt::forward!(LoadSignedIntConstantTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_485_VALUE);
rt::forward!(LoadSignedIntTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_372_VALUE);
rt::forward!(LoadSignedIntTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_58_VALUE);
rt::forward!(LoadTaggedFieldByFieldIndex as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_469_VALUE);
rt::forward!(LoadTaggedFieldByFieldIndex as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_822_VALUE);
rt::forward!(LoadTaggedField as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_312_VALUE);
rt::forward!(LoadTaggedField as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_334_VALUE);
rt::forward!(LoadTypedArrayLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_595_VALUE);
rt::forward!(LoadTypedArrayLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_270_VALUE);
rt::forward!(LoadUint32DataViewElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_373_VALUE);
rt::forward!(LoadUint32DataViewElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_650_VALUE);
rt::forward!(LoadUnsignedIntConstantTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_568_VALUE);
rt::forward!(LoadUnsignedIntConstantTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_384_VALUE);
rt::forward!(LoadUnsignedIntTypedArrayElement as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_368_VALUE);
rt::forward!(LoadUnsignedIntTypedArrayElement as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_305_VALUE);
rt::forward!(LogicalNot as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_375_VALUE);
rt::forward!(LogicalNot as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_252_VALUE);
rt::forward!(MajorGCForCompilerTesting as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_157_VALUE);
rt::forward!(MapPrototypeGetInt32Key as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_708_VALUE);
rt::forward!(MapPrototypeGetInt32Key as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_65_VALUE);
rt::forward!(MapPrototypeGet as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_184_VALUE);
rt::forward!(MapPrototypeGet as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_18_VALUE);
rt::forward!(MaybeGrowFastElements as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_287_VALUE);
rt::forward!(MaybeGrowFastElements as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_800_VALUE);
rt::forward!(MigrateMapIfNeeded as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_150_VALUE);
rt::forward!(MigrateMapIfNeeded as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_316_VALUE);
rt::forward!(NewConsString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_74_VALUE);
rt::forward!(NewConsString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_631_VALUE);
rt::forward!(NumberToString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_575_VALUE);
rt::forward!(NumberToString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_725_VALUE);
rt::forward!(ObjectIsArray as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_248_VALUE);
rt::forward!(ObjectIsArray as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_738_VALUE);
rt::forward!(ProcessWasmArgument as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_159_VALUE);
rt::forward!(ProcessWasmArgument as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_268_VALUE);
rt::forward!(ReduceInterruptBudgetForLoop as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_543_VALUE);
rt::forward!(ReduceInterruptBudgetForReturn as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_10_VALUE);
rt::forward!(RegisterInput as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_760_VALUE);
rt::forward!(RegisterInput as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_214_VALUE);
rt::forward!(RestLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_146_VALUE);
rt::forward!(RestLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_761_VALUE);
rt::forward!(Retain as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_410_VALUE);
rt::forward!(Return as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_162_VALUE);
rt::forward!(ReturnedValue as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_226_VALUE);
rt::forward!(ReturnedValue as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_114_VALUE);
rt::forward!(RootConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_646_VALUE);
rt::forward!(RootConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_430_VALUE);
rt::forward!(SetContinuationPreservedEmbedderData as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_698_VALUE);
rt::forward!(SetKeyedGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_782_VALUE);
rt::forward!(SetKeyedGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_482_VALUE);
rt::forward!(SetNamedGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_674_VALUE);
rt::forward!(SetNamedGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_304_VALUE);
rt::forward!(SetPendingMessage as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_623_VALUE);
rt::forward!(SetPendingMessage as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_350_VALUE);
rt::forward!(SetPrototypeHas as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_34_VALUE);
rt::forward!(SetPrototypeHas as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_590_VALUE);
rt::forward!(SmiConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_288_VALUE);
rt::forward!(SmiConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_853_VALUE);
rt::forward!(SmiToString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_272_VALUE);
rt::forward!(SmiToString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_440_VALUE);
rt::forward!(StoreContextSlotWithWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_118_VALUE);
rt::forward!(StoreDoubleConstantTypedArrayElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_314_VALUE);
rt::forward!(StoreDoubleDataViewElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_703_VALUE);
rt::forward!(StoreDoubleTypedArrayElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_552_VALUE);
rt::forward!(StoreFixedArrayElementNoWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_443_VALUE);
rt::forward!(StoreFixedArrayElementWithWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_130_VALUE);
rt::forward!(StoreFixedDoubleArrayElement as ProcessValue_6: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_729_VALUE);
rt::forward!(StoreFixedDoubleArrayHole as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_697_VALUE);
rt::forward!(StoreFixedHoleyDoubleArrayElement as ProcessValue_6: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_190_VALUE);
rt::forward!(StoreFloat64ContextCell as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_45_VALUE);
rt::forward!(StoreFloat64 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_701_VALUE);
rt::forward!(StoreGlobal as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_679_VALUE);
rt::forward!(StoreGlobal as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_424_VALUE);
rt::forward!(StoreInArrayLiteralGeneric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_547_VALUE);
rt::forward!(StoreInArrayLiteralGeneric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_814_VALUE);
rt::forward!(StoreInt32ContextCell as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_486_VALUE);
rt::forward!(StoreInt32DataViewElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_775_VALUE);
rt::forward!(StoreInt32 as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_170_VALUE);
rt::forward!(StoreIntConstantTypedArrayElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_201_VALUE);
rt::forward!(StoreIntTypedArrayElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_597_VALUE);
rt::forward!(StoreMap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_362_VALUE);
rt::forward!(StoreSmiContextCell as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_405_VALUE);
rt::forward!(StoreTaggedFieldNoWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_634_VALUE);
rt::forward!(StoreTaggedFieldWithWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_70_VALUE);
rt::forward!(StoreTrustedPointerFieldWithWriteBarrier as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_688_VALUE);
rt::forward!(StringAt as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_330_VALUE);
rt::forward!(StringAt as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_353_VALUE);
rt::forward!(StringConcat as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_429_VALUE);
rt::forward!(StringConcat as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_361_VALUE);
rt::forward!(StringEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_87_VALUE);
rt::forward!(StringEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_755_VALUE);
rt::forward!(StringIndexOf as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_296_VALUE);
rt::forward!(StringIndexOf as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_534_VALUE);
rt::forward!(StringLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_528_VALUE);
rt::forward!(StringLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_550_VALUE);
rt::forward!(StringLocaleCompareIntl as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_42_VALUE);
rt::forward!(StringLocaleCompareIntl as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_43_VALUE);
rt::forward!(StringSlice as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_105_VALUE);
rt::forward!(StringSlice as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_538_VALUE);
rt::forward!(StringSubstring as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_851_VALUE);
rt::forward!(StringSubstring as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_136_VALUE);
rt::forward!(Switch as ProcessValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_539_VALUE);
rt::forward!(TaggedCountLeadingZeros as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_803_VALUE);
rt::forward!(TaggedCountLeadingZeros as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_246_VALUE);
rt::forward!(TaggedEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_498_VALUE);
rt::forward!(TaggedEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_526_VALUE);
rt::forward!(TaggedIndexConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_418_VALUE);
rt::forward!(TaggedIndexConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_219_VALUE);
rt::forward!(TaggedNotEqual as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_663_VALUE);
rt::forward!(TaggedNotEqual as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_689_VALUE);
rt::forward!(TestInstanceOf as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_230_VALUE);
rt::forward!(TestInstanceOf as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_355_VALUE);
rt::forward!(TestTypeOf as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_559_VALUE);
rt::forward!(TestTypeOf as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_257_VALUE);
rt::forward!(TestUndetectable as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_639_VALUE);
rt::forward!(TestUndetectable as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_764_VALUE);
rt::forward!(ThrowIfNotCallable as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_349_VALUE);
rt::forward!(ThrowIfNotSuperConstructor as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_104_VALUE);
rt::forward!(ThrowReferenceErrorIfTdzHole as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_625_VALUE);
rt::forward!(ThrowSuperAlreadyCalledIfNotTdzHole as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_583_VALUE);
rt::forward!(ThrowSuperNotCalledIfTdzHole as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_402_VALUE);
rt::forward!(Throw as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_203_VALUE);
rt::forward!(ToBooleanLogicalNot as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_275_VALUE);
rt::forward!(ToBooleanLogicalNot as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_245_VALUE);
rt::forward!(ToBoolean as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_329_VALUE);
rt::forward!(ToBoolean as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_748_VALUE);
rt::forward!(ToName as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_426_VALUE);
rt::forward!(ToName as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_745_VALUE);
rt::forward!(ToNumberOrNumeric as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_677_VALUE);
rt::forward!(ToNumberOrNumeric as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_414_VALUE);
rt::forward!(ToObject as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_865_VALUE);
rt::forward!(ToObject as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_687_VALUE);
rt::forward!(ToString as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_389_VALUE);
rt::forward!(ToString as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_142_VALUE);
rt::forward!(TransitionAndStoreArrayElement as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_416_VALUE);
rt::forward!(TransitionElementsKindOrCheckMap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_359_VALUE);
rt::forward!(TransitionElementsKind as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_380_VALUE);
rt::forward!(TransitionElementsKind as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_500_VALUE);
rt::forward!(Trap as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_848_VALUE);
rt::forward!(TruncateCheckedNumberAsSafeIntToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_216_VALUE);
rt::forward!(TruncateCheckedNumberAsSafeIntToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_629_VALUE);
rt::forward!(TruncateCheckedNumberOrOddballToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_619_VALUE);
rt::forward!(TruncateCheckedNumberOrOddballToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_686_VALUE);
rt::forward!(TruncateFloat64AsSafeIntToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_218_VALUE);
rt::forward!(TruncateFloat64AsSafeIntToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_238_VALUE);
rt::forward!(TruncateFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_489_VALUE);
rt::forward!(TruncateFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_669_VALUE);
rt::forward!(TruncateHoleyFloat64AsSafeIntToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_842_VALUE);
rt::forward!(TruncateHoleyFloat64AsSafeIntToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_277_VALUE);
rt::forward!(TruncateHoleyFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_2_VALUE);
rt::forward!(TruncateHoleyFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_852_VALUE);
rt::forward!(TruncateUint32ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_131_VALUE);
rt::forward!(TruncateUint32ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_511_VALUE);
rt::forward!(TruncateUnsafeNumberAsSafeIntToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_778_VALUE);
rt::forward!(TruncateUnsafeNumberAsSafeIntToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_278_VALUE);
rt::forward!(TruncateUnsafeNumberOrOddballToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_463_VALUE);
rt::forward!(TruncateUnsafeNumberOrOddballToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_187_VALUE);
rt::forward!(TrustedConstant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_571_VALUE);
rt::forward!(TrustedConstant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_125_VALUE);
rt::forward!(TurbofanStaticAssert as ProcessValue_3: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_710_VALUE);
rt::forward!(Uint32Constant as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_332_VALUE);
rt::forward!(Uint32Constant as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_747_VALUE);
rt::forward!(Uint32ToNumber as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_119_VALUE);
rt::forward!(Uint32ToNumber as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_786_VALUE);
rt::forward!(Uint32ToUint8Clamped as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_310_VALUE);
rt::forward!(Uint32ToUint8Clamped as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_845_VALUE);
rt::forward!(UnsafeFloat64ToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_234_VALUE);
rt::forward!(UnsafeFloat64ToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_103_VALUE);
rt::forward!(UnsafeFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_676_VALUE);
rt::forward!(UnsafeFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_799_VALUE);
rt::forward!(UnsafeHoleyFloat64ToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_785_VALUE);
rt::forward!(UnsafeHoleyFloat64ToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_382_VALUE);
rt::forward!(UnsafeHoleyFloat64ToInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_854_VALUE);
rt::forward!(UnsafeHoleyFloat64ToInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_684_VALUE);
rt::forward!(UnsafeInt32ToUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_149_VALUE);
rt::forward!(UnsafeInt32ToUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_124_VALUE);
rt::forward!(UnsafeNumberOrOddballToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_783_VALUE);
rt::forward!(UnsafeNumberOrOddballToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_770_VALUE);
rt::forward!(UnsafeNumberOrOddballToHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_626_VALUE);
rt::forward!(UnsafeNumberOrOddballToHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_495_VALUE);
rt::forward!(UnsafeNumberToFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_566_VALUE);
rt::forward!(UnsafeNumberToFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_60_VALUE);
rt::forward!(UnsafeSmiTagFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_572_VALUE);
rt::forward!(UnsafeSmiTagFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_481_VALUE);
rt::forward!(UnsafeSmiTagHoleyFloat64 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_662_VALUE);
rt::forward!(UnsafeSmiTagHoleyFloat64 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_807_VALUE);
rt::forward!(UnsafeSmiTagInt32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_431_VALUE);
rt::forward!(UnsafeSmiTagInt32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_241_VALUE);
rt::forward!(UnsafeSmiTagIntPtr as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_27_VALUE);
rt::forward!(UnsafeSmiTagIntPtr as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_564_VALUE);
rt::forward!(UnsafeSmiTagUint32 as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_806_VALUE);
rt::forward!(UnsafeSmiTagUint32 as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_794_VALUE);
rt::forward!(UnsafeSmiUntag as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_264_VALUE);
rt::forward!(UnsafeSmiUntag as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_483_VALUE);
rt::forward!(UnwrapStringWrapper as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_22_VALUE);
rt::forward!(UnwrapStringWrapper as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_549_VALUE);
rt::forward!(UpdateJSArrayLength as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_88_VALUE);
rt::forward!(UpdateJSArrayLength as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_685_VALUE);
rt::forward!(VirtualObject as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_487_VALUE);
rt::forward!(VirtualObject as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_818_VALUE);
rt::forward!(WeakMapPrototypeGet as ProcessValue: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_514_VALUE);
rt::forward!(WeakMapPrototypeGet as ProcessValue_2: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_765_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_3<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_143_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_2<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_516_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue<false, i32, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_709_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue<false, Register, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_194_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_4<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_13_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_5<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_317_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_3<true>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_251_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_2<true>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_417_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue<true, i32, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_780_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue<true, Register, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_816_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_4<true>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_621_VALUE);
rt::forward!(Register as ContinueEmitMoveChainValue_5<true>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_763_VALUE);
rt::forward!(XMMRegister as ContinueEmitMoveChainValue_3<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_490_VALUE);
rt::forward!(XMMRegister as ContinueEmitMoveChainValue_2<false>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_165_VALUE);
rt::forward!(XMMRegister as ContinueEmitMoveChainValue<false, i32, XMMRegister>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_180_VALUE);
rt::forward!(XMMRegister as ContinueEmitMoveChainValue<false, XMMRegister, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_181_VALUE);
rt::forward!(Register as StartEmitMoveChainValue<false, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_20_VALUE);
rt::forward!(Register as StartEmitMoveChainValue_2<false, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_682_VALUE);
rt::forward!(Register as StartEmitMoveChainValue<false, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_141_VALUE);
rt::forward!(Register as StartEmitMoveChainValue_2<false, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_644_VALUE);
rt::forward!(Register as StartEmitMoveChainValue<true, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_158_VALUE);
rt::forward!(Register as StartEmitMoveChainValue_2<true, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_62_VALUE);
rt::forward!(Register as StartEmitMoveChainValue<true, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_707_VALUE);
rt::forward!(Register as StartEmitMoveChainValue_2<true, Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_752_VALUE);
rt::forward!(XMMRegister as StartEmitMoveChainValue<false, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_649_VALUE);
rt::forward!(XMMRegister as StartEmitMoveChainValue_2<false, i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_439_VALUE);
rt::forward!(XMMRegister as StartEmitMoveChainValue<false, XMMRegister>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_435_VALUE);
rt::forward!(XMMRegister as StartEmitMoveChainValue_2<false, XMMRegister>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_386_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestDictionaryAllocationValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_63_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(OrderedHashMap as TestDictionaryAllocationValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_157_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(OrderedHashSet as TestDictionaryAllocationValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_56_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(OrderedNameDictionary as TestDictionaryAllocationValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_162_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestEntryToIndexValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_36_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestEntryToIndexValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_43_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_8_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue_6: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_82_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_52_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_46_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_28_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(GlobalDictionary as TestNameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_164_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue_5: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_91_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue_6: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_163_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_87_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_38_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_150_VALUE);
#[cfg(feature = "cctest")]
rt::forward!(NameDictionary as TestNameDictionaryLookupValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_74_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestBodyValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_500_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestBodyValue_4: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_377_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestBodyValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_44_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestBodyValue_2: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_401_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestBodyValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_304_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestBodyValue_3: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_291_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestBodyValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_515_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestBodyValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_489_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as InterGenerationalPointerTestValue<Large>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_47_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as InterGenerationalPointerTestValue<Small>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_9_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as InterGenerationalPointerTestValue<Large>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_38_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as InterGenerationalPointerTestValue<Small>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_286_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestRememberedSetInvalidationValue<Large>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_308_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Large as TestRememberedSetInvalidationValue<Small>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_458_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestRememberedSetInvalidationValue<Large>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_491_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(Small as TestRememberedSetInvalidationValue<Small>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_183_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(DefaultPlatform as CallOnForegroundThreadValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_595_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(DefaultPlatformWithMockTime as CallOnForegroundThreadValue: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_285_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as ConstructAtValue<*mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_541_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> as ConstructAtValue_2<*const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>, *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_142_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as ConstructAtValue<*mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_307_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> as ConstructAtValue_2<*const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>, *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_431_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as ConstructAtValue<*mut BasicPersistent<GCed, StrongPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_81_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as ConstructAtValue_2<*const BasicPersistent<GCed, StrongPersistentPolicy>, *mut BasicPersistent<GCed, StrongPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_581_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as ConstructAtValue<*mut BasicPersistent<GCed, WeakPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_360_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as ConstructAtValue_2<*const BasicPersistent<GCed, WeakPersistentPolicy>, *mut BasicPersistent<GCed, WeakPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_179_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy> as ConstructAtValue<*mut BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_503_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy> as ConstructAtValue<*mut BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_55_VALUE);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<EphemeronKey, StrongPersistentPolicy> as ConstructAtValue_2<*mut *mut EphemeronKey, *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>>: value() -> &'static rt::Const<source_location_impl> = &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_331_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)> as JumpToDeferredIfValue_2<ObjectConversion, *mut Register, *mut Register, *mut ToNumberOrNumeric, *mut ZoneLabelRef>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_732_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)> as JumpToDeferredIfValue_3<*mut Register, *mut Register, *mut LoadContextSlot, *mut ZoneLabelRef>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_351_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)> as JumpToDeferredIfValue<*mut XMMRegister, *mut Register, *mut ZoneLabelRef>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_611_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)> as JumpToDeferredIfValue_2<*mut RegisterSnapshot, *mut Register, Builtin, *mut i32, *mut ZoneLabelRef>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_442_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)> as JumpToDeferredIfValue_2<*mut RegisterSnapshot, *mut Register, Builtin, *mut Register, *mut ZoneLabelRef>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_24_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> as JumpToDeferredIfValue_2<*mut RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register, *mut Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_178_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)> as JumpToDeferredIfValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_502_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)> as JumpToDeferredIfValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_488_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)> as JumpToDeferredIfValue_4: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_113_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)> as JumpToDeferredIfValue_3<*mut ZoneLabelRef, *mut Register, *mut Register, *mut Int32ModulusWithOverflow>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_222_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> as JumpToDeferredIfValue_3<*mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_737_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)> as JumpToDeferredIfValue<*mut ZoneLabelRef, *mut Register, *mut Int32DivideWithOverflow>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_681_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)> as JumpToDeferredIfValue<*mut ZoneLabelRef, *mut Register, *mut Int32ModulusWithOverflow>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_295_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)> as JumpToDeferredIfValue_3<*mut ZoneLabelRef, *mut FunctionEntryStackCheck, *mut Builtin, *const i32>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_78_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)> as JumpToDeferredIfValue<*mut ZoneLabelRef, *mut *mut Node, *mut ReduceInterruptBudgetType>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_555_VALUE);
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)> as JumpToDeferredIfValue<*mut ZoneLabelRef, *mut ZoneLabelRef, *mut Register>: value() -> &'static rt::Const<source_location_impl> = &SOURCE_LOCATION_IMPL_25_VALUE);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/source_location.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
